use std::sync::atomic::{AtomicU64, Ordering};
use suap_domain::{
    AcademicEvent, BulletinMetrics, DiaryEntry, EvaluationEntry, Notice, NoticeAttachment,
    NoticeDetail, ScheduleEntry, Subject, SubjectClassEntry, SubjectMaterial, TeacherContact,
};
use suap_storage::{CacheScope, SqliteSubjectStore, StorageError};

fn subject(id: &str, name: &str) -> Subject {
    Subject {
        id: id.to_owned(),
        name: name.to_owned(),
        url: format!("/edu/disciplina/{id}/"),
        grades: [Some("8.0".to_owned()), Some("7.5".to_owned()), None, None],
        status: "Cursando".to_owned(),
        ..Subject::default()
    }
}

fn schedule_lesson(id: &str, day: &str, name: &str) -> ScheduleEntry {
    ScheduleEntry {
        id: id.to_owned(),
        day_of_week: day.to_owned(),
        time_slot: "07:30 - 08:20".to_owned(),
        shift: "Matutino".to_owned(),
        subject_code: "MAT001".to_owned(),
        subject_name: name.to_owned(),
        teacher: "Prof. Silva".to_owned(),
        room: "Sala 12".to_owned(),
    }
}

fn academic_event(id: &str, description: &str) -> AcademicEvent {
    AcademicEvent {
        id: id.to_owned(),
        date_info: "09/02/2026".to_owned(),
        description: description.to_owned(),
        start_date: "2026-02-09".to_owned(),
        end_date: "2026-02-09".to_owned(),
    }
}

#[test]
fn cache_is_partitioned_by_account_and_academic_period() {
    let mut store = SqliteSubjectStore::open_in_memory().unwrap();
    let student_a = CacheScope::new("account-a", "2026.1").unwrap();
    let student_b = CacheScope::new("account-b", "2026.1").unwrap();
    let next_period = CacheScope::new("account-a", "2026.2").unwrap();

    store
        .sync_subjects(
            &student_a,
            &[subject("101", "Matemática")],
            1_750_000_000_000,
        )
        .unwrap();
    store
        .sync_subjects(&student_b, &[subject("202", "Física")], 1_750_000_000_001)
        .unwrap();
    store
        .sync_subjects(
            &next_period,
            &[subject("303", "História")],
            1_750_000_000_002,
        )
        .unwrap();

    assert_eq!(
        store.load_subjects(&student_a).unwrap()[0].name,
        "Matemática"
    );
    assert_eq!(store.load_subjects(&student_b).unwrap()[0].name, "Física");
    assert_eq!(
        store.last_synced_at_ms(&student_a).unwrap(),
        Some(1_750_000_000_000)
    );
    assert_eq!(
        store.last_synced_at_ms(&student_b).unwrap(),
        Some(1_750_000_000_001)
    );
    assert_eq!(
        store.load_subjects(&next_period).unwrap()[0].name,
        "História"
    );
}

#[test]
fn empty_refresh_preserves_last_valid_rows_and_favorites() {
    let mut store = SqliteSubjectStore::open_in_memory().unwrap();
    let scope = CacheScope::new("student", "2026.1").unwrap();
    let mut row = subject("101", "Matemática");
    row.is_favorite = true;
    store
        .sync_subjects(&scope, &[row], 1_750_000_000_000)
        .unwrap();

    let retained = store.sync_subjects(&scope, &[], 1_750_000_000_100).unwrap();

    assert_eq!(retained.len(), 1);
    assert!(retained[0].is_favorite);
    assert_eq!(
        store.last_synced_at_ms(&scope).unwrap(),
        Some(1_750_000_000_000)
    );
    assert!(!store.set_favorite(&scope, "missing", true).unwrap());
}

#[test]
fn favorite_toggle_persists_across_reopen_without_crossing_accounts() {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "suap-favorite-{}-{}.sqlite",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let student_a = CacheScope::new("account-a", "2026.1").unwrap();
    let student_b = CacheScope::new("account-b", "2026.1").unwrap();
    {
        let mut store = SqliteSubjectStore::open(&path).unwrap();
        store
            .sync_subjects(&student_a, &[subject("101", "Matemática")], 1)
            .unwrap();
        store
            .sync_subjects(&student_b, &[subject("101", "Matemática")], 1)
            .unwrap();
        assert!(store.set_favorite(&student_a, "101", true).unwrap());
    }
    {
        let store = SqliteSubjectStore::open(&path).unwrap();
        assert!(store.load_subjects(&student_a).unwrap()[0].is_favorite);
        assert!(!store.load_subjects(&student_b).unwrap()[0].is_favorite);
    }
    let _ = std::fs::remove_file(path);
}

