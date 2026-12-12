//! Parser for the schedule and diary tables served by the student's SUAP page.

use scraper::{Html, Selector};
use std::{error::Error, fmt};
use suap_domain::{DiaryEntry, ScheduleEntry};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScheduleParseError {
    ScheduleOrDiaryTableMissing,
    NoValidScheduleRows,
}

impl fmt::Display for ScheduleParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ScheduleOrDiaryTableMissing => {
                formatter.write_str("schedule and diary tables were not found")
            }
            Self::NoValidScheduleRows => {
                formatter.write_str("no valid schedule or diary rows were found")
            }
        }
    }
}

impl Error for ScheduleParseError {}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ParsedSchedule {
    pub lessons: Vec<ScheduleEntry>,
    pub diaries: Vec<DiaryEntry>,
}

/// Parses the weekly calendar and diary list used by the legacy application.
/// A login page or changed portal markup is an error, never a valid empty cache.
pub fn parse_schedule(html: &str) -> Result<ParsedSchedule, ScheduleParseError> {
    let document = Html::parse_document(html);
    let table_selector = selector(".calendario table, #horarios table, table");
    let header_selector = selector("thead tr th, tr:first-child th");
    let row_selector = selector("tbody tr");
    let cell_selector = selector("td, th");
    let item_selector = selector("li.calendario-item, div.calendario-item");
    let definition_selector = selector("dl");
    let definition_value_selector = selector("dd");
    let emphasis_selector = selector("strong, b, span.disciplina");
    let small_selector = selector("small");

    let schedule_tables = document
        .select(&table_selector)
        .filter(|table| {
            let headers = table
                .select(&header_selector)
                .map(|header| normalize(&header.text().collect::<String>()))
                .collect::<Vec<_>>();
            headers.iter().any(|header| {
                header.starts_with("seg") || header == "2" || header.starts_with("segunda")
            })
        })
        .collect::<Vec<_>>();
    let diary_table = document.select(&selector("#diarios table")).next();

    if schedule_tables.is_empty() && diary_table.is_none() {
        return Err(ScheduleParseError::ScheduleOrDiaryTableMissing);
    }

    let mut parsed = ParsedSchedule::default();
    for table in schedule_tables {
        let mut headers = table
            .select(&header_selector)
            .map(|header| header.text().collect::<String>().trim().to_owned())
            .collect::<Vec<_>>();
        if headers.len() < 2 {
            headers = [
                "Aulas", "Segunda", "Terça", "Quarta", "Quinta", "Sexta", "Sábado", "Domingo",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect();
        }
        let shift = headers
            .first()
            .cloned()
            .unwrap_or_else(|| "Aulas".to_owned());
        let days = headers
            .iter()
            .skip(1)
            .filter(|day| !day.trim().is_empty())
            .cloned()
            .collect::<Vec<_>>();

        for row in table.select(&row_selector) {
            let cells = row.select(&cell_selector).collect::<Vec<_>>();
            if cells.is_empty() {
                continue;
            }
            let row_text = normalize(&row.text().collect::<String>());
            if [
                "segunda",
                "terça",
                "terca",
                "quarta",
                "quinta",
                "sexta",
                "matutino",
                "vespertino",
                "noturno",
            ]
            .iter()
            .any(|marker| row_text.contains(marker))
            {
                continue;
            }

            let time_slot = cells[0].text().collect::<String>().trim().to_owned();
            if time_slot.len() < 3 || !time_slot.contains('-') && !time_slot.contains('–') {
                continue;
            }

            if cells.len() == 2
                && normalize(&cells[1].text().collect::<String>()).contains("intervalo")
            {
                let covered_days = cells[1]
                    .value()
                    .attr("colspan")
                    .and_then(|value| value.parse::<usize>().ok())
                    .unwrap_or(days.len())
                    .min(days.len());
                for day in days.iter().take(covered_days) {
                    parsed.lessons.push(make_lesson(
                        day,
                        &time_slot,
                        &shift,
                        "",
                        "Intervalo",
                        "",
                        "",
                    ));
                }
                continue;
            }

            for (day_index, cell) in cells.iter().skip(1).enumerate() {
                if day_index >= days.len() {
                    break;
                }
                let day = &days[day_index];
                let cell_text = cell.text().collect::<String>().trim().to_owned();
                if cell_text.is_empty() {
                    continue;
                }

                if normalize(&cell_text).contains("intervalo") {
                    parsed.lessons.push(make_lesson(
                        day,
                        &time_slot,
                        &shift,
                        "",
                        "Intervalo",
                        "",
                        "",
                    ));
                    continue;
                }

                let items = cell.select(&item_selector).collect::<Vec<_>>();
                if !items.is_empty() {
                    for item in items {
                        let code = item
                            .select(&small_selector)
                            .next()
                            .map(|small| small.text().collect::<String>())
                            .unwrap_or_default()
                            .trim()
                            .trim_matches(['(', ')'])
                            .to_owned();
                        let name = item
                            .value()
                            .attr("title")
                            .map(str::trim)
                            .filter(|title| !title.is_empty())
                            .map(str::to_owned)
                            .or_else(|| {
                                item.select(&emphasis_selector).next().map(|element| {
                                    element.text().collect::<String>().trim().to_owned()
                                })
                            })
                            .unwrap_or_else(|| cell_text.clone());
                        if name.len() < 2 {
                            continue;
                        }
                        let details = item
                            .select(&definition_value_selector)
                            .map(|value| value.text().collect::<String>().trim().to_owned())
                            .filter(|value| !value.is_empty())
                            .collect::<Vec<_>>();
                        let room = details.first().cloned().unwrap_or_default();
                        let teacher = if details.len() > 2 {
                            details[2..].join(", ")
                        } else if details.len() == 2 && !details[1].contains(&code) {
                            details[1].clone()
                        } else {
                            String::new()
                        };
                        parsed.lessons.push(make_lesson(
                            day, &time_slot, &shift, &code, &name, &teacher, &room,
                        ));
                    }
                    continue;
                }

                let definitions = cell.select(&definition_selector).collect::<Vec<_>>();
                if !definitions.is_empty() {
                    for definition in definitions {
                        let code = definition
                            .select(&small_selector)
                            .next()
                            .map(|small| small.text().collect::<String>())
                            .unwrap_or_default()
                            .trim()
                            .trim_matches(['(', ')'])
                            .to_owned();
                        let name = definition
                            .select(&emphasis_selector)
                            .next()
                            .map(|element| element.text().collect::<String>().trim().to_owned())
                            .unwrap_or_else(|| {
                                definition.text().collect::<String>().trim().to_owned()
                            });
                        if name.len() < 2 {
                            continue;
                        }
                        let details = definition
                            .select(&definition_value_selector)
                            .map(|value| value.text().collect::<String>().trim().to_owned())
                            .filter(|value| !value.is_empty())
                            .collect::<Vec<_>>();
                        parsed.lessons.push(make_lesson(
                            day,
                            &time_slot,
                            &shift,
                            &code,
                            &name,
                            details.get(2).map_or("", String::as_str),
                            details.first().map_or("", String::as_str),
                        ));
                    }
                } else {
                    parsed
                        .lessons
                        .push(make_lesson(day, &time_slot, &shift, "", &cell_text, "", ""));
                }
            }
        }
    }

    if let Some(table) = diary_table {
        for row in table.select(&row_selector) {
            let cells = row.select(&selector("td")).collect::<Vec<_>>();
            if cells.len() < 4 {
                continue;
            }
            let component_values = cells[1]
                .select(&definition_value_selector)
                .map(|value| value.text().collect::<String>().trim().to_owned())
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>();
            parsed.diaries.push(DiaryEntry {
                code: cells[0].text().collect::<String>().trim().to_owned(),
                component: component_values
                    .first()
                    .cloned()
                    .unwrap_or_else(|| cells[1].text().collect::<String>().trim().to_owned()),
                teacher: component_values.get(1).cloned().unwrap_or_default(),
                room: cells[2].text().collect::<String>().trim().to_owned(),
                schedule_code: cells[3].text().collect::<String>().trim().to_owned(),
            });
        }
    }

    if parsed.lessons.is_empty() && parsed.diaries.is_empty() {
        Err(ScheduleParseError::NoValidScheduleRows)
    } else {
        Ok(parsed)
    }
}

fn make_lesson(
    day: &str,
    time_slot: &str,
    shift: &str,
    code: &str,
    name: &str,
    teacher: &str,
    room: &str,
) -> ScheduleEntry {
    ScheduleEntry {
        id: format!(
            "{}|{}|{}|{}",
            day.trim(),
            time_slot.trim(),
            code.trim(),
            name.trim()
        ),
        day_of_week: day.trim().to_owned(),
        time_slot: time_slot.trim().to_owned(),
        shift: shift.trim().to_owned(),
        subject_code: code.trim().to_owned(),
        subject_name: name.trim().to_owned(),
        teacher: teacher.trim().to_owned(),
        room: room.trim().to_owned(),
    }
}

fn normalize(value: &str) -> String {
    value.trim().to_lowercase()
}

fn selector(query: &str) -> Selector {
    Selector::parse(query).expect("static schedule selector is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/horarios.html");

    #[test]
    fn parses_weekly_lessons_and_diary_metadata() {
        let schedule = parse_schedule(FIXTURE).expect("fixture is valid");
        assert_eq!(schedule.lessons.len(), 10);
        assert_eq!(schedule.lessons[0].day_of_week, "Segunda");
        assert_eq!(schedule.lessons[0].subject_code, "MAT001");
        assert_eq!(schedule.lessons[0].teacher, "Prof. Silva");
        assert_eq!(schedule.lessons[0].room, "Sala 12");
        assert_eq!(schedule.lessons[5].subject_name, "Intervalo");
        assert_eq!(schedule.diaries.len(), 2);
        assert_eq!(schedule.diaries[1].schedule_code, "3M12");
    }

    #[test]
    fn rejects_a_login_page_instead_of_clearing_cached_schedule() {
        let login = "<form><input id='id_username'><input id='id_password'></form>";
        assert_eq!(
            parse_schedule(login),
            Err(ScheduleParseError::ScheduleOrDiaryTableMissing)
        );
    }

    #[test]
    fn accepts_a_valid_diary_table_without_schedule_grid() {
        let html = "<div id='diarios'><table><tbody><tr><td>MAT001</td><td><dl><dd>Matemática</dd><dd>Docente</dd></dl></td><td>Sala 2</td><td>2M12</td></tr></tbody></table></div>";
        let result = parse_schedule(html).expect("diary row is valid");
        assert!(result.lessons.is_empty());
        assert_eq!(result.diaries[0].teacher, "Docente");
    }
}
