//! Parser for the event tables in SUAP's academic calendar.

use scraper::{ElementRef, Html, Selector};
use std::{error::Error, fmt};
use suap_domain::AcademicEvent;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AcademicCalendarParseError {
    CalendarTableNotFound,
}

impl fmt::Display for AcademicCalendarParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SUAP academic calendar table was not found")
    }
}

impl Error for AcademicCalendarParseError {}

/// Finds the official calendar page linked from SUAP's authenticated home.
/// Returns only a same-origin path so callers never send the session cookie to
/// an arbitrary host. The caller can use `/edu/calendarioacademico/` when no
/// matching link is present.
pub fn academic_calendar_path(home_html: &str) -> Option<String> {
    let document = Html::parse_document(home_html);
    let links = selector("a[href]");
    for link in document.select(&links) {
        let href = link.value().attr("href")?.trim();
        let label = normalize(&link.text().collect::<String>());
        let is_calendar_link = label.contains("calendario completo")
            || label.contains("calendario academico")
            || href.contains("/edu/calendarioacademico/")
            || href.contains("/edu/calendario/");
        if !is_calendar_link {
            continue;
        }
        let path = if href.starts_with("https://suap.ifal.edu.br/") {
            href.strip_prefix("https://suap.ifal.edu.br")?
        } else if href.starts_with('/') && !href.starts_with("//") {
            href
        } else {
            continue;
        };
        if path.contains("/edu/calendarioacademico/") || path.contains("/edu/calendario/") {
            return Some(path.to_owned());
        }
    }
    None
}

/// Parses date and event tables used by the legacy academic calendar.
/// A recognized table without rows is an explicit empty calendar; a login or
/// unrelated page is an error so callers keep the previous cache.
pub fn parse_academic_calendar(
    html: &str,
    default_year: i32,
) -> Result<Vec<AcademicEvent>, AcademicCalendarParseError> {
    let document = Html::parse_document(html);
    let heading_text = document
        .select(&selector("h1, h2, h3, caption, .titulo"))
        .map(|heading| heading.text().collect::<String>())
        .collect::<Vec<_>>()
        .join(" ");
    let calendar_year = heading_text
        .split(|character: char| !character.is_ascii_digit())
        .find_map(|token| {
            let year = token.parse::<i32>().ok()?;
            (1900..=2200).contains(&year).then_some(year)
        })
        .unwrap_or(default_year);
    let table_selector = selector("table");
    let header_selector = selector("thead th, tr:first-child th");
    let row_selector = selector("tbody tr, tr:not(:first-child)");
    let cell_selector = selector("td");

    let mut recognized_table = false;
    let mut events = Vec::new();
    for (table_index, table) in document.select(&table_selector).enumerate() {
        let headers = table
            .select(&header_selector)
            .map(|header| normalize(&header.text().collect::<String>()))
            .collect::<Vec<_>>();
        let saturday_table = headers.iter().any(|header| header.contains("sabado"))
            && headers.iter().any(|header| header.contains("semana"));
        let description_column = headers.iter().position(|header| {
            ["descricao", "evento", "comemoracao", "atividade"]
                .iter()
                .any(|marker| header.contains(marker))
        });
        let start_column = headers.iter().position(|header| {
            ["inicio", "data", "quando"]
                .iter()
                .any(|marker| header.contains(marker))
        });
        if !saturday_table && (description_column.is_none() || start_column.is_none()) {
            continue;
        }
        recognized_table = true;

        let end_column = headers.iter().position(|header| {
            ["fim", "termino", "final"]
                .iter()
                .any(|marker| header.contains(marker))
        });
        for row in table.select(&row_selector) {
            let cells = row.select(&cell_selector).collect::<Vec<_>>();
            if cells.len() < 2 {
                continue;
            }

            let (date_info, description) = if saturday_table {
                let date = cell_text(&cells, 1);
                let weekday = cells.get(2).map(text).unwrap_or_default();
                let description = if weekday.is_empty() {
                    "Sábado letivo".to_owned()
                } else {
                    format!("Sábado letivo ({weekday})")
                };
                (date, description)
            } else {
                let date = cell_text(&cells, start_column.expect("recognized date column"));
                let end = end_column.map(|column| cell_text(&cells, column));
                let date_info = end
                    .filter(|end| !end.is_empty() && end != &date)
                    .map(|end| format!("{date} a {end}"))
                    .unwrap_or(date);
                (
                    date_info,
                    cell_text(
                        &cells,
                        description_column.expect("recognized description column"),
                    ),
                )
            };
            if description.is_empty() {
                continue;
            }
            let Some((start_date, end_date)) = parse_date_range(&date_info, calendar_year) else {
                continue;
            };
            let row_index = events.len();
            events.push(AcademicEvent {
                id: format!("academic-{table_index}-{row_index}-{start_date}"),
                date_info,
                description,
                start_date,
                end_date,
            });
        }
    }

    if recognized_table {
        Ok(events)
    } else {
        Err(AcademicCalendarParseError::CalendarTableNotFound)
    }
}