#[test]
fn empty_refresh_without_cache_does_not_create_a_success_timestamp() {
    let mut store = SqliteSubjectStore::open_in_memory().unwrap();
    let scope = CacheScope::new("student", "2026.1").unwrap();

    assert!(store
        .sync_subjects(&scope, &[], 1_750_000_000_000)
        .unwrap()
        .is_empty());
    assert_eq!(store.last_synced_at_ms(&scope).unwrap(), None);
}

#[test]
fn cache_survives_reopening_the_sqlite_file() {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "suap-storage-{}-{}.sqlite",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let scope = CacheScope::new("student", "2026.1").unwrap();
    {
        let mut store = SqliteSubjectStore::open(&path).unwrap();
        store
            .sync_subjects(&scope, &[subject("101", "Matemática")], 1_750_000_000_000)
            .unwrap();
    }
    let store = SqliteSubjectStore::open(&path).unwrap();

    assert_eq!(store.load_subjects(&scope).unwrap()[0].name, "Matemática");
    assert_eq!(
        store.last_synced_at_ms(&scope).unwrap(),
        Some(1_750_000_000_000)
    );
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn scope_requires_account_and_period() {
    assert!(matches!(
        CacheScope::new(" ", "2026.1"),
        Err(StorageError::EmptyScopeField("account_scope"))
    ));
    assert!(matches!(
        CacheScope::new("student", " "),
        Err(StorageError::EmptyScopeField("academic_period"))
    ));
}

#[test]
fn schedule_and_diaries_survive_reopening_the_database() {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "suap-schedule-{}-{}.sqlite",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let scope = CacheScope::new("account-a", "active").unwrap();
    {
        let mut store = SqliteSubjectStore::open(&path).unwrap();
        store
            .sync_schedule(
                &scope,
                &[schedule_lesson("mon-1", "Segunda", "Matemática")],
                &[DiaryEntry {
                    code: "MAT001".into(),
                    component: "Matemática".into(),
                    teacher: "Prof. Silva".into(),
                    room: "Sala 12".into(),
                    schedule_code: "2M12".into(),
                }],
                1234,
            )
            .unwrap();
    }
    let store = SqliteSubjectStore::open(&path).unwrap();

    assert_eq!(
        store.load_schedule(&scope).unwrap()[0].subject_name,
        "Matemática"
    );
    assert_eq!(store.load_diaries(&scope).unwrap()[0].schedule_code, "2M12");
    assert_eq!(
        store.last_module_synced_at_ms(&scope, "schedule").unwrap(),
        Some(1234)
    );
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn notice_cache_accepts_a_valid_empty_inbox_and_keeps_accounts_separate() {
    let mut store = SqliteSubjectStore::open_in_memory().unwrap();
    let student_a = CacheScope::new("account-a", "active").unwrap();
    let student_b = CacheScope::new("account-b", "active").unwrap();
    store
        .sync_notices(
            &student_a,
            &[Notice {
                id: "/admin/edu/mensagem/1/".into(),
                sender: "Coordenação".into(),
                subject: "Aviso".into(),
                date: "12/12/2026".into(),
                is_read: false,
                detail_url: "/admin/edu/mensagem/1/".into(),
            }],
            100,
        )
        .unwrap();
    store.sync_notices(&student_a, &[], 200).unwrap();

    assert!(store.load_notices(&student_a).unwrap().is_empty());
    assert_eq!(
        store
            .last_module_synced_at_ms(&student_a, "notices")
            .unwrap(),
        Some(200)
    );
    assert_eq!(
        store
            .last_module_synced_at_ms(&student_b, "notices")
            .unwrap(),
        None
    );
}

#[test]
fn notice_details_and_attachments_survive_reopen_and_are_isolated_by_account() {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "suap-notice-detail-{}-{}.sqlite",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let student_a = CacheScope::new("account-a", "active").unwrap();
    let student_b = CacheScope::new("account-b", "active").unwrap();
    let detail = NoticeDetail {
        content: "Compareça amanhã.".to_owned(),
        attachments: vec![NoticeAttachment {
            name: "Comunicado.pdf".to_owned(),
            url: "https://suap.ifal.edu.br/media/comunicado.pdf".to_owned(),
        }],
    };
    {
        let mut store = SqliteSubjectStore::open(&path).unwrap();
        store
            .save_notice_detail(&student_a, "notice-1", &detail)
            .unwrap();
        assert_eq!(
            store.load_notice_detail(&student_b, "notice-1").unwrap(),
            None
        );
    }

    let store = SqliteSubjectStore::open(&path).unwrap();
    assert_eq!(
        store.load_notice_detail(&student_a, "notice-1").unwrap(),
        Some(detail)
    );
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn teacher_contacts_are_editable_case_insensitively_and_account_scoped() {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "suap-teacher-contact-{}-{}.sqlite",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let student_a = CacheScope::new("account-a", "active").unwrap();
    let student_b = CacheScope::new("account-b", "active").unwrap();
    {
        let store = SqliteSubjectStore::open(&path).unwrap();
        store
            .save_teacher_contact(
                &student_a,
                &TeacherContact {
                    name: "Professora Ana".into(),
                    email: "ana@exemplo.edu.br".into(),
                },
            )
            .unwrap();
        store
            .save_teacher_contact(
                &student_a,
                &TeacherContact {
                    name: " professora ANA ".into(),
                    email: "ana.nova@exemplo.edu.br".into(),
                },
            )
            .unwrap();
    }
    let store = SqliteSubjectStore::open(&path).unwrap();
    assert_eq!(
        store.load_teacher_contacts(&student_a).unwrap(),
        vec![TeacherContact {
            name: "professora ANA".into(),
            email: "ana.nova@exemplo.edu.br".into(),
        }]
    );
    assert!(store.load_teacher_contacts(&student_b).unwrap().is_empty());
    assert!(store
        .delete_teacher_contact(&student_a, "PROFESSORA ANA")
        .unwrap());
    assert!(store.load_teacher_contacts(&student_a).unwrap().is_empty());
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn subject_materials_survive_reopen_and_are_isolated_by_account_and_subject() {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "suap-material-cache-{}-{}.sqlite",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let account_a = CacheScope::new("account-a", "active").unwrap();
    let account_b = CacheScope::new("account-b", "active").unwrap();
    let material = SubjectMaterial {
        title: "Apostila de cálculo".into(),
        url: "https://suap.ifal.edu.br/media/edu/material/apostila.pdf".into(),
        date: "10/12/2026".into(),
    };
    {
        let store = SqliteSubjectStore::open(&path).unwrap();
        store
            .save_subject_materials(
                &account_a,
                "/edu/aluno_disciplina/1/",
                std::slice::from_ref(&material),
            )
            .unwrap();
        store
            .save_subject_materials(&account_a, "/edu/aluno_disciplina/2/", &[])
            .unwrap();
    }
    let store = SqliteSubjectStore::open(&path).unwrap();
    assert_eq!(
        store
            .load_subject_materials(&account_a, "/edu/aluno_disciplina/1/")
            .unwrap(),
        vec![material]
    );
    assert!(store
        .load_subject_materials(&account_a, "/edu/aluno_disciplina/2/")
        .unwrap()
        .is_empty());
    assert!(store
        .load_subject_materials(&account_b, "/edu/aluno_disciplina/1/")
        .unwrap()
        .is_empty());
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn subject_class_history_survives_reopen_and_is_account_scoped() {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "suap-class-history-{}-{}.sqlite",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let account_a = CacheScope::new("account-a", "active").unwrap();
    let account_b = CacheScope::new("account-b", "active").unwrap();
    let entry = SubjectClassEntry {
        id: "class-0-10/12/2026".into(),
        date: "10/12/2026".into(),
        stage: "3ª etapa".into(),
        class_count: "2".into(),
        absences: "0".into(),
        content: "Funções e limites".into(),
        teacher: "Professora Ana".into(),
    };
    {
        let store = SqliteSubjectStore::open(&path).unwrap();
        store
            .save_subject_classes(
                &account_a,
                "/edu/disciplina/101/",
                std::slice::from_ref(&entry),
            )
            .unwrap();
    }
    let store = SqliteSubjectStore::open(&path).unwrap();
    assert_eq!(
        store
            .load_subject_classes(&account_a, "/edu/disciplina/101/")
            .unwrap(),
        vec![entry]
    );
    assert!(store
        .load_subject_classes(&account_b, "/edu/disciplina/101/")
        .unwrap()
        .is_empty());
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn bulletin_metrics_survive_reopen_and_are_account_scoped() {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "suap-bulletin-metrics-{}-{}.sqlite",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let account_a = CacheScope::new("account-a", "active").unwrap();
    let account_b = CacheScope::new("account-b", "active").unwrap();
    let metrics = BulletinMetrics {
        global_frequency: Some("81.4".into()),
        global_absences: Some("118".into()),
        total_classes: Some("1440".into()),
        passed_classes: Some("633".into()),
        student_average: Some("7.86".into()),
        class_average: Some("6.42".into()),
    };
    {
        let store = SqliteSubjectStore::open(&path).unwrap();
        store.save_bulletin_metrics(&account_a, &metrics).unwrap();
    }
    let store = SqliteSubjectStore::open(&path).unwrap();
    assert_eq!(
        store.load_bulletin_metrics(&account_a).unwrap(),
        Some(metrics)
    );
    assert_eq!(store.load_bulletin_metrics(&account_b).unwrap(), None);
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn evaluation_cache_survives_reopen_and_accepts_a_valid_empty_calendar() {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "suap-evaluations-{}-{}.sqlite",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let scope = CacheScope::new("account-a", "active").unwrap();
    {
        let mut store = SqliteSubjectStore::open(&path).unwrap();
        store
            .sync_evaluations(
                &scope,
                &[EvaluationEntry {
                    id: "exam-1".into(),
                    subject_name: "Matemática I".into(),
                    title: "Prova final".into(),
                    date: "15/12/2026".into(),
                    time_or_detail: "08:00 · Sala 2".into(),
                }],
                100,
            )
            .unwrap();
    }
    {
        let store = SqliteSubjectStore::open(&path).unwrap();
        assert_eq!(
            store.load_evaluations(&scope).unwrap()[0].title,
            "Prova final"
        );
        assert_eq!(
            store
                .last_module_synced_at_ms(&scope, "evaluations")
                .unwrap(),
            Some(100)
        );
    }
    let mut store = SqliteSubjectStore::open(&path).unwrap();
    store.sync_evaluations(&scope, &[], 200).unwrap();
    assert!(store.load_evaluations(&scope).unwrap().is_empty());
    assert_eq!(
        store
            .last_module_synced_at_ms(&scope, "evaluations")
            .unwrap(),
        Some(200)
    );
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn academic_calendar_cache_survives_reopen_and_isolated_by_account() {
    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "suap-calendar-{}-{}.sqlite",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let student_a = CacheScope::new("account-a", "2026.1").unwrap();
    let student_b = CacheScope::new("account-b", "2026.1").unwrap();
    {
        let mut store = SqliteSubjectStore::open(&path).unwrap();
        store
            .sync_academic_events(
                &student_a,
                &[academic_event("semester-start", "Início do semestre")],
                1_750_000_000_000,
            )
            .unwrap();
    }
    let mut store = SqliteSubjectStore::open(&path).unwrap();

    assert_eq!(
        store.load_academic_events(&student_a).unwrap()[0].description,
        "Início do semestre"
    );
    assert!(store.load_academic_events(&student_b).unwrap().is_empty());
    assert_eq!(
        store
            .last_module_synced_at_ms(&student_a, "academic_calendar")
            .unwrap(),
        Some(1_750_000_000_000)
    );
    store
        .sync_academic_events(&student_a, &[], 1_750_000_000_100)
        .unwrap();
    assert!(store.load_academic_events(&student_a).unwrap().is_empty());
    assert_eq!(
        store
            .last_module_synced_at_ms(&student_a, "academic_calendar")
            .unwrap(),
        Some(1_750_000_000_100)
    );
    drop(store);
    std::fs::remove_file(path).unwrap();
}
