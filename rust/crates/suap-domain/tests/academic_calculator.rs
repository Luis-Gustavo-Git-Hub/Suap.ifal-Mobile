use suap_domain::*;

#[test]
fn parses_supported_grade_formats() {
    assert_eq!(parse_grade(Some(" 7,5 ")), Some(7.5));
    assert_eq!(parse_grade(Some("-1")), Some(0.0));
    for missing in [None, Some(""), Some("--"), Some("N/A"), Some("NaN")] {
        assert_eq!(parse_grade(missing), None);
    }
}

#[test]
fn formats_grades_to_one_decimal_place() {
    assert_eq!(format_grade(Some(7.04)), "7");
    assert_eq!(format_grade(Some(7.26)), "7.3");
    assert_eq!(format_grade(None), "-");
}

#[test]
fn applies_recovery_to_first_lowest_grade_only() {
    assert_eq!(
        apply_recovery_grades([Some(2.0), Some(2.0), Some(8.0), Some(9.0)], Some(7.0)),
        [Some(7.0), Some(2.0), Some(8.0), Some(9.0)]
    );
}

#[test]
fn calculates_annual_and_semester_averages() {
    assert_eq!(
        calculate_weighted_average([Some(5.0), Some(7.0), Some(8.0), Some(9.0)], false),
        7.5
    );
    assert_eq!(
        calculate_weighted_average([Some(5.0), Some(7.0), None, None], true),
        6.0
    );
}

#[test]
fn calculates_remaining_points_and_final_exam() {
    assert_eq!(
        calculate_points_needed([Some(5.0), None, None, None], true, 6.0),
        7.0
    );
    assert_eq!(
        calculate_final_exam_needed(4.0, FINAL_EXAM_PASSING_AVERAGE),
        6.5
    );
    assert_eq!(calculate_average_with_final_exam(4.0, 6.5), 5.0);
}

#[test]
fn calculates_xp_and_levels() {
    assert_eq!(
        calculate_subject_xp([Some(7.5), Some(8.0), None, Some(6.0)]),
        215
    );
    assert_eq!(calculate_level(70), 2);
    assert_eq!(calculate_level(320), 5);
}
