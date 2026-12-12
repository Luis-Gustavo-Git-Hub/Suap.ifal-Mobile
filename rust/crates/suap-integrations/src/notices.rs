//! Parser for SUAP's incoming messages table.

use scraper::{Element, Html, Selector};
use std::{error::Error, fmt};
use suap_domain::{Notice, NoticeAttachment, NoticeDetail};

const SUAP_ORIGIN: &str = "https://suap.ifal.edu.br";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NoticeParseError {
    MessageTableNotFound,
    MessageDetailNotFound,
}

impl fmt::Display for NoticeParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::MessageTableNotFound => "SUAP message table was not found",
            Self::MessageDetailNotFound => "SUAP message detail was not found",
        })
    }
}

impl Error for NoticeParseError {}

/// Parses the message body and attachments from an official SUAP detail page.
/// Login and unrelated pages are rejected so they cannot replace cached data.
pub fn parse_notice_detail(html: &str) -> Result<NoticeDetail, NoticeParseError> {
    let document = Html::parse_document(html);
    let body_selector = selector(".richtext");
    let Some(body) = document.select(&body_selector).next() else {
        return Err(NoticeParseError::MessageDetailNotFound);
    };

    let content = body
        .text()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if content.is_empty() {
        return Err(NoticeParseError::MessageDetailNotFound);
    }

    let detail_selector = selector("aside.right dl.details-container");
    let term_selector = selector("dt");
    let link_selector = selector("a[href]");
    let mut attachments = Vec::new();
    for details in document.select(&detail_selector) {
        for term in details.select(&term_selector) {
            if !normalize(&term.text().collect::<String>()).contains("anexo") {
                continue;
            }
            let Some(definition) = term.next_sibling_element() else {
                continue;
            };
            let Some(link) = definition.select(&link_selector).next() else {
                continue;
            };
            let Some(url) = link.value().attr("href").and_then(normalize_official_url) else {
                continue;
            };
            let name = link.text().collect::<String>().trim().to_owned();
            if !name.is_empty() {
                attachments.push(NoticeAttachment { name, url });
            }
        }
    }

    Ok(NoticeDetail {
        content,
        attachments,
    })
}

/// Parses the same sender, subject, date and read-state columns used by the
/// legacy `SuapParser.parseAvisos`. A structurally valid empty table is valid.
pub fn parse_notices(html: &str) -> Result<Vec<Notice>, NoticeParseError> {
    let document = Html::parse_document(html);
    let table_selector = selector("table");
    let header_selector = selector("thead th, tr:first-child th");
    let row_selector = selector("tbody tr");
    let cell_selector = selector("td, th");
    let link_selector = selector("a[href*='/admin/edu/mensagem/']");

    let table = document
        .select(&table_selector)
        .find_map(|table| {
            let headers = table
                .select(&header_selector)
                .map(|header| normalize(&header.text().collect::<String>()))
                .collect::<Vec<_>>();
            let sender = headers
                .iter()
                .position(|header| header.contains("remetente"));
            let subject = headers.iter().position(|header| header.contains("assunto"));
            (sender.is_some() && subject.is_some()).then_some((table, headers, sender, subject))
        })
        .ok_or(NoticeParseError::MessageTableNotFound)?;

    let (table, headers, sender_index, subject_index) = table;
    let sender_index = sender_index.expect("selected table has sender header");
    let subject_index = subject_index.expect("selected table has subject header");
    let date_index = headers.iter().position(|header| header.contains("data"));
    let read_index = headers.iter().position(|header| {
        header.contains("lida") || header.contains("situação") || header.contains("situacao")
    });

    let mut notices = Vec::new();
    for (index, row) in table.select(&row_selector).enumerate() {
        let cells = row.select(&cell_selector).collect::<Vec<_>>();
        let sender = cell_text(&cells, sender_index);
        let subject = cell_text(&cells, subject_index);
        if sender.is_empty() || subject.is_empty() {
            continue;
        }

        let date = date_index.map_or_else(String::new, |column| cell_text(&cells, column));
        let read_text =
            read_index.map_or_else(String::new, |column| normalize(&cell_text(&cells, column)));
        let is_read = if read_text.contains("não") || read_text.contains("nao") {
            false
        } else {
            read_text == "sim" || read_text.contains("lida") || read_text == "read"
        };
        let detail_url = row
            .select(&link_selector)
            .find_map(|link| link.value().attr("href"))
            .and_then(normalize_message_url)
            .unwrap_or_default();
        let id = if detail_url.is_empty() {
            format!("{sender}|{subject}|{date}|{index}")
        } else {
            detail_url.clone()
        };

        notices.push(Notice {
            id,
            sender,
            subject,
            date,
            is_read,
            detail_url,
        });
    }

    Ok(notices)
}

