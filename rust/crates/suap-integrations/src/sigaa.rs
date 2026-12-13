//! URL and service boundaries for the official IFAL SIGAA portal.
//!
//! SIGAA has an independent login and cookie session from SUAP. Platform
//! transports must apply this origin check to the initial request and every
//! redirect, and must never forward cookies from another service.

use scraper::{ElementRef, Html, Selector};
use std::{collections::HashSet, error::Error, fmt};
use suap_domain::MealOption;

pub const SIGAA_ORIGIN: &str = "https://sigaa.ifal.edu.br";
pub const SIGAA_LOGIN_URL: &str = "https://sigaa.ifal.edu.br/sigaa/verTelaLogin.do";
pub const SIGAA_CERTIFICATE_PATH: &str = "/sigaa/tecnico/registro_atividade_pratica_profissional";

#[derive(Clone, Eq, PartialEq)]
pub struct CertificateActivityOption {
    pub id: String,
    pub label: String,
}

/// Sanitized certificate form data needed by the native SIGAA submission flow.
/// Deliberately does not implement `Debug`: the JSF view state is session-bound
/// and should not accidentally appear in diagnostic logs.
#[derive(Clone, Eq, PartialEq)]
pub struct SigaaCertificateForm {
    pub action_url: String,
    pub view_state: String,
    pub activity_options: Vec<CertificateActivityOption>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SigaaCertificateParseError {
    LoginRequired,
    FormNotFound,
    InvalidAction,
    InvalidViewState,
    InvalidActivityOption,
}

impl fmt::Display for SigaaCertificateParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::LoginRequired => "SIGAA login is required before reading the certificate form",
            Self::FormNotFound => "SIGAA certificate form was not recognized",
            Self::InvalidAction => "SIGAA certificate form action is invalid",
            Self::InvalidViewState => "SIGAA certificate form state is missing or invalid",
            Self::InvalidActivityOption => {
                "SIGAA certificate form contains an invalid activity option"
            }
        })
    }
}

impl Error for SigaaCertificateParseError {}

/// Parses the official JSF certificate form without exposing the session-bound
/// ViewState through logging. This only reads and validates form metadata; the
/// platform submit flow remains gated on a separate confirmation step.
pub fn parse_certificate_form(
    html: &str,
) -> Result<SigaaCertificateForm, SigaaCertificateParseError> {
    let document = Html::parse_document(html);
    let login_selector =
        selector("input[name='user.login'], input[name='user.senha'], input[type='password']");
    if document.select(&login_selector).next().is_some() {
        return Err(SigaaCertificateParseError::LoginRequired);
    }

    let form = document
        .select(&selector("form#form"))
        .next()
        .ok_or(SigaaCertificateParseError::FormNotFound)?;
    let action_url = certificate_action_url(form)?;
    let view_state = form
        .select(&selector("input[name='javax.faces.ViewState']"))
        .next()
        .and_then(|input| input.value().attr("value"))
        .map(str::trim)
        .filter(|value| {
            !value.is_empty() && value.len() <= 8192 && !value.chars().any(char::is_control)
        })
        .ok_or(SigaaCertificateParseError::InvalidViewState)?
        .to_owned();

    let select = form
        .select(&selector("select[name='form:tipoAtividadeAutonoma']"))
        .next()
        .ok_or(SigaaCertificateParseError::FormNotFound)?;
    if form
        .select(&selector("textarea[name='form:observacoes']"))
        .next()
        .is_none()
        || form
            .select(&selector("input[type='file'][name='form:arquivo']"))
            .next()
            .is_none()
    {
        return Err(SigaaCertificateParseError::FormNotFound);
    }

    let mut seen_ids = HashSet::new();
    let mut activity_options = Vec::new();
    for option in select.select(&selector("option")) {
        let id = option.value().attr("value").unwrap_or_default().trim();
        if id.is_empty() {
            continue;
        }
        let label = normalize_text(&option.text().collect::<String>());
        if label.is_empty()
            || !id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_:-.".contains(&byte))
            || !seen_ids.insert(id.to_owned())
        {
            return Err(SigaaCertificateParseError::InvalidActivityOption);
        }
        activity_options.push(CertificateActivityOption {
            id: id.to_owned(),
            label,
        });
    }
    if activity_options.is_empty() || activity_options.len() > 100 {
        return Err(SigaaCertificateParseError::FormNotFound);
    }

    Ok(SigaaCertificateForm {
        action_url,
        view_state,
        activity_options,
    })
}

