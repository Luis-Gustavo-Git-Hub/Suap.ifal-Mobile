//! Parser for the lesson history tab of an official SUAP discipline page.

use scraper::{Html, Selector};
use std::{error::Error, fmt};
use suap_domain::SubjectClassEntry;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassesParseError;

impl fmt::Display for ClassesParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SUAP discipline lesson history was not recognized")
    }
}

impl Error for ClassesParseError {}

/// Parses rows from the aulas tab, including a confirmed empty table.
pub fn parse_subject_classes(html: &str) -> Result<Vec<SubjectClassEntry>, ClassesParseError> {
    let document = Html::parse_document(html);
    let table_selector = selector("div[data-tab='aulas'] table, #aulas table, table");
    let header_selector = selector("thead th, tr:first-child th");
    let row_selector = selector("tbody tr");
    let cell_selector = selector("td");
    let mut selected_table = None;
    let mut columns = None;

    for table in document.select(&table_selector) {
        let headers = table
            .select(&header_selector)
            .map(|header| normalize(&header.text().collect::<String>()))
            .collect::<Vec<_>>();
        let date = headers.iter().position(|header| header.contains("data"));
        let content = headers
            .iter()
            .position(|header| header.contains("conteudo") || header == "aula");
        if let (Some(date), Some(content)) = (date, content) {
            let stage = headers.iter().position(|header| header.contains("etapa"));
            let class_count = headers
                .iter()
                .position(|header| header.contains("aulas") || header.contains("número de aula"));
            let absences = headers.iter().position(|header| header.contains("falta"));
            let teacher = headers
                .iter()
                .position(|header| header.contains("prof") || header.contains("docente"));
            selected_table = Some(table);
            columns = Some((date, stage, class_count, absences, content, teacher));
            break;
        }
    }

    let table = selected_table.ok_or(ClassesParseError)?;
    let (date_column, stage_column, count_column, absences_column, content_column, teacher_column) =
        columns.expect("recognized table has columns");
    let rows = table.select(&row_selector).collect::<Vec<_>>();
    let mut entries = Vec::new();
    for (index, row) in rows.into_iter().enumerate() {
        let cells = row.select(&cell_selector).collect::<Vec<_>>();
        if cells.is_empty() {
            continue;
        }
        let get = |column: Option<usize>| {
            column
                .and_then(|column| cells.get(column))
                .map(|cell| cell.text().collect::<String>().trim().to_owned())
                .unwrap_or_default()
        };
        let date = get(Some(date_column));
        let content = get(Some(content_column));
        if date.is_empty() && content.is_empty() {
            continue;
        }
        entries.push(SubjectClassEntry {
            id: format!("class-{index}-{}", date),
            date,
            stage: get(stage_column),
            class_count: get(count_column),
            absences: get(absences_column),
            content,
            teacher: get(teacher_column),
        });
    }
    Ok(entries)
}

fn normalize(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .replace('ç', "c")
        .replace(['á', 'à', 'â', 'ã'], "a")
        .replace(['é', 'ê'], "e")
        .replace('í', "i")
        .replace(['ó', 'ô', 'õ'], "o")
        .replace('ú', "u")
}

fn selector(query: &str) -> Selector {
    Selector::parse(query).expect("static classes selector is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/aulas.html");

    #[test]
    fn parses_class_history_columns_from_official_fixture() {
        let classes = parse_subject_classes(FIXTURE).unwrap();
        assert_eq!(classes.len(), 2);
        assert_eq!(classes[0].date, "10/12/2026");
        assert_eq!(classes[0].stage, "3ª etapa");
        assert_eq!(classes[0].class_count, "2");
        assert_eq!(classes[0].absences, "0");
        assert_eq!(classes[0].content, "Funções e limites");
        assert_eq!(classes[0].teacher, "Professora Ana");
    }

    #[test]
    fn accepts_a_recognized_empty_class_history() {
        let html =
            "<table><thead><tr><th>Data</th><th>Conteúdo</th></tr></thead><tbody></tbody></table>";
        assert!(parse_subject_classes(html).unwrap().is_empty());
    }

    #[test]
    fn rejects_login_and_unrelated_pages() {
        assert!(parse_subject_classes("<h1>Login SUAP</h1>").is_err());
        assert!(
            parse_subject_classes("<table><thead><tr><th>Nome</th></tr></thead></table>").is_err()
        );
    }
}
