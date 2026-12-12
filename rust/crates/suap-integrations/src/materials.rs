//! Parser for official downloadable materials linked from SUAP disciplines.

use scraper::{ElementRef, Html, Selector};
use std::{error::Error, fmt};
use suap_domain::SubjectMaterial;

const SUAP_ORIGIN: &str = "https://suap.ifal.edu.br";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaterialsParseError;

impl fmt::Display for MaterialsParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SUAP discipline materials page was not recognized")
    }
}

impl Error for MaterialsParseError {}

/// Parses one discipline's material page. Only HTTPS links on the official
/// SUAP origin and recognized file/material routes are returned.
pub fn parse_subject_materials(html: &str) -> Result<Vec<SubjectMaterial>, MaterialsParseError> {
    let document = Html::parse_document(html);
    let table_selector = selector("table");
    let row_selector = selector("tr");
    let cell_selector = selector("td");
    let link_selector = selector("a[href]");
    let title_selector = selector("h1, h2, h3, [id*=materiais], [class*=materiais]");
    let mut materials = Vec::new();
    let mut recognized = false;

    for table in document.select(&table_selector) {
        let headers = table
            .select(&selector("thead th, tr:first-child th"))
            .map(|header| normalize(&header.text().collect::<String>()))
            .collect::<Vec<_>>();
        recognized |= headers
            .iter()
            .any(|header| header.contains("material") || header.contains("arquivo"));

        for row in table.select(&row_selector) {
            let cells = row.select(&cell_selector).collect::<Vec<_>>();
            if cells.is_empty() {
                continue;
            }
            let row_text = row.text().collect::<String>();
            let date = find_date(&row_text).unwrap_or_default();
            let description = cells
                .iter()
                .map(|cell| cell.text().collect::<String>().trim().to_owned())
                .filter(|text| !is_action(text) && !text.is_empty() && !is_date(text))
                .max_by_key(String::len)
                .unwrap_or_default();

            for link in row.select(&link_selector) {
                if let Some(url) = normalize_material_url(link.value().attr("href").unwrap_or("")) {
                    recognized = true;
                    materials.push(SubjectMaterial {
                        title: link_title(&link, &description),
                        url,
                        date: date.clone(),
                    });
                }
            }
        }
    }

    for link in document.select(&link_selector) {
        if let Some(url) = normalize_material_url(link.value().attr("href").unwrap_or("")) {
            recognized = true;
            let parent_text = link
                .parent()
                .and_then(ElementRef::wrap)
                .map(|parent| parent.text().collect::<String>())
                .unwrap_or_default();
            materials.push(SubjectMaterial {
                title: link_title(&link, "Material da disciplina"),
                url,
                date: find_date(&parent_text).unwrap_or_default(),
            });
        }
    }

    recognized |= document
        .select(&title_selector)
        .any(|element| normalize(&element.text().collect::<String>()).contains("mater"));
    if !recognized {
        return Err(MaterialsParseError);
    }

    materials.sort_by(|left, right| left.url.cmp(&right.url).then(left.title.cmp(&right.title)));
    materials.dedup_by(|left, right| left.url == right.url);
    materials.sort_by(|left, right| left.title.cmp(&right.title));
    Ok(materials)
}

fn link_title(link: &ElementRef<'_>, fallback: &str) -> String {
    let text = link.text().collect::<String>().trim().to_owned();
    let title = link.value().attr("title").unwrap_or("").trim();
    if !text.is_empty() && !is_action(&text) {
        text
    } else if !title.is_empty() && !is_action(title) {
        title.to_owned()
    } else {
        fallback.to_owned()
    }
}

fn normalize_material_url(href: &str) -> Option<String> {
    let value = href.trim();
    if value.is_empty() || value.starts_with(['#', '?']) || value.contains(['\r', '\n']) {
        return None;
    }
    let path = if value.starts_with('/') && !value.starts_with("//") {
        value
    } else if value.starts_with(&format!("{SUAP_ORIGIN}/")) {
        value.strip_prefix(SUAP_ORIGIN)?
    } else {
        return None;
    };
    let path_without_query = path.split(['?', '#']).next().unwrap_or_default();
    let lower = path_without_query.to_ascii_lowercase();
    let known_route = [
        "/material",
        "/media/",
        "/download",
        "/arquivo",
        "/documento",
        "/registrar_acesso",
    ]
    .iter()
    .any(|marker| lower.contains(marker));
    let known_extension = [".pdf", ".docx", ".pptx", ".zip", ".rar", ".odt", ".xlsx"]
        .iter()
        .any(|extension| lower.ends_with(extension));
    (known_route || known_extension).then(|| format!("{SUAP_ORIGIN}{path}"))
}

fn is_action(value: &str) -> bool {
    ["visualizar", "download", "baixar", "arquivo", "abrir"]
        .iter()
        .any(|action| normalize(value) == *action)
}

fn is_date(value: &str) -> bool {
    find_date(value).as_deref() == Some(value.trim())
}

fn find_date(value: &str) -> Option<String> {
    for token in value.split_whitespace() {
        let token = token.trim_matches(|character: char| {
            !character.is_ascii_digit() && character != '/' && character != '-'
        });
        let parts = token.split(['/', '-']).collect::<Vec<_>>();
        let valid = (parts.len() == 2 || parts.len() == 3)
            && parts.iter().all(|part| {
                !part.is_empty() && part.chars().all(|character| character.is_ascii_digit())
            })
            && parts[0].len() <= 2
            && parts[1].len() <= 2
            && (parts.len() == 2 || parts[2].len() == 2 || parts[2].len() == 4);
        if valid {
            return Some(token.to_owned());
        }
    }
    None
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
    Selector::parse(query).expect("static materials selector is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/materiais.html");

    #[test]
    fn parses_and_deduplicates_official_material_links() {
        let materials = parse_subject_materials(FIXTURE).unwrap();
        assert_eq!(materials.len(), 2);
        assert_eq!(materials[0].title, "Apostila de cálculo");
        assert_eq!(materials[0].date, "10/12/2026");
        assert!(materials[0].url.starts_with(SUAP_ORIGIN));
    }

    #[test]
    fn accepts_recognized_empty_materials_page() {
        let html = "<h2>Materiais da disciplina</h2><p>Nenhum material.</p>";
        assert!(parse_subject_materials(html).unwrap().is_empty());
    }

    #[test]
    fn rejects_login_pages_and_external_download_urls() {
        assert!(parse_subject_materials("<h1>Login SUAP</h1>").is_err());
        let html = "<h2>Materiais</h2><a href='https://evil.example/arquivo.pdf'>baixar</a>";
        assert!(parse_subject_materials(html).unwrap().is_empty());
    }
}
