//! Parser for the SUAP bulletin table used by the mobile application.

use scraper::{ElementRef, Html, Selector};
use std::{error::Error, fmt};
use suap_domain::Subject;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BulletinParseError {
    TableNotFoundOrEmpty,
    NoValidSubjects,
    IncompleteSubjectRow {
        row: usize,
        cells: usize,
    },
    MissingSubjectName {
        row: usize,
    },
}

impl fmt::Display for BulletinParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TableNotFoundOrEmpty => {
                formatter.write_str("bulletin table was not found or contains no rows")
            }
            Self::NoValidSubjects => {
                formatter.write_str("no valid subjects could be parsed from the bulletin")
            }
            Self::IncompleteSubjectRow { row, cells } => write!(
                formatter,
                "bulletin row {row} has {cells} cells; expected at least 16"
            ),
            Self::MissingSubjectName { row } => {
                write!(formatter, "bulletin row {row} has no subject name")
            }
        }
    }
}

impl Error for BulletinParseError {}

/// Parses the active bulletin table while ignoring unrelated tables in the page.
///
/// The selectors and column positions match the legacy SUAP parser. Empty
/// placeholder rows are ignored; any malformed non-empty row fails the whole
/// parse so callers can keep the last valid cached bulletin.
pub fn parse_subjects(html: &str) -> Result<Vec<Subject>, BulletinParseError> {
    let document = Html::parse_document(html);
    let table_selector = selector("table");
    let header_selector = selector("thead th, tr:first-child th");
    let row_selector = selector("tbody tr");
    let cell_selector = selector("td");
    let link_selector = selector("a[href]");
    let detail_link_selector = selector("a.popup[href]");

    let bulletin_tables = document
        .select(&table_selector)
        .filter(|table| {
            let headers = table
                .select(&header_selector)
                .flat_map(|header| header.text())
                .collect::<String>()
                .to_lowercase();
            (headers.contains("disciplina") || headers.contains("componente"))
                && (headers.contains("falta") || headers.contains("situa"))
        })
        .collect::<Vec<_>>();

    let rows = bulletin_tables
        .iter()
        .flat_map(|table| {
            table
                .select(&row_selector)
                .filter(|row| nearest_table(row).is_some_and(|owner| owner == *table))
        })
        .collect::<Vec<_>>();

    if rows.is_empty() {
        return Err(BulletinParseError::TableNotFoundOrEmpty);
    }

    let mut subjects = Vec::new();
    for (row_index, row) in rows.into_iter().enumerate() {
        let cells = row
            .select(&cell_selector)
            .map(text_content)
            .collect::<Vec<_>>();

        // Ignore truly empty placeholders. A non-empty row in the selected
        // bulletin table must have the columns used below; skipping a broken
        // row would turn a partial parse into a destructive cache refresh.
        if cells.iter().all(String::is_empty) {
            continue;
        }
        if cells.len() < 16 {
            return Err(BulletinParseError::IncompleteSubjectRow {
                row: row_index + 1,
                cells: cells.len(),
            });
        }

        let mut name = cells.get(1).cloned().unwrap_or_default();
        if name.is_empty() {
            return Err(BulletinParseError::MissingSubjectName { row: row_index + 1 });
        }
        if name.starts_with("INT") {
            if let Some((_, subject_name)) = name.split_once(" - ") {
                name = subject_name.trim().to_owned();
            }
        }
        if name.is_empty() {
            return Err(BulletinParseError::MissingSubjectName { row: row_index + 1 });
        }

        let url = row
            .select(&cell_selector)
            .nth(1)
            .and_then(|cell| cell.select(&link_selector).next())
            .and_then(|link| link.value().attr("href"))
            .unwrap_or_default()
            .trim()
            .to_owned();
        let detail_url = row
            .select(&detail_link_selector)
            .next()
            .and_then(|link| link.value().attr("href"))
            .unwrap_or_default()
            .trim()
            .to_owned();
        let grade = |index: usize| cells.get(index).cloned();

        subjects.push(Subject {
            id: if url.is_empty() {
                name.clone()
            } else {
                url.clone()
            },
            name,
            url,
            grades: [grade(7), grade(9), grade(11), grade(13)],
            final_grade: grade(15),
            absences: grade(4),
            status: grade(6).unwrap_or_default(),
            detail_url,
            ..Subject::default()
        });
    }

    if subjects.is_empty() {
        Err(BulletinParseError::NoValidSubjects)
    } else {
        Ok(subjects)
    }
}

fn selector(query: &str) -> Selector {
    Selector::parse(query).expect("static bulletin selector is valid")
}

fn nearest_table<'a>(element: &ElementRef<'a>) -> Option<ElementRef<'a>> {
    element
        .ancestors()
        .filter_map(ElementRef::wrap)
        .find(|ancestor| ancestor.value().name() == "table")
}

fn text_content(element: ElementRef<'_>) -> String {
    element.text().collect::<String>().trim().to_owned()
}