fn certificate_action_url(form: ElementRef<'_>) -> Result<String, SigaaCertificateParseError> {
    let action = form.value().attr("action").unwrap_or_default().trim();
    if action.is_empty() {
        return Ok(format!("{SIGAA_ORIGIN}{SIGAA_CERTIFICATE_PATH}/form.jsf"));
    }
    if action.starts_with("https://") {
        let path = action
            .strip_prefix(SIGAA_ORIGIN)
            .filter(|_| is_official_sigaa_url(action))
            .map(|value| value.split(['?', '#']).next().unwrap_or_default())
            .ok_or(SigaaCertificateParseError::InvalidAction)?;
        if !is_certificate_path(path) || action.contains('#') {
            return Err(SigaaCertificateParseError::InvalidAction);
        }
        return Ok(action.to_owned());
    }

    let path = if action.starts_with('/') {
        action.to_owned()
    } else if matches!(action, "form.jsf" | "lista.jsf") {
        format!("{SIGAA_CERTIFICATE_PATH}/{action}")
    } else {
        return Err(SigaaCertificateParseError::InvalidAction);
    };
    if !is_certificate_path(&path) || path.contains(['?', '#']) {
        return Err(SigaaCertificateParseError::InvalidAction);
    }
    official_sigaa_url(&path).ok_or(SigaaCertificateParseError::InvalidAction)
}

fn is_certificate_path(path: &str) -> bool {
    path == SIGAA_CERTIFICATE_PATH
        || path
            .strip_prefix(SIGAA_CERTIFICATE_PATH)
            .is_some_and(|suffix| suffix.starts_with('/'))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SigaaMealParseError {
    LoginRequired,
    MealOptionsPageNotFound,
    InvalidMealOption,
}

impl fmt::Display for SigaaMealParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::LoginRequired => "SIGAA login is required before reading meal options",
            Self::MealOptionsPageNotFound => "SIGAA cafeteria options page was not recognized",
            Self::InvalidMealOption => "SIGAA cafeteria page contained an invalid option",
        })
    }
}

impl Error for SigaaMealParseError {}

/// Parses the official cafeteria attendance form into the dates shown by the
/// legacy app. Login pages and unrelated portal responses are never treated as
/// valid empty results, so they cannot erase a previously loaded list.
pub fn parse_meal_options(html: &str) -> Result<Vec<MealOption>, SigaaMealParseError> {
    let document = Html::parse_document(html);
    let login_selector =
        selector("input[name='user.login'], input[name='user.senha'], input[type='password']");
    if document.select(&login_selector).next().is_some() {
        return Err(SigaaMealParseError::LoginRequired);
    }

    let table_selector = selector("table.formulario");
    if let Some(table) = document.select(&table_selector).next() {
        let submit_selector = selector("input[type='submit'], button[type='submit']");
        let has_confirm = document.select(&submit_selector).any(|button| {
            button
                .value()
                .attr("value")
                .map(str::trim)
                .is_some_and(|value| value.eq_ignore_ascii_case("confirmar"))
                || normalize_text(&button.text().collect::<String>()) == "confirmar"
        });
        if !has_confirm {
            return Err(SigaaMealParseError::MealOptionsPageNotFound);
        }

        let row_selector = selector("tbody tr");
        let cell_selector = selector("td");
        let checkbox_selector = selector("input[type='checkbox']");
        let mut options = Vec::new();
        let mut seen_ids = HashSet::new();
        for row in table.select(&row_selector) {
            let cells = row.select(&cell_selector).collect::<Vec<_>>();
            if cells.len() < 2 {
                continue;
            }
            let Some(checkbox) = cells[1].select(&checkbox_selector).next() else {
                continue;
            };
            let value = checkbox.value();
            let id = value.attr("id").unwrap_or_default().trim();
            let name = value.attr("name").unwrap_or_default().trim();
            if id.is_empty()
                || name.is_empty()
                || !id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_:-.".contains(&byte))
                || !name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_:-.".contains(&byte))
                || !seen_ids.insert(id.to_owned())
            {
                return Err(SigaaMealParseError::InvalidMealOption);
            }
            options.push(MealOption {
                id: id.to_owned(),
                name: name.to_owned(),
                date: normalize_text(&cells[0].text().collect::<String>()),
                checked: value.attr("checked").is_some(),
                disabled: value.attr("disabled").is_some(),
            });
        }
        return Ok(options);
    }

    let body_text = document
        .select(&selector("body"))
        .next()
        .map(|body| normalize_text(&body.text().collect::<String>()))
        .unwrap_or_default()
        .to_lowercase();
    let submit_selector = selector("input[type='submit'], button[type='submit']");
    let has_confirm = document.select(&submit_selector).any(|button| {
        button
            .value()
            .attr("value")
            .map(str::trim)
            .is_some_and(|value| value.eq_ignore_ascii_case("confirmar"))
            || normalize_text(&button.text().collect::<String>()) == "confirmar"
    });
    if has_confirm
        && body_text.contains("informar dias de comparecimento")
        && (body_text.contains("nenhum") || body_text.contains("nenhuma"))
    {
        return Ok(Vec::new());
    }

    Err(SigaaMealParseError::MealOptionsPageNotFound)
}

