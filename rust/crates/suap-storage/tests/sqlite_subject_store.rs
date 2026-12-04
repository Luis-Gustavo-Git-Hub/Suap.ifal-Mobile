use std::sync::atomic::{AtomicU64, Ordering};
use suap_domain::Subject;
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

#[test]
fn cache_is_partitioned_by_account_and_academic_period() {
    let mut store = SqliteSubjectStore::open_in_memory().unwrap();
    let student_a = CacheScope::new("matricula-a", "2026.1").unwrap();
    let student_b = CacheScope::new("matricula-b", "2026.1").unwrap();
    let next_period = CacheScope::new("matricula-a", "2026.2").unwrap();

    store
        .sync_subjects(&student_a, &[subject("101", "Matemática")])
        .unwrap();
    store
        .sync_subjects(&student_b, &[subject("202", "Física")])
        .unwrap();
    store
        .sync_subjects(&next_period, &[subject("303", "História")])
        .unwrap();

    assert_eq!(
        store.load_subjects(&student_a).unwrap()[0].name,
        "Matemática"
    );
    assert_eq!(store.load_subjects(&student_b).unwrap()[0].name, "Física");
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
    store.sync_subjects(&scope, &[row]).unwrap();

    let retained = store.sync_subjects(&scope, &[]).unwrap();

    assert_eq!(retained.len(), 1);
    assert!(retained[0].is_favorite);
    assert!(!store.set_favorite(&scope, "missing", true).unwrap());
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
            .sync_subjects(&scope, &[subject("101", "Matemática")])
            .unwrap();
    }
    let store = SqliteSubjectStore::open(&path).unwrap();

    assert_eq!(store.load_subjects(&scope).unwrap()[0].name, "Matemática");
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn scope_requires_account_and_period() {
    assert!(matches!(
        CacheScope::new(" ", "2026.1"),
        Err(StorageError::EmptyScopeField("account_id"))
    ));
    assert!(matches!(
        CacheScope::new("student", " "),
        Err(StorageError::EmptyScopeField("academic_period"))
    ));
}
