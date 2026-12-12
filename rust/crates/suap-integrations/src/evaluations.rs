//! Parser for evaluations shown by the official SUAP calendar.

use scraper::{ElementRef, Html, Selector};
use std::{error::Error, fmt};
use suap_domain::EvaluationEntry;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EvaluationParseError {
    CalendarTableNotFound,
}

impl fmt::Display for EvaluationParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SUAP evaluation calendar table was not found")
    }
}

impl Error for EvaluationParseError {}

/// Parses the calendar table used by the legacy SUAP evaluation screen.
/// A valid table with zero rows is an explicit empty result; unrelated or
/// login pages fail so they cannot replace the last known cache.
pub fn parse_evaluations(html: &str) -> Result<Vec<EvaluationEntry>, EvaluationParseError> {
    let document = Html::parse_document(html);
    let table_selector = selector("table");
    let header_selector = selector("thead th, tr:first-child th");
    let row_selector = selector("tbody tr");
    let cell_selector = selector("td, th");

    let table = document
        .select(&table_selector)
        .find_map(|table| {
            let headers = table
                .select(&header_selector)
                .map(|header| normalize(&header.text().collect::<String>()))
                .collect::<Vec<_>>();
            let date = headers.iter().position(|header| {
                ["data", "dia", "quando", "periodo"]
                    .iter()
                    .any(|key| header.contains(key))
            });
            let subject = headers.iter().position(|header| {
                ["disciplina", "componente", "diario", "turma", "materia"]
                    .iter()
                    .any(|key| header.contains(key))
            });
            let title = headers.iter().position(|header| {
                [
                    "avaliacao",
                    "descricao",
                    "titulo",
                    "sigla",
                    "tipo",
                    "evento",
                ]
                .iter()
                .any(|key| header.contains(key))
            });
            (date.is_some() && (subject.is_some() || title.is_some()))
                .then_some((table, date, subject, title, headers))
        })
        .ok_or(EvaluationParseError::CalendarTableNotFound)?;

    let (table, date_column, subject_column, title_column, headers) = table;
    let date_column = date_column.expect("selected evaluation table has date column");
    let detail_column = headers.iter().position(|header| {
        ["horario", "hora", "peso", "etapa", "local"]
            .iter()
            .any(|key| header.contains(key))
    });

    Ok(table
        .select(&row_selector)
        .enumerate()
        .filter_map(|(index, row)| {
            let cells = row.select(&cell_selector).collect::<Vec<_>>();
            if cells.is_empty() {
                return None;
            }
            let raw_date = cell_text(&cells, date_column);
            let date = first_date(&raw_date)?;
            let subject =
                subject_column.map_or_else(String::new, |column| cell_text(&cells, column));
            let title = title_column.map_or_else(String::new, |column| cell_text(&cells, column));
            let detail = detail_column.map_or_else(String::new, |column| cell_text(&cells, column));
            if subject.is_empty() && title.is_empty() {
                return None;
            }
            Some(EvaluationEntry {
                id: format!("evaluation-{index}-{date}"),
                subject_name: if subject.is_empty() {
                    "Avaliação".to_owned()
                } else {
                    subject
                },
                title: if title.is_empty() {
                    "Avaliação agendada".to_owned()
                } else {
                    title
                },
                date,
                time_or_detail: detail,
            })
        })
        .collect())
}

fn first_date(value: &str) -> Option<String> {
    let mut words = value.split_whitespace().map(|word| {
        word.trim_matches(|character: char| !character.is_ascii_digit() && character != '/')
    });
    words
        .find(|word| {
            let parts = word.split('/').collect::<Vec<_>>();
            (parts.len() == 2 || parts.len() == 3)
                && parts
                    .iter()
                    .all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
                && parts[0].len() <= 2
                && parts[1].len() <= 2
                && (parts.len() == 2 || parts[2].len() == 2 || parts[2].len() == 4)
        })
        .map(str::to_owned)
}

fn cell_text(cells: &[ElementRef<'_>], index: usize) -> String {
    cells
        .get(index)
        .map(|cell| cell.text().collect::<String>().trim().to_owned())
        .unwrap_or_default()
}

fn normalize(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .replace('ç', "c")
        .replace(['á', 'à', 'â', 'ã'], "a")
        .replace(['é', 'ê'], "e")
        .replace(['í'], "i")
        .replace(['ó', 'ô', 'õ'], "o")
        .replace(['ú'], "u")
}

fn selector(query: &str) -> Selector {
    Selector::parse(query).expect("static evaluation selector is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/avaliacoes.html");

    #[test]
    fn parses_calendar_rows_and_details() {
        let evaluations = parse_evaluations(FIXTURE).expect("fixture has an evaluation table");
        assert_eq!(evaluations.len(), 2);
        assert_eq!(evaluations[0].date, "15/12/2026");
        assert_eq!(evaluations[0].subject_name, "Matemática I");
        assert_eq!(evaluations[0].title, "Prova final");
        assert_eq!(evaluations[0].time_or_detail, "08:00 · Sala 2");
    }

    #[test]
    fn accepts_an_explicitly_empty_calendar() {
        let html = "<table><thead><tr><th>Data</th><th>Disciplina</th><th>Avaliação</th></tr></thead><tbody></tbody></table>";
        assert!(parse_evaluations(html)
            .expect("valid empty calendar")
            .is_empty());
    }

    #[test]
    fn rejects_login_and_unrelated_pages() {
        for html in [
            "<html>login</html>",
            "<table><tr><th>Nome</th><th>Curso</th></tr></table>",
        ] {
            assert_eq!(
                parse_evaluations(html),
                Err(EvaluationParseError::CalendarTableNotFound)
            );
        }
    }
}