/// Recognizes only an explicit SIGAA success message after the meal form was
/// submitted. A missing/changed response is not treated as success.
pub fn meal_confirmation_succeeded(html: &str) -> bool {
    let document = Html::parse_document(html);
    if document
        .select(&selector(
            "input[name='user.login'], input[name='user.senha'], input[type='password']",
        ))
        .next()
        .is_some()
    {
        return false;
    }
    let body_text = document
        .select(&selector("body"))
        .next()
        .map(|body| normalize_text(&body.text().collect::<String>()))
        .unwrap_or_default();
    let text = body_text.to_lowercase();
    text.contains("comparecimento")
        && ["sucesso", "confirmad", "registrad", "salv"]
            .iter()
            .any(|marker| text.contains(marker))
}

fn normalize_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn selector(query: &str) -> Selector {
    Selector::parse(query).expect("static SIGAA selector is valid")
}

/// Returns true only for HTTPS URLs on the official SIGAA host.
///
/// This parser intentionally accepts only the canonical hostname and its
/// default TLS port. User info, escaped authorities, control characters and
/// backslashes are rejected before the URL reaches a platform transport.
pub fn is_official_sigaa_url(url: &str) -> bool {
    if url
        .bytes()
        .any(|byte| byte.is_ascii_control() || byte == b'\\')
    {
        return false;
    }

    let Some(authority_and_path) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = authority_and_path
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    let path_and_query = &authority_and_path[authority.len()..];
    let path = path_and_query.split(['?', '#']).next().unwrap_or_default();

    (authority.eq_ignore_ascii_case("sigaa.ifal.edu.br")
        || authority.eq_ignore_ascii_case("sigaa.ifal.edu.br:443"))
        && (path.is_empty() || safe_absolute_path(path))
}

/// Builds a URL for an absolute path on the official SIGAA host.
///
/// Callers pass a portal path such as `/sigaa/portais/discente/discente.jsf`;
/// authority-relative paths, traversal segments and URL delimiters are not
/// accepted. Query parameters should be encoded by the request builder.
pub fn official_sigaa_url(path: &str) -> Option<String> {
    if !safe_absolute_path(path) || path.bytes().any(|byte| matches!(byte, b'?' | b'#')) {
        return None;
    }

    Some(format!("{SIGAA_ORIGIN}{path}"))
}

fn safe_absolute_path(path: &str) -> bool {
    if !path.starts_with('/')
        || path.starts_with("//")
        || path
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte == b'\\')
    {
        return false;
    }

    let Some(decoded) = percent_decode(path) else {
        return false;
    };
    let Ok(decoded) = std::str::from_utf8(&decoded) else {
        return false;
    };
    !decoded.starts_with("//")
        && !decoded
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte == b'\\')
        && !decoded
            .split('/')
            .any(|segment| segment == "." || segment == "..")
}

