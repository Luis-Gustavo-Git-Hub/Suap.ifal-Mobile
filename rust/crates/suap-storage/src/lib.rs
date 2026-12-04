//! Local SQLite cache for the Rust mobile application.

use rusqlite::{params, Connection, OptionalExtension, Transaction};
use std::{error::Error, fmt, path::Path};
use suap_domain::{merge_subjects, Subject};

const SUBJECT_COLUMNS: &str = "id, name, url, grade1, grade2, grade3, grade4, \
class_grade1, class_grade2, class_grade3, class_grade4, final_recovery, \
final_grade, absences, status, detail_url, is_favorite";

/// Opaque account key and academic period used to isolate cached rows.
/// The account key must not be a matrícula, password, cookie, or session token.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheScope {
    account_scope: String,
    academic_period: String,
}

impl CacheScope {
    pub fn new(
        account_scope: impl Into<String>,
        academic_period: impl Into<String>,
    ) -> Result<Self, StorageError> {
        let account_scope = account_scope.into();
        let academic_period = academic_period.into();
        if account_scope.trim().is_empty() {
            return Err(StorageError::EmptyScopeField("account_scope"));
        }
        if academic_period.trim().is_empty() {
            return Err(StorageError::EmptyScopeField("academic_period"));
        }
        Ok(Self {
            account_scope: account_scope.trim().to_owned(),
            academic_period: academic_period.trim().to_owned(),
        })
    }
}

#[derive(Debug)]
pub enum StorageError {
    EmptyScopeField(&'static str),
    Sqlite(rusqlite::Error),
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyScopeField(field) => {
                write!(formatter, "cache scope field {field} cannot be empty")
            }
            Self::Sqlite(error) => write!(formatter, "SQLite cache error: {error}"),
        }
    }
}

impl Error for StorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::EmptyScopeField(_) => None,
            Self::Sqlite(error) => Some(error),
        }
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

/// SQLite repository for the last valid bulletin, partitioned by account and period.
pub struct SqliteSubjectStore {
    connection: Connection,
}

impl SqliteSubjectStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        Self::from_connection(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(connection: Connection) -> Result<Self, StorageError> {
        connection.execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS rust_subject_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 id TEXT NOT NULL,
                 name TEXT NOT NULL,
                 url TEXT NOT NULL,
                 grade1 TEXT,
                 grade2 TEXT,
                 grade3 TEXT,
                 grade4 TEXT,
                 class_grade1 TEXT,
                 class_grade2 TEXT,
                 class_grade3 TEXT,
                 class_grade4 TEXT,
                 final_recovery TEXT,
                 final_grade TEXT,
                 absences TEXT,
                 status TEXT NOT NULL,
                 detail_url TEXT NOT NULL,
                 is_favorite INTEGER NOT NULL DEFAULT 0,
                 PRIMARY KEY (account_scope, academic_period, id)
             );
             CREATE TABLE IF NOT EXISTS rust_cache_metadata (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 last_synced_at_ms INTEGER NOT NULL,
                 PRIMARY KEY (account_scope, academic_period)
             );",
        )?;
        Ok(Self { connection })
    }

    pub fn load_subjects(&self, scope: &CacheScope) -> Result<Vec<Subject>, StorageError> {
        let mut statement = self.connection.prepare(&format!(
            "SELECT {SUBJECT_COLUMNS} FROM rust_subject_cache
             WHERE account_scope = ?1 AND academic_period = ?2 ORDER BY name COLLATE NOCASE"
        ))?;
        let subjects = statement
            .query_map(
                params![scope.account_scope, scope.academic_period],
                read_subject,
            )?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(subjects)
    }

    /// Returns the timestamp of the last non-empty bulletin refresh for this scope.
    pub fn last_synced_at_ms(&self, scope: &CacheScope) -> Result<Option<i64>, StorageError> {
        let timestamp = self
            .connection
            .query_row(
                "SELECT last_synced_at_ms FROM rust_cache_metadata
                 WHERE account_scope = ?1 AND academic_period = ?2",
                params![scope.account_scope, scope.academic_period],
                |row| row.get(0),
            )
            .optional()?;
        Ok(timestamp)
    }

    /// Merges remote rows with local state and records their successful sync time atomically.
    /// An empty response keeps the previous cache and timestamp.
    pub fn sync_subjects(
        &mut self,
        scope: &CacheScope,
        incoming: &[Subject],
        synced_at_ms: i64,
    ) -> Result<Vec<Subject>, StorageError> {
        let transaction = self.connection.transaction()?;
        let existing = load_from_transaction(&transaction, scope)?;
        let merged = merge_subjects(&existing, incoming);
        if !incoming.is_empty() {
            transaction.execute(
                "DELETE FROM rust_subject_cache WHERE account_scope = ?1 AND academic_period = ?2",
                params![scope.account_scope, scope.academic_period],
            )?;
            for subject in &merged {
                insert_subject(&transaction, scope, subject)?;
            }
            transaction.execute(
                "INSERT INTO rust_cache_metadata (account_scope, academic_period, last_synced_at_ms)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT (account_scope, academic_period) DO UPDATE
                 SET last_synced_at_ms = excluded.last_synced_at_ms",
                params![scope.account_scope, scope.academic_period, synced_at_ms],
            )?;
        }
        transaction.commit()?;
        Ok(merged)
    }

    pub fn set_favorite(
        &self,
        scope: &CacheScope,
        subject_id: &str,
        is_favorite: bool,
    ) -> Result<bool, StorageError> {
        let changed = self.connection.execute(
            "UPDATE rust_subject_cache SET is_favorite = ?1
             WHERE account_scope = ?2 AND academic_period = ?3 AND id = ?4",
            params![
                is_favorite,
                scope.account_scope,
                scope.academic_period,
                subject_id
            ],
        )?;
        Ok(changed > 0)
    }
}

