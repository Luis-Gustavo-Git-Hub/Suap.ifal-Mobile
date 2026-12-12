use suap_integrations::bulletin::{parse_bulletin_metrics, parse_subjects, BulletinParseError};

const BULLETIN: &str = include_str!("fixtures/boletim.html");

#[test]
fn parses_the_legacy_bulletin_fixture() {
    let subjects = parse_subjects(BULLETIN).expect("fixture is a valid bulletin");

    assert_eq!(subjects.len(), 3);
    let math = &subjects[0];
    assert_eq!(math.id, "/edu/disciplina/101/");
    assert_eq!(math.name, "MATEMÁTICA I");
    assert_eq!(math.url, "/edu/disciplina/101/");
    assert_eq!(math.grades[0].as_deref(), Some("8.5"));
    assert_eq!(math.grades[1].as_deref(), Some("7.0"));
    assert_eq!(math.grades[2].as_deref(), Some("9.0"));
    assert_eq!(math.grades[3].as_deref(), Some("-"));
    assert_eq!(math.final_grade.as_deref(), Some("8.2"));
    assert_eq!(math.absences.as_deref(), Some("4"));
    assert_eq!(math.status, "Cursando");

    let physics = &subjects[1];
    assert_eq!(physics.name, "FÍSICA GERAL");
    assert_eq!(physics.grades[0].as_deref(), Some("6.0"));
    assert_eq!(physics.grades[1].as_deref(), Some("5.5"));

    let history = &subjects[2];
    assert_eq!(history.name, "HISTÓRIA DO BRASIL");
    assert_eq!(history.status, "Aprovado");
}

#[test]
fn parsed_bulletin_produces_academic_statistics_for_the_mobile_view() {
    let subjects = parse_subjects(BULLETIN).expect("fixture is a valid bulletin");
    let statistics = suap_domain::calculate_statistics(&subjects, None, None, None, None);

    assert_eq!(suap_domain::format_grade(statistics.overall_average), "7.8");
    let averages = statistics
        .subjects
        .iter()
        .map(|subject| suap_domain::format_grade(subject.average))
        .collect::<Vec<_>>();
    assert_eq!(averages, ["8.3", "5.8", "9.3"]);
}

#[test]
fn parses_class_average_chart_for_the_selected_stage() {
    let html = format!(
        "<a class='tab selected' href='?tab=boletim&etapa=2'>Etapa 2</a>{}<script>Highcharts.chart('notas', {{ xAxis: {{ categories: ['MATEM\\u00c1TICA I', 'FÍSICA GERAL'] }}, series: [{{ name: 'Média da Turma', data: [7.4, 6.1] }}] }});</script>",
        BULLETIN
    );
    let subjects = parse_subjects(&html).unwrap();
    assert_eq!(subjects[0].class_grades[1].as_deref(), Some("7.4"));
    assert_eq!(subjects[1].class_grades[1].as_deref(), Some("6.1"));
    assert_eq!(subjects[0].class_grades[0], None);
}

#[test]
fn skips_unrelated_wide_tables_and_keeps_detail_links() {
    let html = format!(
        "<table><tbody><tr>{}</tr></tbody></table>{}",
        "<td>Layout</td>".repeat(20),
        BULLETIN.replace(
            "<td>8.2</td>",
            "<td>8.2</td><td><a class=\"popup\" href=\"/edu/notas/101/\">Detalhes</a></td>",
        )
    );

    let subjects = parse_subjects(&html).expect("valid bulletin table is present");
    assert_eq!(subjects.len(), 3);
    assert_eq!(subjects[0].detail_url, "/edu/notas/101/");
}

#[test]
fn rejects_unrelated_tables_instead_of_returning_an_empty_bulletin() {
    let html = format!(
        "<table><thead><tr><th>Conteúdo</th></tr></thead><tbody><tr>{}</tr></tbody></table>",
        "<td>Outro conteúdo</td>".repeat(20)
    );

    assert_eq!(
        parse_subjects(&html),
        Err(BulletinParseError::TableNotFoundOrEmpty)
    );
}

#[test]
fn reports_a_bulletin_table_without_valid_subject_rows() {
    let html = r#"
        <table>
            <thead><tr><th>Disciplina</th><th>Faltas</th><th>Situação</th></tr></thead>
            <tbody><tr><td>cabeçalho repetido</td></tr></tbody>
        </table>
    "#;

    assert_eq!(
        parse_subjects(html),
        Err(BulletinParseError::IncompleteSubjectRow { row: 1, cells: 1 })
    );
}

#[test]
fn parses_attendance_and_student_class_averages_from_bulletin_footer() {
    let html = BULLETIN.replace(
        "</tbody>\n    </table>",
        "</tbody>\n        <tfoot><tr><td>Total:</td><td headers='th_ch'>1440 aulas</td><td headers='th_total_aulas'>633</td><td headers='th_total_faltas'>118</td><td headers='th_frequencia'>81,4%</td></tr></tfoot>\n    </table>\n    <p>Média do aluno: 7,86</p><p>Média da turma: 6,42</p>",
    );
    let metrics = parse_bulletin_metrics(&html);
    assert_eq!(metrics.total_classes.as_deref(), Some("1440"));
    assert_eq!(metrics.passed_classes.as_deref(), Some("633"));
    assert_eq!(metrics.global_absences.as_deref(), Some("118"));
    assert_eq!(metrics.global_frequency.as_deref(), Some("81.4"));
    assert_eq!(metrics.student_average.as_deref(), Some("7.86"));
    assert_eq!(metrics.class_average.as_deref(), Some("6.42"));
}

#[test]
fn leaves_unavailable_bulletin_metrics_absent() {
    let metrics = parse_bulletin_metrics("<main><p>Boletim indisponível</p></main>");
    assert_eq!(metrics.global_frequency, None);
    assert_eq!(metrics.global_absences, None);
    assert_eq!(metrics.total_classes, None);
    assert_eq!(metrics.passed_classes, None);
    assert_eq!(metrics.student_average, None);
    assert_eq!(metrics.class_average, None);
}

#[test]
fn rejects_a_partial_bulletin_instead_of_returning_a_destructive_snapshot() {
    let html = BULLETIN.replacen(
        "</tbody>",
        "<tr><td>QUI004</td><td>QUÍMICA</td></tr></tbody>",
        1,
    );

    assert_eq!(
        parse_subjects(&html),
        Err(BulletinParseError::IncompleteSubjectRow { row: 4, cells: 2 })
    );
}
