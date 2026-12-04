use std::collections::BTreeMap;
use suap_application::sync::{
    FailureReason, SyncCommand, SyncCoordinator, SyncFailure, SyncModule, SyncRejection, SyncStage,
    SyncStatus,
};

#[test]
fn permits_only_one_foreground_sync() {
    let mut sync = SyncCoordinator::default();
    assert_eq!(
        sync.request_sync(1_000, false, None, None),
        SyncCommand::Authenticate
    );
    assert_eq!(
        sync.request_sync(1_001, true, None, None),
        SyncCommand::Rejected(SyncRejection::AlreadyRunning)
    );
}

#[test]
fn throttles_manual_refresh_for_sixty_seconds() {
    let mut sync = SyncCoordinator::default();
    sync.request_sync(1_000, true, None, None);
    sync.fail(SyncFailure::new(FailureReason::NoInternet, false));
    assert_eq!(
        sync.request_sync(60_999, true, None, None),
        SyncCommand::Rejected(SyncRejection::ManualRefreshThrottled)
    );
    assert_eq!(
        sync.request_sync(61_000, true, None, None),
        SyncCommand::Authenticate
    );
}

#[test]
fn successful_login_reads_bulletin_before_starting_remaining_modules() {
    let mut sync = SyncCoordinator::default();
    sync.request_sync(10, false, None, None);
    assert_eq!(sync.session_accepted(), Ok(1));
    assert_eq!(
        sync.status(),
        &SyncStatus::Syncing(SyncStage::ReadingBulletin)
    );

    assert_eq!(
        sync.bulletin_parsed(20),
        Ok(SyncCommand::RunModules {
            module: None,
            session_version: 1,
        })
    );
    assert_eq!(sync.last_synced_at().get(&SyncModule::Bulletin), Some(&20));
    assert_eq!(sync.last_synced_at().get(&SyncModule::Schedule), Some(&20));
}

#[test]
fn records_partial_module_failures_without_discarding_successes() {
    let mut sync = SyncCoordinator::default();
    sync.request_sync(10, false, None, None);
    sync.session_accepted().unwrap();
    sync.bulletin_parsed(20).unwrap();
    let version = sync.session_version();
    sync.record_module_persisted(SyncModule::Calendar, 30, version)
        .unwrap();
    let failures = BTreeMap::from([(
        SyncModule::Notices,
        SyncFailure::new(FailureReason::NoInternet, false),
    )]);

    assert_eq!(sync.complete_modules(40, failures.clone(), version), Ok(()));
    assert_eq!(
        sync.status(),
        &SyncStatus::Synced {
            at_ms: 40,
            partial_failures: failures,
        }
    );
    assert_eq!(sync.last_synced_at().get(&SyncModule::Calendar), Some(&30));
    assert!(!sync.last_synced_at().contains_key(&SyncModule::Notices));
}

#[test]
fn stale_responses_cannot_update_a_new_account_generation() {
    let mut sync = SyncCoordinator::default();
    sync.request_sync(10, false, None, None);
    sync.session_accepted().unwrap();
    sync.bulletin_parsed(20).unwrap();
    let old_version = sync.session_version();
    sync.reset();

    assert_eq!(
        sync.record_module_persisted(SyncModule::Calendar, 30, old_version),
        Err(SyncRejection::StaleSession)
    );
    assert_eq!(
        sync.complete_modules(40, BTreeMap::new(), old_version),
        Err(SyncRejection::StaleSession)
    );
    assert!(sync.last_synced_at().is_empty());
}

#[test]
fn session_expiry_allows_one_interactive_recovery_per_run() {
    let mut sync = SyncCoordinator::default();
    sync.request_sync(10, false, None, None);
    sync.session_accepted().unwrap();
    let version = sync.session_version();

    assert_eq!(
        sync.on_session_rejected(version, None),
        SyncCommand::Authenticate
    );
    sync.session_accepted().unwrap();
    let recovered_version = sync.session_version();
    assert_eq!(
        sync.on_session_rejected(recovered_version, None),
        SyncCommand::Failed(SyncFailure::new(FailureReason::SessionExpired, true))
    );
}

#[test]
fn ignores_a_late_session_rejection_after_a_new_login() {
    let mut sync = SyncCoordinator::default();
    sync.request_sync(10, false, None, None);
    sync.session_accepted().unwrap();
    let old_version = sync.session_version();
    sync.reset();
    sync.request_sync(20, false, None, None);
    sync.session_accepted().unwrap();

    assert_eq!(
        sync.on_session_rejected(old_version, None),
        SyncCommand::Rejected(SyncRejection::StaleSession)
    );
    assert_eq!(
        sync.status(),
        &SyncStatus::Syncing(SyncStage::ReadingBulletin)
    );
}

#[test]
fn credential_change_unblocks_action_required_failures() {
    let mut sync = SyncCoordinator::default();
    let failure = SyncFailure::new(FailureReason::InvalidCredentials, true);
    assert_eq!(
        sync.request_sync(1, false, None, Some(failure)),
        SyncCommand::Failed(failure)
    );
    assert_eq!(
        sync.request_sync(2, true, None, None),
        SyncCommand::Rejected(SyncRejection::BlockedUntilCredentialsChange)
    );
    sync.credentials_changed();
    assert_eq!(sync.status(), &SyncStatus::Idle);
    assert_eq!(
        sync.request_sync(3, true, None, None),
        SyncCommand::Authenticate
    );
}

#[test]
fn transient_network_failures_are_classified_for_retry_policy() {
    assert!(SyncFailure::new(FailureReason::NoInternet, false).is_transient());
    assert!(SyncFailure::new(FailureReason::Timeout, false).is_transient());
    assert!(SyncFailure::new(FailureReason::ServiceUnavailable, false).is_transient());
    assert!(!SyncFailure::new(FailureReason::ParseError, false).is_transient());
}
