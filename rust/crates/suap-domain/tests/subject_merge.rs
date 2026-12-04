use suap_domain::{merge_subjects, Subject};

#[test]
fn empty_refresh_keeps_the_existing_cache() {
    let existing = vec![Subject {
        id: "/edu/disciplina/101/".to_owned(),
        name: "Matemática".to_owned(),
        is_favorite: true,
        ..Subject::default()
    }];

    assert_eq!(merge_subjects(&existing, &[]), existing);
}

#[test]
fn refresh_preserves_favorite_and_local_fields_when_remote_fields_are_blank() {
    let existing = vec![Subject {
        id: "/edu/disciplina/101/".to_owned(),
        name: "Matemática".to_owned(),
        url: "/edu/disciplina/101/".to_owned(),
        detail_url: "/edu/notas/101/".to_owned(),
        class_grades: [
            Some("7.1".to_owned()),
            Some("7.2".to_owned()),
            Some("7.3".to_owned()),
            Some("7.4".to_owned()),
        ],
        is_favorite: true,
        ..Subject::default()
    }];
    let incoming = vec![Subject {
        id: "/edu/disciplina/101/".to_owned(),
        name: "Matemática".to_owned(),
        class_grades: [None, Some(" ".to_owned()), Some("8.3".to_owned()), None],
        ..Subject::default()
    }];

    let merged = merge_subjects(&existing, &incoming);

    assert_eq!(merged.len(), 1);
    assert!(merged[0].is_favorite);
    assert_eq!(merged[0].url, "/edu/disciplina/101/");
    assert_eq!(merged[0].detail_url, "/edu/notas/101/");
    assert_eq!(
        merged[0].class_grades,
        [
            Some("7.1".to_owned()),
            Some("7.2".to_owned()),
            Some("8.3".to_owned()),
            Some("7.4".to_owned()),
        ]
    );
}

#[test]
fn stable_id_uses_url_and_name_matching_falls_back_when_the_url_changes() {
    let existing = vec![Subject {
        id: String::new(),
        name: " Física Geral ".to_owned(),
        url: String::new(),
        is_favorite: true,
        ..Subject::default()
    }];
    let incoming = vec![Subject {
        name: "Física Geral".to_owned(),
        url: "/edu/disciplina/202/".to_owned(),
        ..Subject::default()
    }];

    let merged = merge_subjects(&existing, &incoming);

    assert_eq!(merged[0].id, "/edu/disciplina/202/");
    assert!(merged[0].is_favorite);
}

#[test]
fn nonempty_refresh_drops_subjects_that_are_no_longer_returned() {
    let existing = vec![
        Subject {
            id: "1".to_owned(),
            name: "Matemática".to_owned(),
            ..Subject::default()
        },
        Subject {
            id: "2".to_owned(),
            name: "Física".to_owned(),
            ..Subject::default()
        },
    ];
    let incoming = vec![Subject {
        id: "1".to_owned(),
        name: "Matemática".to_owned(),
        ..Subject::default()
    }];

    let merged = merge_subjects(&existing, &incoming);

    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].id, "1");
}

#[test]
fn duplicate_names_do_not_copy_state_to_an_ambiguous_subject() {
    let existing = vec![
        Subject {
            id: "/old/section-a/".to_owned(),
            name: "Matemática I".to_owned(),
            is_favorite: true,
            ..Subject::default()
        },
        Subject {
            id: "/old/section-b/".to_owned(),
            name: "MATEMÁTICA I".to_owned(),
            is_favorite: false,
            ..Subject::default()
        },
    ];
    let incoming = vec![
        Subject {
            id: "/new/section-a/".to_owned(),
            name: "Matemática I".to_owned(),
            ..Subject::default()
        },
        Subject {
            id: "/new/section-b/".to_owned(),
            name: "Matemática I".to_owned(),
            ..Subject::default()
        },
    ];

    let merged = merge_subjects(&existing, &incoming);

    assert_eq!(merged.len(), 2);
    assert!(merged.iter().all(|subject| !subject.is_favorite));
}
