//! Parser for the SUAP bulletin table used by the mobile application.

use scraper::{ElementRef, Html, Selector};
use std::{error::Error, fmt};
use suap_domain::{BulletinMetrics, Subject};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BulletinParseError {
    TableNotFoundOrEmpty,
    NoValidSubjects,
    IncompleteSubjectRow { row: usize, cells: usize },
    MissingSubjectName { row: usize },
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
        apply_current_stage_class_averages(&mut subjects, &document);
        Ok(subjects)
    }
}

fn apply_current_stage_class_averages(subjects: &mut [Subject], document: &Html) {
    let stage_selector = selector("a.tab.selected, li.active a");
    let stage = document
        .select(&stage_selector)
        .next()
        .and_then(|link| link.value().attr("href"))
        .and_then(|href| href.split("etapa=").nth(1))
        .and_then(|value| {
            value
                .chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
                .parse::<usize>()
                .ok()
        })
        .filter(|stage| (1..=4).contains(stage))
        .unwrap_or(1)
        - 1;

    let script_selector = selector("script");
    let scripts = document.select(&script_selector);
    for script in scripts {
        let source = script.text().collect::<String>();
        let normalized = normalize_label(&source);
        if !normalized.contains("categories") || !normalized.contains("media da turma") {
            continue;
        }
        let Some(categories) = extract_js_array(&source, "categories") else {
            continue;
        };
        let Some(values) = extract_named_series_data(&source, "Média da Turma") else {
            continue;
        };
        let categories = split_js_array(categories)
            .iter()
            .map(|category| unescape_js_unicode(category))
            .collect::<Vec<_>>();
        let values = split_js_array(values)
            .iter()
            .map(|value| decimal_number(value).and_then(|value| value.parse::<f64>().ok()))
            .collect::<Vec<_>>();
        if categories.is_empty() || values.is_empty() {
            continue;
        }
        for subject in subjects.iter_mut() {
            let matching = categories
                .iter()
                .enumerate()
                .filter(|(_, category)| {
                    !category.is_empty()
                        && subject
                            .name
                            .to_lowercase()
                            .contains(&category.to_lowercase())
                })
                .max_by_key(|(_, category)| category.len());
            let Some((index, _)) = matching else {
                continue;
            };
            let Some(average) = values
                .get(index)
                .copied()
                .flatten()
                .filter(|value| *value > 0.0)
            else {
                continue;
            };
            subject.class_grades[stage] = Some(average.to_string());
        }
        return;
    }
}

fn extract_js_array<'a>(source: &'a str, marker: &str) -> Option<&'a str> {
    let lowered = source.to_lowercase();
    let marker_position = lowered.find(&marker.to_lowercase())?;
    let tail = source.get(marker_position..)?;
    let start = marker_position + tail.find('[')? + 1;
    let bytes = source.as_bytes();
    let mut depth = 1usize;
    let mut quote = None;
    let mut escaped = false;
    for (index, byte) in bytes.iter().enumerate().skip(start) {
        if escaped {
            escaped = false;
            continue;
        }
        if *byte == b'\\' && quote.is_some() {
            escaped = true;
            continue;
        }
        if let Some(active_quote) = quote {
            if *byte == active_quote {
                quote = None;
            }
        } else if matches!(*byte, b'\'' | b'"') {
            quote = Some(*byte);
        } else if *byte == b'[' {
            depth += 1;
        } else if *byte == b']' {
            depth -= 1;
            if depth == 0 {
                return source.get(start..index);
            }
        }
    }
    None
}

fn extract_named_series_data<'a>(source: &'a str, series_name: &str) -> Option<&'a str> {
    let lowered = source.to_lowercase();
    let normalized_name = normalize_label(series_name);
    let (name_position, name_length) = lowered
        .find(&series_name.to_lowercase())
        .map(|position| (position, series_name.len()))
        .or_else(|| {
            lowered
                .find(&normalized_name)
                .map(|position| (position, normalized_name.len()))
        })?;
    let after_name = source.get(name_position + name_length..)?;
    let data_position = after_name.to_lowercase().find("data")?;
    extract_js_array(after_name.get(data_position..)?, "data")
}

fn split_js_array(value: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    let mut escaped = false;
    for character in value.chars() {
        if escaped {
            current.push(character);
            escaped = false;
            continue;
        }
        if character == '\\' && quote.is_some() {
            escaped = true;
            current.push(character);
            continue;
        }
        if let Some(active_quote) = quote {
            if character == active_quote {
                quote = None;
            } else {
                current.push(character);
            }
        } else if matches!(character, '\'' | '"') {
            quote = Some(character);
        } else if character == ',' {
            values.push(current.trim().to_owned());
            current.clear();
        } else {
            current.push(character);
        }
    }
    if !current.trim().is_empty() {
        values.push(current.trim().to_owned());
    }
    values
}

