use suap_domain::*;

fn subject(name: &str, grades: [Option<&str>; 4], status: &str) -> Subject {
    Subject {
        name: name.into(),
        grades: grades.map(|grade| grade.map(str::to_owned)),
        status: status.into(),
        ..Subject::default()
    }
}

#[test]
fn empty_snapshot_does_not_invent_averages() {
    let result = calculate_statistics(&[], None, None, None, None);
    assert!(!result.has_data());
    assert_eq!(result.overall_average, None);
    assert_eq!(result.global_frequency, None);
    let empty = subject("Matemática", [None; 4], "");
    assert_eq!(required_average(&empty, PASSING_AVERAGE), Some(6.0));
}

#[test]
fn ongoing_subject_and_needed_average_follow_academic_weights() {
    let item = subject("Matemática", [Some("8,0"), None, None, None], "Cursando");
    let result = calculate_statistics(std::slice::from_ref(&item), None, None, None, None);
    assert_eq!(result.subjects[0].status, AcademicStatus::Ongoing);
    assert_eq!(result.stages[0].student_average, Some(8.0));
    assert_eq!(required_average(&item, PASSING_AVERAGE), Some(5.5));
}

#[test]
fn class_comparison_skips_missing_class_grades() {
    let mut physics = subject("Física", [Some("8"), None, None, None], "");
    physics.class_grades[0] = Some("6".into());
    let biology = subject("Biologia", [Some("7"), None, None, None], "");
    let result = calculate_statistics(&[physics, biology], None, None, None, None);
    assert_eq!(result.above_class_percent, Some(100.0));
    assert_eq!(result.stages[0].class_average, Some(6.0));
}

#[test]
fn parses_attendance_and_reports_recovery_state() {
    let item = subject("Física", [Some("4"), None, None, None], "Em recuperação");
    let result = calculate_statistics(&[item], Some("72,5%"), Some("11"), Some("80"), Some("40"));
    assert_eq!(result.subjects[0].status, AcademicStatus::Recovery);
    assert_eq!(result.global_frequency, Some(72.5));
    assert_eq!(result.global_absences, Some(11));
}