fn load_from_transaction(
    transaction: &Transaction<'_>,
    scope: &CacheScope,
) -> Result<Vec<Subject>, rusqlite::Error> {
    let mut statement = transaction.prepare(&format!(
        "SELECT {SUBJECT_COLUMNS} FROM rust_subject_cache
         WHERE account_scope = ?1 AND academic_period = ?2 ORDER BY name COLLATE NOCASE"
    ))?;
    let subjects = statement
        .query_map(
            params![scope.account_scope, scope.academic_period],
            read_subject,
        )?
        .collect::<Result<Vec<_>, rusqlite::Error>>()?;
    Ok(subjects)
}

fn read_subject(row: &rusqlite::Row<'_>) -> Result<Subject, rusqlite::Error> {
    Ok(Subject {
        id: row.get(0)?,
        name: row.get(1)?,
        url: row.get(2)?,
        grades: [row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?],
        class_grades: [row.get(7)?, row.get(8)?, row.get(9)?, row.get(10)?],
        final_recovery: row.get(11)?,
        final_grade: row.get(12)?,
        absences: row.get(13)?,
        status: row.get(14)?,
        detail_url: row.get(15)?,
        is_favorite: row.get::<_, i64>(16)? != 0,
    })
}

fn insert_subject(
    transaction: &Transaction<'_>,
    scope: &CacheScope,
    subject: &Subject,
) -> Result<(), rusqlite::Error> {
    transaction.execute(
        "INSERT INTO rust_subject_cache (
             account_scope, academic_period, id, name, url, grade1, grade2, grade3, grade4,
             class_grade1, class_grade2, class_grade3, class_grade4, final_recovery,
             final_grade, absences, status, detail_url, is_favorite
         ) VALUES (
             ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19
         )",
        params![
            scope.account_scope,
            scope.academic_period,
            subject.id,
            subject.name,
            subject.url,
            subject.grades[0],
            subject.grades[1],
            subject.grades[2],
            subject.grades[3],
            subject.class_grades[0],
            subject.class_grades[1],
            subject.class_grades[2],
            subject.class_grades[3],
            subject.final_recovery,
            subject.final_grade,
            subject.absences,
            subject.status,
            subject.detail_url,
            subject.is_favorite,
        ],
    )?;
    Ok(())
}