fn unescape_js_unicode(value: &str) -> String {
    let characters = value.chars().collect::<Vec<_>>();
    let mut output = String::new();
    let mut index = 0;
    while index < characters.len() {
        if characters.get(index) == Some(&'\\')
            && characters.get(index + 1) == Some(&'u')
            && index + 6 <= characters.len()
        {
            let hex = characters[index + 2..index + 6].iter().collect::<String>();
            if let Ok(code_point) = u32::from_str_radix(&hex, 16) {
                if let Some(character) = char::from_u32(code_point) {
                    output.push(character);
                    index += 6;
                    continue;
                }
            }
        }
        output.push(characters[index]);
        index += 1;
    }
    output
}

/// Extracts the global totals shown in the bulletin footer and average labels.
/// Missing values remain absent so callers can calculate only supported metrics.
pub fn parse_bulletin_metrics(html: &str) -> BulletinMetrics {
    let document = Html::parse_document(html);
    let footer_cell = |query: &str| {
        document
            .select(&selector(query))
            .next()
            .map(|cell| text_content(cell))
    };
    let footer_cells = document
        .select(&selector("tfoot tr td"))
        .map(text_content)
        .collect::<Vec<_>>();

    let total_classes = footer_cell("tfoot td[headers='th_ch']")
        .or_else(|| {
            footer_cells
                .get(1)
                .cloned()
                .filter(|_| footer_cells.len() >= 5)
        })
        .or_else(|| {
            footer_cells
                .first()
                .cloned()
                .filter(|_| footer_cells.len() >= 4)
        })
        .and_then(|value| digits_only(&value));
    let passed_classes =
        footer_cell("tfoot td[headers='th_total_aulas'], tfoot td[headers='th_ch_cumprida']")
            .or_else(|| {
                footer_cells
                    .get(2)
                    .cloned()
                    .filter(|_| footer_cells.len() >= 5)
            })
            .or_else(|| {
                footer_cells
                    .get(1)
                    .cloned()
                    .filter(|_| footer_cells.len() >= 4)
            })
            .and_then(|value| digits_only(&value));
    let global_absences =
        footer_cell("tfoot td[headers='th_total_faltas']").and_then(|value| digits_only(&value));
    let global_frequency = footer_cell("tfoot td[headers='th_frequencia']")
        .or_else(|| footer_cells.iter().find(|cell| cell.contains('%')).cloned())
        .and_then(|value| decimal_number(&value));

    let body_text = document
        .root_element()
        .text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let normalized = normalize_label(&body_text);
    let student_average = extract_labeled_number(&body_text, &normalized, "media do aluno")
        .or_else(|| extract_labeled_number(&body_text, &normalized, "indice de rendimento"));
    let class_average = extract_labeled_number(&body_text, &normalized, "media da turma");

    BulletinMetrics {
        global_frequency,
        global_absences,
        total_classes,
        passed_classes,
        student_average,
        class_average,
    }
}

fn digits_only(value: &str) -> Option<String> {
    let digits = value
        .chars()
        .filter(char::is_ascii_digit)
        .collect::<String>();
    (!digits.is_empty()).then_some(digits)
}

fn decimal_number(value: &str) -> Option<String> {
    let mut number = String::new();
    let mut started = false;
    let mut decimal_seen = false;
    for character in value.chars() {
        if character.is_ascii_digit() {
            number.push(character);
            started = true;
        } else if started && matches!(character, '.' | ',') && !decimal_seen {
            number.push(character);
            decimal_seen = true;
        } else if started {
            break;
        }
    }
    (!number.is_empty()).then_some(number.replace(',', "."))
}

fn normalize_label(value: &str) -> String {
    value
        .to_lowercase()
        .replace(['é', 'ê'], "e")
        .replace('í', "i")
        .replace(['á', 'à', 'ã', 'â'], "a")
        .replace(['ó', 'ô', 'õ'], "o")
        .replace('ú', "u")
}

fn extract_labeled_number(body: &str, normalized: &str, label: &str) -> Option<String> {
    let start = normalized.find(label)?.saturating_add(label.len());
    let character_index = normalized[..start].chars().count();
    let tail = body.chars().skip(character_index).collect::<String>();
    decimal_number(&tail)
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