fn normalize_message_url(href: &str) -> Option<String> {
    let value = href.trim();
    let path = if value.starts_with("/") && !value.starts_with("//") {
        value
    } else if value.starts_with(SUAP_ORIGIN) {
        value.strip_prefix(SUAP_ORIGIN)?
    } else {
        return None;
    };
    let path = path.split(['?', '#']).next().unwrap_or_default();
    if path.starts_with("/admin/edu/mensagem/") && path.len() > "/admin/edu/mensagem/".len() {
        Some(path.to_owned())
    } else {
        None
    }
}

fn normalize_official_url(href: &str) -> Option<String> {
    let value = href.trim();
    let path = if value.starts_with('/') && !value.starts_with("//") {
        value
    } else if value.starts_with(&format!("{SUAP_ORIGIN}/")) {
        value.strip_prefix(SUAP_ORIGIN)?
    } else {
        return None;
    };
    if path.contains(['\r', '\n']) {
        None
    } else {
        Some(format!("{SUAP_ORIGIN}{path}"))
    }
}

fn cell_text(cells: &[scraper::ElementRef<'_>], index: usize) -> String {
    cells
        .get(index)
        .map(|cell| cell.text().collect::<String>().trim().to_owned())
        .unwrap_or_default()
}

fn normalize(value: &str) -> String {
    value.trim().to_lowercase()
}

fn selector(query: &str) -> Selector {
    Selector::parse(query).expect("static notice selector is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/avisos.html");

    #[test]
    fn parses_notice_rows_and_safe_detail_paths() {
        let notices = parse_notices(FIXTURE).expect("fixture contains a message table");
        assert_eq!(notices.len(), 3);
        assert_eq!(notices[0].sender, "Coordenação Acadêmica");
        assert!(notices[0].is_read);
        assert!(!notices[1].is_read);
        assert_eq!(notices[0].detail_url, "/admin/edu/mensagem/5001/");
    }

    #[test]
    fn does_not_mark_a_negative_read_label_as_read() {
        let html = "<table><thead><tr><th>Remetente</th><th>Assunto</th><th>Lida?</th></tr></thead><tbody><tr><td>Coordenação</td><td>Teste</td><td>Não lida</td></tr></tbody></table>";
        let notices = parse_notices(html).expect("valid table");
        assert!(!notices[0].is_read);
    }

    #[test]
    fn ignores_external_and_lookalike_detail_links() {
        for href in [
            "https://evil.example/admin/edu/mensagem/5001/",
            "https://suap.ifal.edu.br.evil.example/admin/edu/mensagem/5001/",
            "//evil.example/admin/edu/mensagem/5001/",
        ] {
            let html = format!("<table><tr><th>Remetente</th><th>Assunto</th></tr><tbody><tr><td>Coordenação</td><td>Teste</td><td><a href='{href}'>Ler</a></td></tr></tbody></table>");
            let notices = parse_notices(&html).expect("valid table");
            assert!(notices[0].detail_url.is_empty());
            assert!(!notices[0].id.contains("https://"));
        }
    }

    #[test]
    fn recognizes_a_valid_empty_table() {
        let html = "<table><thead><tr><th>Remetente</th><th>Assunto</th></tr></thead><tbody></tbody></table>";
        assert!(parse_notices(html).expect("valid empty table").is_empty());
    }

    #[test]
    fn rejects_unrelated_pages() {
        assert_eq!(
            parse_notices("<html><body>login</body></html>"),
            Err(NoticeParseError::MessageTableNotFound)
        );
    }

    #[test]
    fn parses_notice_body_and_only_official_attachment_links() {
        let html = r#"
            <div class="richtext"><p>Informação importante.</p><p>Compareça amanhã.</p></div>
            <aside class="right"><dl class="details-container">
                <dt>Anexo:</dt><dd><a href="/media/aviso.pdf">Comunicado.pdf</a></dd>
                <dt>Link externo:</dt><dd><a href="https://evil.example/file">Site externo</a></dd>
                <dt>Anexo:</dt><dd><a href="https://suap.ifal.edu.br.evil.example/file">Falso</a></dd>
            </dl></aside>
        "#;

        let detail = parse_notice_detail(html).expect("official message detail");
        assert_eq!(detail.content, "Informação importante. Compareça amanhã.");
        assert_eq!(detail.attachments.len(), 1);
        assert_eq!(detail.attachments[0].name, "Comunicado.pdf");
        assert_eq!(
            detail.attachments[0].url,
            "https://suap.ifal.edu.br/media/aviso.pdf"
        );
    }

    #[test]
    fn rejects_login_and_empty_message_pages_as_details() {
        assert_eq!(
            parse_notice_detail("<form action='/accounts/login'>login</form>"),
            Err(NoticeParseError::MessageDetailNotFound)
        );
        assert_eq!(
            parse_notice_detail("<div class='richtext'><p> </p></div>"),
            Err(NoticeParseError::MessageDetailNotFound)
        );
    }
}
