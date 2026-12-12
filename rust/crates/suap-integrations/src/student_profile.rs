//! Parser for the authenticated student profile page on the official SUAP.

use scraper::{Html, Selector};
use std::{error::Error, fmt};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StudentProfile {
    pub full_name: String,
    pub registration: String,
    pub email: String,
    pub ingress: String,
    pub course: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StudentProfileParseError {
    ProfileFieldsNotFound,
}

impl fmt::Display for StudentProfileParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProfileFieldsNotFound => {
                formatter.write_str("student profile fields were not found")
            }
        }
    }
}

impl Error for StudentProfileParseError {}

/// Extracts identity fields from the `dl.definition-list` used by SUAP.
/// A page without a name and registration is rejected so login pages or a
/// changed portal layout cannot replace previously displayed student data.
pub fn parse_student_profile(html: &str) -> Result<StudentProfile, StudentProfileParseError> {
    let document = Html::parse_document(html);
    let item_selector = Selector::parse("dl.definition-list div.list-item")
        .expect("static SUAP profile selector is valid");
    let term_selector = Selector::parse("dt").expect("static dt selector is valid");
    let value_selector = Selector::parse("dd").expect("static dd selector is valid");
    let title_selector =
        Selector::parse("div.title-container h2").expect("static SUAP title selector is valid");

    let mut profile = StudentProfile::default();
    for item in document.select(&item_selector) {
        let Some(term) = item.select(&term_selector).next() else {
            continue;
        };
        let Some(value) = item.select(&value_selector).next() else {
            continue;
        };
        let term = text(term.text());
        let value = text(value.text());
        match term.to_lowercase().as_str() {
            "nome" => profile.full_name = value,
            "matrícula" | "matricula" => profile.registration = value,
            "ingresso" => profile.ingress = value,
            "curso" => profile.course = strip_course_code(&value),
            "e-mail acadêmico" | "e-mail pessoal" | "e-mail" => profile.email = value,
            _ => {}
        }
    }

    if profile.full_name.is_empty() {
        if let Some(title) = document.select(&title_selector).next() {
            profile.full_name = text(title.text())
                .split(" (")
                .next()
                .unwrap_or_default()
                .trim()
                .to_owned();
        }
    }

    if profile.full_name.is_empty() || profile.registration.is_empty() {
        return Err(StudentProfileParseError::ProfileFieldsNotFound);
    }

    Ok(profile)
}

fn text<'a>(pieces: impl Iterator<Item = &'a str>) -> String {
    pieces
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn strip_course_code(value: &str) -> String {
    value
        .split_once(" - ")
        .map(|(_, name)| name.trim())
        .filter(|name| !name.is_empty())
        .unwrap_or(value)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROFILE: &str = r#"
        <main>
          <div class="title-container"><h2>Estudante de Exemplo (2024)</h2></div>
          <dl class="definition-list">
            <div class="list-item"><dt>Nome</dt><dd>Estudante de Exemplo</dd></div>
            <div class="list-item"><dt>Matrícula</dt><dd>123456</dd></div>
            <div class="list-item"><dt>Ingresso</dt><dd>2024.1</dd></div>
            <div class="list-item"><dt>Curso</dt><dd>1234 - Curso de Exemplo</dd></div>
            <div class="list-item"><dt>E-mail Acadêmico</dt><dd>aluno@example.invalid</dd></div>
          </dl>
        </main>
    "#;

    #[test]
    fn parses_profile_fields_and_removes_course_code() {
        let profile = parse_student_profile(PROFILE).unwrap();
        assert_eq!(profile.full_name, "Estudante de Exemplo");
        assert_eq!(profile.registration, "123456");
        assert_eq!(profile.ingress, "2024.1");
        assert_eq!(profile.course, "Curso de Exemplo");
        assert_eq!(profile.email, "aluno@example.invalid");
    }

    #[test]
    fn uses_official_page_title_when_name_field_is_missing() {
        let html = PROFILE.replace(
            "<div class=\"list-item\"><dt>Nome</dt><dd>Estudante de Exemplo</dd></div>",
            "",
        );
        assert_eq!(
            parse_student_profile(&html).unwrap().full_name,
            "Estudante de Exemplo"
        );
    }

    #[test]
    fn rejects_login_pages_and_incomplete_profiles() {
        assert_eq!(
            parse_student_profile("<form><input type='password'></form>"),
            Err(StudentProfileParseError::ProfileFieldsNotFound)
        );
    }

    #[test]
    fn accepts_accentless_registration_label_and_other_email_labels() {
        let html = PROFILE
            .replace("Matrícula", "Matricula")
            .replace("E-mail Acadêmico", "E-mail Pessoal");
        let profile = parse_student_profile(&html).unwrap();
        assert_eq!(profile.registration, "123456");
        assert_eq!(profile.email, "aluno@example.invalid");
    }
}
