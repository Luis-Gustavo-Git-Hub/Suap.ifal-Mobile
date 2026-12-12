//! Local SQLite cache for the Rust mobile application.

use rusqlite::{params, Connection, OptionalExtension, Transaction};
use std::{error::Error, fmt, path::Path};
use suap_domain::{
    merge_subjects, AcademicEvent, BulletinMetrics, DiaryEntry, EvaluationEntry, Notice,
    NoticeAttachment, NoticeDetail, ScheduleEntry, Subject, SubjectClassEntry, SubjectMaterial,
    TeacherContact,
};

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
    EmptyContactName,
    Sqlite(rusqlite::Error),
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyScopeField(field) => {
                write!(formatter, "cache scope field {field} cannot be empty")
            }
            Self::EmptyContactName => formatter.write_str("teacher contact name cannot be empty"),
            Self::Sqlite(error) => write!(formatter, "SQLite cache error: {error}"),
        }
    }
}

impl Error for StorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::EmptyScopeField(_) => None,
            Self::EmptyContactName => None,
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
             );
             CREATE TABLE IF NOT EXISTS rust_bulletin_metrics_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 global_frequency TEXT,
                 global_absences TEXT,
                 total_classes TEXT,
                 passed_classes TEXT,
                 student_average TEXT,
                 class_average TEXT,
                 PRIMARY KEY (account_scope, academic_period)
             );
             CREATE TABLE IF NOT EXISTS rust_schedule_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 id TEXT NOT NULL,
                 day_of_week TEXT NOT NULL,
                 time_slot TEXT NOT NULL,
                 shift TEXT NOT NULL,
                 subject_code TEXT NOT NULL,
                 subject_name TEXT NOT NULL,
                 teacher TEXT NOT NULL,
                 room TEXT NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, id)
             );
             CREATE TABLE IF NOT EXISTS rust_diary_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 code TEXT NOT NULL,
                 component TEXT NOT NULL,
                 teacher TEXT NOT NULL,
                 room TEXT NOT NULL,
                 schedule_code TEXT NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, code)
             );
             CREATE TABLE IF NOT EXISTS rust_teacher_contact_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 normalized_name TEXT NOT NULL,
                 name TEXT NOT NULL,
                 email TEXT NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, normalized_name)
             );
             CREATE TABLE IF NOT EXISTS rust_subject_material_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 subject_id TEXT NOT NULL,
                 url TEXT NOT NULL,
                 title TEXT NOT NULL,
                 date TEXT NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, subject_id, url)
             );
             CREATE TABLE IF NOT EXISTS rust_subject_class_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 subject_id TEXT NOT NULL,
                 id TEXT NOT NULL,
                 date TEXT NOT NULL,
                 stage TEXT NOT NULL,
                 class_count TEXT NOT NULL,
                 absences TEXT NOT NULL,
                 content TEXT NOT NULL,
                 teacher TEXT NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, subject_id, id)
             );
             CREATE TABLE IF NOT EXISTS rust_notice_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 id TEXT NOT NULL,
                 sender TEXT NOT NULL,
                 subject TEXT NOT NULL,
                 date TEXT NOT NULL,
                 is_read INTEGER NOT NULL,
                 detail_url TEXT NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, id)
             );
             CREATE TABLE IF NOT EXISTS rust_notice_detail_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 notice_id TEXT NOT NULL,
                 content TEXT NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, notice_id)
             );
             CREATE TABLE IF NOT EXISTS rust_notice_attachment_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 notice_id TEXT NOT NULL,
                 position INTEGER NOT NULL,
                 name TEXT NOT NULL,
                 url TEXT NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, notice_id, position)
             );
             CREATE TABLE IF NOT EXISTS rust_evaluation_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 id TEXT NOT NULL,
                 subject_name TEXT NOT NULL,
                 title TEXT NOT NULL,
                 date TEXT NOT NULL,
                 time_or_detail TEXT NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, id)
             );
             CREATE TABLE IF NOT EXISTS rust_academic_event_cache (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 id TEXT NOT NULL,
                 date_info TEXT NOT NULL,
                 description TEXT NOT NULL,
                 start_date TEXT NOT NULL,
                 end_date TEXT NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, id)
             );
             CREATE TABLE IF NOT EXISTS rust_module_metadata (
                 account_scope TEXT NOT NULL,
                 academic_period TEXT NOT NULL,
                 module TEXT NOT NULL,
                 last_synced_at_ms INTEGER NOT NULL,
                 PRIMARY KEY (account_scope, academic_period, module)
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

    pub fn load_bulletin_metrics(
        &self,
        scope: &CacheScope,
    ) -> Result<Option<BulletinMetrics>, StorageError> {
        let metrics = self
            .connection
            .query_row(
                "SELECT global_frequency, global_absences, total_classes, passed_classes,
                        student_average, class_average
                 FROM rust_bulletin_metrics_cache
                 WHERE account_scope = ?1 AND academic_period = ?2",
                params![scope.account_scope, scope.academic_period],
                |row| {
                    Ok(BulletinMetrics {
                        global_frequency: row.get(0)?,
                        global_absences: row.get(1)?,
                        total_classes: row.get(2)?,
                        passed_classes: row.get(3)?,
                        student_average: row.get(4)?,
                        class_average: row.get(5)?,
                    })
                },
            )
            .optional()?;
        Ok(metrics)
    }

    pub fn save_bulletin_metrics(
        &self,
        scope: &CacheScope,
        metrics: &BulletinMetrics,
    ) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO rust_bulletin_metrics_cache (
                 account_scope, academic_period, global_frequency, global_absences,
                 total_classes, passed_classes, student_average, class_average
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT (account_scope, academic_period) DO UPDATE SET
                 global_frequency = excluded.global_frequency,
                 global_absences = excluded.global_absences,
                 total_classes = excluded.total_classes,
                 passed_classes = excluded.passed_classes,
                 student_average = excluded.student_average,
                 class_average = excluded.class_average",
            params![
                scope.account_scope,
                scope.academic_period,
                metrics.global_frequency,
                metrics.global_absences,
                metrics.total_classes,
                metrics.passed_classes,
                metrics.student_average,
                metrics.class_average
            ],
        )?;
        Ok(())
    }

    pub fn load_schedule(&self, scope: &CacheScope) -> Result<Vec<ScheduleEntry>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT id, day_of_week, time_slot, shift, subject_code, subject_name, teacher, room
             FROM rust_schedule_cache
             WHERE account_scope = ?1 AND academic_period = ?2
             ORDER BY CASE day_of_week
                 WHEN 'Segunda' THEN 1 WHEN 'Terça' THEN 2 WHEN 'Terca' THEN 2
                 WHEN 'Quarta' THEN 3 WHEN 'Quinta' THEN 4 WHEN 'Sexta' THEN 5
                 WHEN 'Sábado' THEN 6 WHEN 'Sabado' THEN 6 WHEN 'Domingo' THEN 7 ELSE 8 END,
                 time_slot, subject_name COLLATE NOCASE",
        )?;
        let entries = statement
            .query_map(params![scope.account_scope, scope.academic_period], |row| {
                Ok(ScheduleEntry {
                    id: row.get(0)?,
                    day_of_week: row.get(1)?,
                    time_slot: row.get(2)?,
                    shift: row.get(3)?,
                    subject_code: row.get(4)?,
                    subject_name: row.get(5)?,
                    teacher: row.get(6)?,
                    room: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    pub fn load_diaries(&self, scope: &CacheScope) -> Result<Vec<DiaryEntry>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT code, component, teacher, room, schedule_code
             FROM rust_diary_cache
             WHERE account_scope = ?1 AND academic_period = ?2
             ORDER BY component COLLATE NOCASE",
        )?;
        let entries = statement
            .query_map(params![scope.account_scope, scope.academic_period], |row| {
                Ok(DiaryEntry {
                    code: row.get(0)?,
                    component: row.get(1)?,
                    teacher: row.get(2)?,
                    room: row.get(3)?,
                    schedule_code: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    /// Replaces a schedule only with a non-empty parsed snapshot.
    pub fn sync_schedule(
        &mut self,
        scope: &CacheScope,
        lessons: &[ScheduleEntry],
        diaries: &[DiaryEntry],
        synced_at_ms: i64,
    ) -> Result<(), StorageError> {
        if lessons.is_empty() && diaries.is_empty() {
            return Ok(());
        }
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "DELETE FROM rust_schedule_cache WHERE account_scope = ?1 AND academic_period = ?2",
            params![scope.account_scope, scope.academic_period],
        )?;
        transaction.execute(
            "DELETE FROM rust_diary_cache WHERE account_scope = ?1 AND academic_period = ?2",
            params![scope.account_scope, scope.academic_period],
        )?;
        for lesson in lessons {
            transaction.execute(
                "INSERT INTO rust_schedule_cache (
                     account_scope, academic_period, id, day_of_week, time_slot, shift,
                     subject_code, subject_name, teacher, room
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    scope.account_scope,
                    scope.academic_period,
                    lesson.id,
                    lesson.day_of_week,
                    lesson.time_slot,
                    lesson.shift,
                    lesson.subject_code,
                    lesson.subject_name,
                    lesson.teacher,
                    lesson.room
                ],
            )?;
        }
        for diary in diaries {
            transaction.execute(
                "INSERT INTO rust_diary_cache (
                     account_scope, academic_period, code, component, teacher, room, schedule_code
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    scope.account_scope,
                    scope.academic_period,
                    diary.code,
                    diary.component,
                    diary.teacher,
                    diary.room,
                    diary.schedule_code
                ],
            )?;
        }
        update_module_timestamp(&transaction, scope, "schedule", synced_at_ms)?;
        transaction.commit()?;
        Ok(())
    }

    pub fn load_teacher_contacts(
        &self,
        scope: &CacheScope,
    ) -> Result<Vec<TeacherContact>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT name, email FROM rust_teacher_contact_cache
             WHERE account_scope = ?1 AND academic_period = ?2
             ORDER BY name COLLATE NOCASE",
        )?;
        let contacts = statement
            .query_map(params![scope.account_scope, scope.academic_period], |row| {
                Ok(TeacherContact {
                    name: row.get(0)?,
                    email: row.get(1)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(contacts)
    }

    pub fn save_teacher_contact(
        &self,
        scope: &CacheScope,
        contact: &TeacherContact,
    ) -> Result<(), StorageError> {
        let name = contact.name.trim();
        if name.is_empty() {
            return Err(StorageError::EmptyContactName);
        }
        let normalized_name = name.to_lowercase();
        self.connection.execute(
            "INSERT INTO rust_teacher_contact_cache (
                 account_scope, academic_period, normalized_name, name, email
             ) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (account_scope, academic_period, normalized_name) DO UPDATE
             SET name = excluded.name, email = excluded.email",
            params![
                scope.account_scope,
                scope.academic_period,
                normalized_name,
                name,
                contact.email.trim()
            ],
        )?;
        Ok(())
    }

    pub fn delete_teacher_contact(
        &self,
        scope: &CacheScope,
        name: &str,
    ) -> Result<bool, StorageError> {
        let normalized_name = name.trim().to_lowercase();
        let changed = self.connection.execute(
            "DELETE FROM rust_teacher_contact_cache
             WHERE account_scope = ?1 AND academic_period = ?2 AND normalized_name = ?3",
            params![scope.account_scope, scope.academic_period, normalized_name],
        )?;
        Ok(changed > 0)
    }

    pub fn load_subject_materials(
        &self,
        scope: &CacheScope,
        subject_id: &str,
    ) -> Result<Vec<SubjectMaterial>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT title, url, date FROM rust_subject_material_cache
             WHERE account_scope = ?1 AND academic_period = ?2 AND subject_id = ?3
             ORDER BY title COLLATE NOCASE, url",
        )?;
        let materials = statement
            .query_map(
                params![scope.account_scope, scope.academic_period, subject_id],
                |row| {
                    Ok(SubjectMaterial {
                        title: row.get(0)?,
                        url: row.get(1)?,
                        date: row.get(2)?,
                    })
                },
            )?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(materials)
    }

    /// Replaces one subject's material list atomically, including a confirmed
    /// empty list, without changing any other account or subject cache.
    pub fn save_subject_materials(
        &self,
        scope: &CacheScope,
        subject_id: &str,
        materials: &[SubjectMaterial],
    ) -> Result<(), StorageError> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(
            "DELETE FROM rust_subject_material_cache
             WHERE account_scope = ?1 AND academic_period = ?2 AND subject_id = ?3",
            params![scope.account_scope, scope.academic_period, subject_id],
        )?;
        for material in materials.iter().take(100) {
            if material.url.trim().is_empty() {
                continue;
            }
            transaction.execute(
                "INSERT INTO rust_subject_material_cache (
                     account_scope, academic_period, subject_id, url, title, date
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    scope.account_scope,
                    scope.academic_period,
                    subject_id,
                    material.url,
                    material.title,
                    material.date
                ],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn load_subject_classes(
        &self,
        scope: &CacheScope,
        subject_id: &str,
    ) -> Result<Vec<SubjectClassEntry>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT id, date, stage, class_count, absences, content, teacher
             FROM rust_subject_class_cache
             WHERE account_scope = ?1 AND academic_period = ?2 AND subject_id = ?3
             ORDER BY date DESC, id",
        )?;
        let entries = statement
            .query_map(
                params![scope.account_scope, scope.academic_period, subject_id],
                |row| {
                    Ok(SubjectClassEntry {
                        id: row.get(0)?,
                        date: row.get(1)?,
                        stage: row.get(2)?,
                        class_count: row.get(3)?,
                        absences: row.get(4)?,
                        content: row.get(5)?,
                        teacher: row.get(6)?,
                    })
                },
            )?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(entries)
    }

    /// Atomically replaces the saved history for one account and subject.
    pub fn save_subject_classes(
        &self,
        scope: &CacheScope,
        subject_id: &str,
        entries: &[SubjectClassEntry],
    ) -> Result<(), StorageError> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(
            "DELETE FROM rust_subject_class_cache
             WHERE account_scope = ?1 AND academic_period = ?2 AND subject_id = ?3",
            params![scope.account_scope, scope.academic_period, subject_id],
        )?;
        for entry in entries.iter().take(500) {
            if entry.id.trim().is_empty() {
                continue;
            }
            transaction.execute(
                "INSERT INTO rust_subject_class_cache (
                     account_scope, academic_period, subject_id, id, date, stage,
                     class_count, absences, content, teacher
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    scope.account_scope,
                    scope.academic_period,
                    subject_id,
                    entry.id,
                    entry.date,
                    entry.stage,
                    entry.class_count,
                    entry.absences,
                    entry.content,
                    entry.teacher
                ],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn load_notices(&self, scope: &CacheScope) -> Result<Vec<Notice>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT id, sender, subject, date, is_read, detail_url
             FROM rust_notice_cache
             WHERE account_scope = ?1 AND academic_period = ?2
             ORDER BY date DESC, subject COLLATE NOCASE",
        )?;
        let notices = statement
            .query_map(params![scope.account_scope, scope.academic_period], |row| {
                Ok(Notice {
                    id: row.get(0)?,
                    sender: row.get(1)?,
                    subject: row.get(2)?,
                    date: row.get(3)?,
                    is_read: row.get::<_, i64>(4)? != 0,
                    detail_url: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(notices)
    }

    /// A structurally valid empty inbox replaces the previous notice snapshot.
    pub fn sync_notices(
        &mut self,
        scope: &CacheScope,
        notices: &[Notice],
        synced_at_ms: i64,
    ) -> Result<(), StorageError> {
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "DELETE FROM rust_notice_cache WHERE account_scope = ?1 AND academic_period = ?2",
            params![scope.account_scope, scope.academic_period],
        )?;
        for notice in notices {
            transaction.execute(
                "INSERT INTO rust_notice_cache (
                     account_scope, academic_period, id, sender, subject, date, is_read, detail_url
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    scope.account_scope,
                    scope.academic_period,
                    notice.id,
                    notice.sender,
                    notice.subject,
                    notice.date,
                    notice.is_read,
                    notice.detail_url
                ],
            )?;
        }
        update_module_timestamp(&transaction, scope, "notices", synced_at_ms)?;
        transaction.commit()?;
        Ok(())
    }

    pub fn load_notice_detail(
        &self,
        scope: &CacheScope,
        notice_id: &str,
    ) -> Result<Option<NoticeDetail>, StorageError> {
        let content = self
            .connection
            .query_row(
                "SELECT content FROM rust_notice_detail_cache
                 WHERE account_scope = ?1 AND academic_period = ?2 AND notice_id = ?3",
                params![scope.account_scope, scope.academic_period, notice_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        let Some(content) = content else {
            return Ok(None);
        };

        let mut statement = self.connection.prepare(
            "SELECT name, url FROM rust_notice_attachment_cache
             WHERE account_scope = ?1 AND academic_period = ?2 AND notice_id = ?3
             ORDER BY position",
        )?;
        let attachments = statement
            .query_map(
                params![scope.account_scope, scope.academic_period, notice_id],
                |row| {
                    Ok(NoticeAttachment {
                        name: row.get(0)?,
                        url: row.get(1)?,
                    })
                },
            )?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(NoticeDetail {
            content,
            attachments,
        }))
    }

    pub fn save_notice_detail(
        &mut self,
        scope: &CacheScope,
        notice_id: &str,
        detail: &NoticeDetail,
    ) -> Result<(), StorageError> {
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "INSERT INTO rust_notice_detail_cache (account_scope, academic_period, notice_id, content)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (account_scope, academic_period, notice_id) DO UPDATE
             SET content = excluded.content",
            params![scope.account_scope, scope.academic_period, notice_id, detail.content],
        )?;
        transaction.execute(
            "DELETE FROM rust_notice_attachment_cache
             WHERE account_scope = ?1 AND academic_period = ?2 AND notice_id = ?3",
            params![scope.account_scope, scope.academic_period, notice_id],
        )?;
        for (position, attachment) in detail.attachments.iter().enumerate() {
            transaction.execute(
                "INSERT INTO rust_notice_attachment_cache (
                     account_scope, academic_period, notice_id, position, name, url
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    scope.account_scope,
                    scope.academic_period,
                    notice_id,
                    position as i64,
                    attachment.name,
                    attachment.url
                ],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn load_evaluations(
        &self,
        scope: &CacheScope,
    ) -> Result<Vec<EvaluationEntry>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT id, subject_name, title, date, time_or_detail
             FROM rust_evaluation_cache
             WHERE account_scope = ?1 AND academic_period = ?2
             ORDER BY date, subject_name COLLATE NOCASE",
        )?;
        let evaluations = statement
            .query_map(params![scope.account_scope, scope.academic_period], |row| {
                Ok(EvaluationEntry {
                    id: row.get(0)?,
                    subject_name: row.get(1)?,
                    title: row.get(2)?,
                    date: row.get(3)?,
                    time_or_detail: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(evaluations)
    }

    /// A valid calendar replaces the previous snapshot, including a valid empty calendar.
    pub fn sync_evaluations(
        &mut self,
        scope: &CacheScope,
        evaluations: &[EvaluationEntry],
        synced_at_ms: i64,
    ) -> Result<(), StorageError> {
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "DELETE FROM rust_evaluation_cache WHERE account_scope = ?1 AND academic_period = ?2",
            params![scope.account_scope, scope.academic_period],
        )?;
        for evaluation in evaluations {
            transaction.execute(
                "INSERT INTO rust_evaluation_cache (
                     account_scope, academic_period, id, subject_name, title, date, time_or_detail
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    scope.account_scope,
                    scope.academic_period,
                    evaluation.id,
                    evaluation.subject_name,
                    evaluation.title,
                    evaluation.date,
                    evaluation.time_or_detail
                ],
            )?;
        }
        update_module_timestamp(&transaction, scope, "evaluations", synced_at_ms)?;
        transaction.commit()?;
        Ok(())
    }

    pub fn load_academic_events(
        &self,
        scope: &CacheScope,
    ) -> Result<Vec<AcademicEvent>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT id, date_info, description, start_date, end_date
             FROM rust_academic_event_cache
             WHERE account_scope = ?1 AND academic_period = ?2
             ORDER BY start_date, description COLLATE NOCASE",
        )?;
        let events = statement
            .query_map(params![scope.account_scope, scope.academic_period], |row| {
                Ok(AcademicEvent {
                    id: row.get(0)?,
                    date_info: row.get(1)?,
                    description: row.get(2)?,
                    start_date: row.get(3)?,
                    end_date: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(events)
    }

    /// A valid calendar replaces the previous snapshot, including a valid empty calendar.
    pub fn sync_academic_events(
        &mut self,
        scope: &CacheScope,
        events: &[AcademicEvent],
        synced_at_ms: i64,
    ) -> Result<(), StorageError> {
        let transaction = self.connection.transaction()?;
        transaction.execute(
            "DELETE FROM rust_academic_event_cache WHERE account_scope = ?1 AND academic_period = ?2",
            params![scope.account_scope, scope.academic_period],
        )?;
        for event in events {
            transaction.execute(
                "INSERT INTO rust_academic_event_cache (
                     account_scope, academic_period, id, date_info, description, start_date, end_date
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    scope.account_scope,
                    scope.academic_period,
                    event.id,
                    event.date_info,
                    event.description,
                    event.start_date,
                    event.end_date
                ],
            )?;
        }
        update_module_timestamp(&transaction, scope, "academic_calendar", synced_at_ms)?;
        transaction.commit()?;
        Ok(())
    }

    pub fn last_module_synced_at_ms(
        &self,
        scope: &CacheScope,
        module: &str,
    ) -> Result<Option<i64>, StorageError> {
        let timestamp = self
            .connection
            .query_row(
                "SELECT last_synced_at_ms FROM rust_module_metadata
                 WHERE account_scope = ?1 AND academic_period = ?2 AND module = ?3",
                params![scope.account_scope, scope.academic_period, module],
                |row| row.get(0),
            )
            .optional()?;
        Ok(timestamp)
    }
}

fn update_module_timestamp(
    transaction: &Transaction<'_>,
    scope: &CacheScope,
    module: &str,
    synced_at_ms: i64,
) -> Result<(), rusqlite::Error> {
    transaction.execute(
        "INSERT INTO rust_module_metadata (account_scope, academic_period, module, last_synced_at_ms)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (account_scope, academic_period, module) DO UPDATE
         SET last_synced_at_ms = excluded.last_synced_at_ms",
        params![
            scope.account_scope,
            scope.academic_period,
            module,
            synced_at_ms
        ],
    )?;
    Ok(())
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
