//! Foreground synchronization policy ported from the legacy `SyncCoordinator`.

use std::collections::BTreeMap;

const MANUAL_REFRESH_INTERVAL_MS: u64 = 60_000;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SyncModule {
    Bulletin,
    Schedule,
    Calendar,
    ClassAverages,
    Notices,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SyncStage {
    Authenticating,
    ReadingBulletin,
    Updating,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailureReason {
    NoCredentials,
    InvalidCredentials,
    VerificationRequired,
    SessionExpired,
    NoInternet,
    Timeout,
    ServiceUnavailable,
    ParseError,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SyncFailure {
    pub reason: FailureReason,
    pub requires_user_action: bool,
}

impl SyncFailure {
    pub const fn new(reason: FailureReason, requires_user_action: bool) -> Self {
        Self {
            reason,
            requires_user_action,
        }
    }

    pub const fn is_transient(self) -> bool {
        matches!(
            self.reason,
            FailureReason::NoInternet | FailureReason::Timeout | FailureReason::ServiceUnavailable
        )
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum SyncStatus {
    #[default]
    Idle,
    Syncing(SyncStage),
    Synced {
        at_ms: u64,
        partial_failures: BTreeMap<SyncModule, SyncFailure>,
    },
    Failed(SyncFailure),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SyncRejection {
    AlreadyRunning,
    BlockedUntilCredentialsChange,
    NotIdle,
    ManualRefreshThrottled,
    NotReadingBulletin,
    NotSyncing,
    StaleSession,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SyncCommand {
    Authenticate,
    RunModules {
        module: Option<SyncModule>,
        session_version: u64,
    },
    Rejected(SyncRejection),
    Failed(SyncFailure),
}

/// Owns one foreground sync at a time and fences all work by session version.
///
/// Call [`Self::record_module_persisted`] only after that module's database
/// transaction commits. An obsolete response from another account generation
/// is discarded and cannot update its timestamp.
#[derive(Debug, Default)]
pub struct SyncCoordinator {
    status: SyncStatus,
    last_synced_at: BTreeMap<SyncModule, u64>,
    session_version: u64,
    session_ready: bool,
    blocked: bool,
    recovery_used: bool,
    last_manual_refresh: Option<u64>,
}

impl SyncCoordinator {
    pub fn status(&self) -> &SyncStatus {
        &self.status
    }

    pub fn session_version(&self) -> u64 {
        self.session_version
    }

    pub fn last_synced_at(&self) -> &BTreeMap<SyncModule, u64> {
        &self.last_synced_at
    }

    pub fn is_syncing(&self) -> bool {
        matches!(self.status, SyncStatus::Syncing(_))
    }

    /// Requests a sync. `login_policy_error` contains a credential or policy
    /// failure evaluated by the caller before any network request is started.
    pub fn request_sync(
        &mut self,
        now_ms: u64,
        force: bool,
        module: Option<SyncModule>,
        login_policy_error: Option<SyncFailure>,
    ) -> SyncCommand {
        if self.is_syncing() {
            return SyncCommand::Rejected(SyncRejection::AlreadyRunning);
        }
        if self.blocked {
            return SyncCommand::Rejected(SyncRejection::BlockedUntilCredentialsChange);
        }
        if !force && self.status != SyncStatus::Idle {
            return SyncCommand::Rejected(SyncRejection::NotIdle);
        }
        if force {
            if self
                .last_manual_refresh
                .is_some_and(|last| now_ms.saturating_sub(last) < MANUAL_REFRESH_INTERVAL_MS)
            {
                return SyncCommand::Rejected(SyncRejection::ManualRefreshThrottled);
            }
            self.last_manual_refresh = Some(now_ms);
            self.recovery_used = false;
        }

        if !self.session_ready || module.is_none() {
            if let Some(failure) = login_policy_error {
                self.fail(failure);
                return SyncCommand::Failed(failure);
            }
            self.status = SyncStatus::Syncing(SyncStage::Authenticating);
            SyncCommand::Authenticate
        } else {
            self.status = SyncStatus::Syncing(SyncStage::Updating);
            SyncCommand::RunModules {
                module,
                session_version: self.session_version,
            }
        }
    }

    /// Completes an interactive login and starts reading the protected bulletin.
    pub fn session_accepted(&mut self) -> Result<u64, SyncRejection> {
        if self.status != SyncStatus::Syncing(SyncStage::Authenticating) {
            return Err(SyncRejection::NotSyncing);
        }
        self.session_version = self.session_version.wrapping_add(1);
        self.session_ready = true;
        self.status = SyncStatus::Syncing(SyncStage::ReadingBulletin);
        Ok(self.session_version)
    }

    /// Commits successful bulletin and schedule reads, then schedules the other modules.
    pub fn bulletin_parsed(&mut self, now_ms: u64) -> Result<SyncCommand, SyncCommand> {
        if self.status != SyncStatus::Syncing(SyncStage::ReadingBulletin) {
            return Err(SyncCommand::Rejected(SyncRejection::NotReadingBulletin));
        }
        self.last_synced_at.insert(SyncModule::Bulletin, now_ms);
        self.last_synced_at.insert(SyncModule::Schedule, now_ms);
        self.status = SyncStatus::Syncing(SyncStage::Updating);
        Ok(SyncCommand::RunModules {
            module: None,
            session_version: self.session_version,
        })
    }

    /// Records a module's successful persistence for the current account generation.
    pub fn record_module_persisted(
        &mut self,
        module: SyncModule,
        at_ms: u64,
        expected_session_version: u64,
    ) -> Result<(), SyncRejection> {
        if expected_session_version != self.session_version {
            return Err(SyncRejection::StaleSession);
        }
        if !self.is_syncing() {
            return Err(SyncRejection::NotSyncing);
        }
        self.last_synced_at.insert(module, at_ms);
        Ok(())
    }

    /// Ends a sync successfully, retaining module errors as a partial-success state.
    pub fn complete_modules(
        &mut self,
        at_ms: u64,
        partial_failures: BTreeMap<SyncModule, SyncFailure>,
        expected_session_version: u64,
    ) -> Result<(), SyncRejection> {
        if expected_session_version != self.session_version {
            return Err(SyncRejection::StaleSession);
        }
        if !self.session_ready || !self.is_syncing() {
            return Err(SyncRejection::NotSyncing);
        }
        self.status = SyncStatus::Synced {
            at_ms,
            partial_failures,
        };
        Ok(())
    }

    /// Starts one interactive recovery when a protected request reveals an expired session.
    pub fn on_session_rejected(
        &mut self,
        expected_session_version: u64,
        login_policy_error: Option<SyncFailure>,
    ) -> SyncCommand {
        if expected_session_version != self.session_version {
            return SyncCommand::Rejected(SyncRejection::StaleSession);
        }
        if self.blocked {
            return SyncCommand::Rejected(SyncRejection::BlockedUntilCredentialsChange);
        }
        if self.status == SyncStatus::Syncing(SyncStage::Authenticating) {
            return SyncCommand::Rejected(SyncRejection::AlreadyRunning);
        }

        self.session_ready = false;
        if self.recovery_used {
            let failure = SyncFailure::new(FailureReason::SessionExpired, true);
            self.fail(failure);
            return SyncCommand::Failed(failure);
        }
        if let Some(failure) = login_policy_error {
            self.fail(failure);
            return SyncCommand::Failed(failure);
        }

        self.recovery_used = true;
        self.status = SyncStatus::Syncing(SyncStage::Authenticating);
        SyncCommand::Authenticate
    }

    pub fn fail(&mut self, failure: SyncFailure) {
        self.session_ready = false;
        self.blocked = failure.requires_user_action;
        self.status = SyncStatus::Failed(failure);
    }

    /// Credentials changed, so a prior action-required failure may be retried.
    pub fn credentials_changed(&mut self) {
        self.blocked = false;
        self.session_ready = false;
        self.last_manual_refresh = None;
        self.recovery_used = false;
        if matches!(self.status, SyncStatus::Failed(_)) {
            self.status = SyncStatus::Idle;
        }
    }

    /// Clears state for logout/account change and invalidates all in-flight work.
    pub fn reset(&mut self) {
        self.session_version = self.session_version.wrapping_add(1);
        self.status = SyncStatus::Idle;
        self.last_synced_at.clear();
        self.session_ready = false;
        self.blocked = false;
        self.recovery_used = false;
        self.last_manual_refresh = None;
    }

    pub fn restore_times(&mut self, times: BTreeMap<SyncModule, u64>) {
        self.last_synced_at = times;
    }
}