fn parse_date_range(value: &str, default_year: i32) -> Option<(String, String)> {
    let dates = value
        .split_whitespace()
        .filter_map(|word| {
            let token = word
                .trim_matches(|character: char| !character.is_ascii_digit() && character != '/');
            parse_date(token, default_year)
        })
        .collect::<Vec<_>>();
    let start = dates.first()?.clone();
    let end = dates.get(1).cloned().unwrap_or_else(|| start.clone());
    Some((start, end))
}

fn parse_date(value: &str, default_year: i32) -> Option<String> {
    let parts = value.split('/').collect::<Vec<_>>();
    if parts.len() != 2 && parts.len() != 3 {
        return None;
    }
    let day = parts[0].parse::<u32>().ok()?;
    let month = parts[1].parse::<u32>().ok()?;
    let year = parts
        .get(2)
        .and_then(|year| year.parse::<i32>().ok())
        .unwrap_or(default_year);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
        2 => 28,
        _ => return None,
    };
    if day == 0 || day > days_in_month || !(1900..=2200).contains(&year) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

fn cell_text(cells: &[ElementRef<'_>], index: usize) -> String {
    cells.get(index).map(text).unwrap_or_default()
}

fn text(element: &ElementRef<'_>) -> String {
    element.text().collect::<String>().trim().to_owned()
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
    Selector::parse(query).expect("static academic-calendar selector is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/calendario_academico.html");

    #[test]
    fn discovers_only_a_same_origin_academic_calendar_link() {
        let html = r#"<a href="https://suap.ifal.edu.br/edu/calendarioacademico/24/">Calendário Acadêmico</a>"#;
        assert_eq!(
            academic_calendar_path(html).as_deref(),
            Some("/edu/calendarioacademico/24/")
        );
        let external =
            r#"<a href="https://example.org/edu/calendarioacademico/">Calendário Completo</a>"#;
        assert_eq!(academic_calendar_path(external), None);
        let protocol_relative =
            r#"<a href="//example.org/edu/calendarioacademico/">Calendário</a>"#;
        assert_eq!(academic_calendar_path(protocol_relative), None);
    }

    #[test]
    fn parses_events_and_ranges_with_default_year() {
        let events = parse_academic_calendar(FIXTURE, 2026).expect("calendar fixture");
        assert_eq!(events.len(), 3);
        assert_eq!(events[0].description, "Início do semestre letivo");
        assert_eq!(events[0].start_date, "2026-02-09");
        assert_eq!(events[0].end_date, "2026-02-09");
        assert_eq!(events[1].start_date, "2026-07-06");
        assert_eq!(events[1].end_date, "2026-07-17");
        assert_eq!(events[2].description, "Sábado letivo (Segunda-feira)");
    }

    #[test]
    fn accepts_a_recognized_empty_calendar() {
        let html =
            "<table><thead><tr><th>Data</th><th>Descrição</th></tr></thead><tbody></tbody></table>";
        assert!(parse_academic_calendar(html, 2026)
            .expect("empty but valid calendar")
            .is_empty());
    }

    #[test]
    fn rejects_login_and_unrelated_tables() {
        for html in [
            "<html>login</html>",
            "<table><tr><th>Disciplina</th><th>Nota</th></tr></table>",
        ] {
            assert_eq!(
                parse_academic_calendar(html, 2026),
                Err(AcademicCalendarParseError::CalendarTableNotFound)
            );
        }
    }

    #[test]
    fn rejects_impossible_dates_without_discarding_other_rows() {
        let html = "<table><tr><th>Data</th><th>Descrição</th></tr><tbody><tr><td>31/02</td><td>Inválida</td></tr><tr><td>01/03</td><td>Válida</td></tr></tbody></table>";
        let events = parse_academic_calendar(html, 2026).expect("calendar table");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].description, "Válida");
    }

    #[test]
    fn prefers_the_year_shown_on_the_calendar_page() {
        let html = "<h1>Calendário Acadêmico 2025</h1><table><tr><th>Data</th><th>Descrição</th></tr><tbody><tr><td>01/08</td><td>Retorno</td></tr></tbody></table>";
        let events = parse_academic_calendar(html, 2026).expect("calendar with title year");
        assert_eq!(events[0].start_date, "2025-08-01");
    }
}