fn percent_decode(value: &str) -> Option<Vec<u8>> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'%' {
            decoded.push(bytes[index]);
            index += 1;
            continue;
        }

        let high = *bytes.get(index + 1)?;
        let low = *bytes.get(index + 2)?;
        decoded.push((hex_value(high)? << 4) | hex_value(low)?);
        index += 3;
    }
    Some(decoded)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEAL_FIXTURE: &str = include_str!("../tests/fixtures/sigaa_meals.html");
    const CERTIFICATE_FIXTURE: &str = include_str!("../tests/fixtures/sigaa_certificate_form.html");

    #[test]
    fn accepts_only_https_on_the_exact_sigaa_origin() {
        assert!(is_official_sigaa_url(SIGAA_LOGIN_URL));
        assert!(is_official_sigaa_url("https://SIGAA.IFAL.EDU.BR/sigaa/"));
        assert!(is_official_sigaa_url("https://sigaa.ifal.edu.br:443/"));

        for url in [
            "http://sigaa.ifal.edu.br/sigaa/",
            "https://sigaa.ifal.edu.br.evil.example/",
            "https://sigaa.ifal.edu.br@evil.example/",
            "https://evil.example/sigaa.ifal.edu.br/",
            "https://sigaa.ifal.edu.br:444/",
            "https://sigaa.ifal.edu.br\\@evil.example/",
            "https://sigaa.ifal.edu.br/%0d%0aHost:evil.example",
            "https://sigaa.ifal.edu.br\n.evil.example/",
        ] {
            assert!(!is_official_sigaa_url(url), "unexpectedly allowed {url:?}");
        }
    }

    #[test]
    fn builds_only_safe_absolute_paths_on_sigaa() {
        assert_eq!(
            official_sigaa_url("/sigaa/portais/discente/discente.jsf"),
            Some(format!(
                "{SIGAA_ORIGIN}/sigaa/portais/discente/discente.jsf"
            )),
        );

        for path in [
            "",
            "sigaa/",
            "//evil.example/path",
            "/sigaa/../accounts/login",
            "/sigaa/%2e%2e/accounts/login",
            "/sigaa/\r\nHost:evil.example",
            "/sigaa/path?next=https://evil.example/",
            "/sigaa/path#fragment",
            "/sigaa\\@evil.example/path",
        ] {
            assert_eq!(
                official_sigaa_url(path),
                None,
                "unexpectedly accepted {path:?}"
            );
        }
    }

    #[test]
    fn parses_cafeteria_options_and_checkbox_state() {
        let options = parse_meal_options(MEAL_FIXTURE).expect("fixture is a cafeteria form");
        assert_eq!(options.len(), 2);
        assert_eq!(options[0].id, "comparecimento:0:dia");
        assert_eq!(options[0].name, "comparecimento:datas");
        assert_eq!(options[0].date, "Segunda-feira · 14/12/2026");
        assert!(options[0].checked);
        assert!(!options[0].disabled);
        assert!(!options[1].checked);
        assert!(options[1].disabled);
    }

    #[test]
    fn accepts_a_confirmed_empty_cafeteria_page() {
        let html = "<html><body><h1>Informar Dias de Comparecimento</h1><p>Nenhum dia disponível</p><form><input type='submit' value='Confirmar'></form></body></html>";
        assert_eq!(parse_meal_options(html), Ok(Vec::new()));
        assert_eq!(
            parse_meal_options(
                "<html><body><h1>Informar Dias de Comparecimento</h1><p>Nenhum dia disponível</p></body></html>"
            ),
            Err(SigaaMealParseError::MealOptionsPageNotFound)
        );
    }

    #[test]
    fn rejects_login_and_unrelated_pages_instead_of_clearing_options() {
        assert_eq!(
            parse_meal_options(
                "<form><input name='user.login'><input type='password' name='user.senha'></form>"
            ),
            Err(SigaaMealParseError::LoginRequired)
        );
        assert_eq!(
            parse_meal_options("<table><tr><td>Not the cafeteria page</td></tr></table>"),
            Err(SigaaMealParseError::MealOptionsPageNotFound)
        );
    }

    #[test]
    fn rejects_missing_or_duplicate_option_identifiers() {
        let missing_id = "<table class='formulario'><tbody><tr><td>Segunda</td><td><input type='checkbox' name='day'></td></tr></tbody></table><input type='submit' value='Confirmar'>";
        assert_eq!(
            parse_meal_options(missing_id),
            Err(SigaaMealParseError::InvalidMealOption)
        );

        let duplicate_ids = "<table class='formulario'><tbody><tr><td>Segunda</td><td><input type='checkbox' id='day' name='dates'></td></tr><tr><td>Terça</td><td><input type='checkbox' id='day' name='dates'></td></tr></tbody></table><input type='submit' value='Confirmar'>";
        assert_eq!(
            parse_meal_options(duplicate_ids),
            Err(SigaaMealParseError::InvalidMealOption)
        );
    }

    #[test]
    fn only_treats_explicit_cafeteria_success_as_confirmed() {
        assert!(meal_confirmation_succeeded(
            "<html><body><div class='mensagens'>Dias de comparecimento registrados com sucesso.</div></body></html>"
        ));
        assert!(!meal_confirmation_succeeded(
            "<html><body>Atualização concluída com sucesso.</body></html>"
        ));
        assert!(!meal_confirmation_succeeded(
            "<form><input name='user.login'><input type='password' name='user.senha'></form>"
        ));
    }

    #[test]
    fn parses_only_the_required_certificate_form_fields() {
        let form = parse_certificate_form(CERTIFICATE_FIXTURE)
            .expect("sanitized fixture is a valid certificate form");
        assert_eq!(
            form.action_url,
            format!("{SIGAA_ORIGIN}{SIGAA_CERTIFICATE_PATH}/form.jsf")
        );
        assert_eq!(form.view_state, "sanitized-fixture-view-state");
        assert_eq!(form.activity_options.len(), 2);
        assert_eq!(form.activity_options[0].id, "431");
        assert_eq!(form.activity_options[0].label, "Projeto de extensão");
        assert_eq!(form.activity_options[1].id, "872");
    }

    #[test]
    fn rejects_login_pages_and_official_host_escape_for_certificate_forms() {
        let login =
            "<form><input name='user.login'><input type='password' name='user.senha'></form>";
        assert!(matches!(
            parse_certificate_form(login),
            Err(SigaaCertificateParseError::LoginRequired)
        ));

        let off_origin = CERTIFICATE_FIXTURE.replace(
            "action=\"form.jsf\"",
            "action=\"https://evil.example/steal\"",
        );
        assert!(matches!(
            parse_certificate_form(&off_origin),
            Err(SigaaCertificateParseError::InvalidAction)
        ));
    }

    #[test]
    fn rejects_certificate_action_path_prefix_lookalikes() {
        for action in [
            "/sigaa/tecnico/registro_atividade_pratica_profissional-evil/form.jsf",
            "https://sigaa.ifal.edu.br/sigaa/tecnico/registro_atividade_pratica_profissional-evil/form.jsf",
        ] {
            let html = CERTIFICATE_FIXTURE.replace(
                "action=\"form.jsf\"",
                &format!("action=\"{action}\""),
            );
            assert!(
                matches!(
                    parse_certificate_form(&html),
                    Err(SigaaCertificateParseError::InvalidAction)
                ),
                "accepted unexpected action {action:?}"
            );
        }
    }

    #[test]
    fn rejects_invalid_or_duplicate_certificate_options() {
        let duplicate = CERTIFICATE_FIXTURE.replace(
            "<option value=\"872\">Participação em evento acadêmico</option>",
            "<option value=\"431\">Participação em evento acadêmico</option>",
        );
        assert!(matches!(
            parse_certificate_form(&duplicate),
            Err(SigaaCertificateParseError::InvalidActivityOption)
        ));

        let unsafe_id = CERTIFICATE_FIXTURE.replace("value=\"431\"", "value=\"../other\"");
        assert!(matches!(
            parse_certificate_form(&unsafe_id),
            Err(SigaaCertificateParseError::InvalidActivityOption)
        ));
    }

    #[test]
    fn rejects_certificate_forms_without_state_description_or_file_input() {
        let without_view_state = CERTIFICATE_FIXTURE.replace(
            "<input type=\"hidden\" name=\"javax.faces.ViewState\" value=\"sanitized-fixture-view-state\">",
            "",
        );
        assert!(matches!(
            parse_certificate_form(&without_view_state),
            Err(SigaaCertificateParseError::InvalidViewState)
        ));

        let without_file = CERTIFICATE_FIXTURE.replace(
            "<input id=\"form:arquivo\" name=\"form:arquivo\" type=\"file\">",
            "",
        );
        assert!(matches!(
            parse_certificate_form(&without_file),
            Err(SigaaCertificateParseError::FormNotFound)
        ));
    }
}
