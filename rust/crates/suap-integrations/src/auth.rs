//! SUAP authentication handshake ported from the legacy Android repository.
//!
//! The platform adapter must keep one cookie jar across the GET and POST,
//! reject redirects outside the official HTTPS origin, and call this module
//! away from the UI thread. Session recovery and request retries belong to
//! suap-application's sync coordinator, never this login operation.

use scraper::{Html, Selector};
use std::{error::Error, fmt};

pub const SUAP_ORIGIN: &str = "https://suap.ifal.edu.br";
pub const SUAP_LOGIN_URL: &str = "https://suap.ifal.edu.br/accounts/login/";

/// Only safe classifications cross from the platform HTTP stack into the UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportError {
    NoInternet,
    Timeout,
    Other,
}

/// Result categories mirror the legacy SuapError cases used by login.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthError {
    NoCredentials,
    InvalidCredentials,
    VerificationRequired,
    NoInternet,
    Timeout,
    SuapUnavailable,
    UnsafeRedirect,
    UnexpectedResponse,
}

impl AuthError {
    pub fn user_message(self) -> &'static str {
        match self {
            Self::NoCredentials => "Informe suas credenciais do SUAP.",
            Self::InvalidCredentials => "Confira sua matrícula e senha.",
            Self::VerificationRequired => "O SUAP solicitou uma verificação.",
            Self::NoInternet => "Sem internet. Verifique sua conexão.",
            Self::Timeout => "O SUAP demorou para responder. Tente novamente.",
            Self::SuapUnavailable => "O SUAP está indisponível no momento.",
            Self::UnsafeRedirect | Self::UnexpectedResponse => {
                "Não foi possível concluir a atualização."
            }
        }
    }
}

impl fmt::Display for AuthError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.user_message())
    }
}

impl Error for AuthError {}

impl From<TransportError> for AuthError {
    fn from(error: TransportError) -> Self {
        match error {
            TransportError::NoInternet => Self::NoInternet,
            TransportError::Timeout => Self::Timeout,
            TransportError::Other => Self::UnexpectedResponse,
        }
    }
}

/// Credentials are borrowed for one operation and are never stored or logged here.
pub struct Credentials<'a> {
    pub username: &'a str,
    pub password: &'a str,
}

/// An HTTP page returned by the platform adapter after following allowed redirects.
///
/// Avoid deriving Debug: the body can contain personal academic data or form tokens.
pub struct AuthPage {
    status: u16,
    final_url: String,
    body: String,
}

impl AuthPage {
    pub fn new(status: u16, final_url: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            status,
            final_url: final_url.into(),
            body: body.into(),
        }
    }
}

/// Minimal HTTP seam. Implementations must submit form fields as
/// application/x-www-form-urlencoded and share cookies between both calls.
pub trait AuthTransport {
    fn get(&mut self, url: &str) -> Result<AuthPage, TransportError>;

    fn post_form(
        &mut self,
        url: &str,
        referer: &str,
        fields: &[(&str, &str)],
    ) -> Result<AuthPage, TransportError>;
}

/// Performs the same single GET + CSRF-protected POST as the Kotlin
/// SuapAuthRepository. This function never retries and never handles CAPTCHA;
/// it returns a user-action error so the app can present the official flow.
pub fn login(
    transport: &mut impl AuthTransport,
    credentials: Credentials<'_>,
) -> Result<(), AuthError> {
    if credentials.username.trim().is_empty() || credentials.password.trim().is_empty() {
        return Err(AuthError::NoCredentials);
    }

    let login_page = transport.get(SUAP_LOGIN_URL)?;
    validate_page(&login_page)?;
    if !is_success(login_page.status) {
        return Err(classify_http_status(login_page.status));
    }

    let csrf_token = csrf_token(&login_page.body).ok_or(AuthError::VerificationRequired)?;
    let fields = [
        ("username", credentials.username),
        ("password", credentials.password),
        ("csrfmiddlewaretoken", csrf_token.as_str()),
        ("this_is_the_login_form", "1"),
        ("next", "/"),
    ];
    let response = transport.post_form(SUAP_LOGIN_URL, SUAP_LOGIN_URL, &fields)?;
    validate_page(&response)?;
    classify_login_response(response.status, &response.final_url, &response.body)
}
}

fn validate_page(page: &AuthPage) -> Result<(), AuthError> {
    if is_official_suap_url(&page.final_url) {
        Ok(())
    } else {
        Err(AuthError::UnsafeRedirect)
    }
}

fn is_success(status: u16) -> bool {
    (200..300).contains(&status)
}

fn classify_http_status(status: u16) -> AuthError {
    if status >= 500 {
        AuthError::SuapUnavailable
    } else {
        AuthError::UnexpectedResponse
    }
}

/// Accepts only the official origin, with an optional explicit default TLS port.
pub fn is_official_suap_url(url: &str) -> bool {
    let Some(authority_and_path) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = authority_and_path
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    authority.eq_ignore_ascii_case("suap.ifal.edu.br")
        || authority.eq_ignore_ascii_case("suap.ifal.edu.br:443")
}

fn csrf_token(html: &str) -> Option<String> {
    let document = Html::parse_document(html);
    let input = selector("input[name='csrfmiddlewaretoken']");
    document
        .select(&input)
        .next()
        .and_then(|element| element.value().attr("value"))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn requires_login(status: &u16, final_url: &str, html: &str) -> bool {
    if *status == 401 || login_route(final_url) {
        return true;
    }
    let document = Html::parse_document(html);
    let login_form = selector("input[name='this_is_the_login_form']");
    let username = selector("input#id_username");
    let password = selector("input#id_password");
    document.select(&login_form).next().is_some()
        || (document.select(&username).next().is_some()
            && document.select(&password).next().is_some())
}

/// HTTP verb requested by the asynchronous login flow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthMethod {
    Get,
    Post,
}

/// One step in the GET-CSRF / POST login transaction.
///
/// Credentials live in the POST body only until the platform adapter submits
/// it. Do not derive Debug or log this request.
pub struct AuthRequest {
    method: AuthMethod,
    url: String,
    referer: Option<String>,
    form_fields: Vec<(String, String)>,
}

impl AuthRequest {
    pub fn method(&self) -> AuthMethod {
        self.method
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn referer(&self) -> Option<&str> {
        self.referer.as_deref()
    }

    /// Returns an application/x-www-form-urlencoded body for POST requests.
    pub fn form_body(&self) -> Option<Vec<u8>> {
        if self.method == AuthMethod::Get {
            return None;
        }
        let encoded = self
            .form_fields
            .iter()
            .map(|(key, value)| format!("{}={}", form_component(key), form_component(value)))
            .collect::<Vec<_>>()
            .join("&");
        Some(encoded.into_bytes())
    }
}

/// Asynchronous form of the legacy login sequence for Makepad's event-driven
/// HTTP API. The caller starts the GET, passes each response back, and submits
/// the optional next request. There is exactly one POST and no hidden retry.
pub struct LoginFlow {
    username: String,
    password: Option<String>,
    stage: LoginFlowStage,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum LoginFlowStage {
    AwaitingLoginPage,
    AwaitingLoginResult,
    Finished,
}

impl LoginFlow {
    pub fn begin(
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Result<(Self, AuthRequest), AuthError> {
        let username = username.into();
        let password = password.into();
        if username.trim().is_empty() || password.trim().is_empty() {
            return Err(AuthError::NoCredentials);
        }

        Ok((
            Self {
                username,
                password: Some(password),
                stage: LoginFlowStage::AwaitingLoginPage,
            },
            AuthRequest {
                method: AuthMethod::Get,
                url: SUAP_LOGIN_URL.to_owned(),
                referer: None,
                form_fields: Vec::new(),
            },
        ))
    }

    /// Consumes one HTTP response and yields the next request, or completes the
    /// login. A failed or out-of-order response ends the flow and drops the
    /// password held for the pending POST.
    pub fn accept_response(
        &mut self,
        response: AuthPage,
    ) -> Result<Option<AuthRequest>, AuthError> {
        if self.stage == LoginFlowStage::Finished {
            return Err(AuthError::UnexpectedResponse);
        }
        if let Err(error) = validate_page(&response) {
            return self.fail(error);
        }

        match self.stage {
            LoginFlowStage::AwaitingLoginPage => {
                if !is_success(response.status) {
                    return self.fail(classify_http_status(response.status));
                }
                let Some(csrf) = csrf_token(&response.body) else {
                    return self.fail(AuthError::VerificationRequired);
                };
                let Some(password) = self.password.take() else {
                    return self.fail(AuthError::UnexpectedResponse);
                };
                let fields = vec![
                    ("username".to_owned(), self.username.clone()),
                    ("password".to_owned(), password),
                    ("csrfmiddlewaretoken".to_owned(), csrf),
                    ("this_is_the_login_form".to_owned(), "1".to_owned()),
                    ("next".to_owned(), "/".to_owned()),
                ];
                self.stage = LoginFlowStage::AwaitingLoginResult;
                Ok(Some(AuthRequest {
                    method: AuthMethod::Post,
                    url: SUAP_LOGIN_URL.to_owned(),
                    referer: Some(SUAP_LOGIN_URL.to_owned()),
                    form_fields: fields,
                }))
            }
            LoginFlowStage::AwaitingLoginResult => {
                match classify_login_response(
                    response.status,
                    &response.final_url,
                    &response.body,
                ) {
                    Ok(()) => {
                        self.stage = LoginFlowStage::Finished;
                        Ok(None)
                    }
                    Err(error) => self.fail(error),
                }
            }
            LoginFlowStage::Finished => Err(AuthError::UnexpectedResponse),
        }
    }

    fn fail<T>(&mut self, error: AuthError) -> Result<T, AuthError> {
        self.password = None;
        self.stage = LoginFlowStage::Finished;
        Err(error)
    }
}

fn classify_login_response(
    status: u16,
    final_url: &str,
    html: &str,
) -> Result<(), AuthError> {
    if !is_success(status) {
        return Err(classify_http_status(status));
    }
    if requires_login(&status, final_url, html) && contains_verification_challenge(html) {
        return Err(AuthError::VerificationRequired);
    }
    if contains_invalid_credentials(html) {
        return Err(AuthError::InvalidCredentials);
    }
    if requires_login(&status, final_url, html) || html.trim().is_empty() {
        return Err(AuthError::VerificationRequired);
    }
    Ok(())
}

fn form_component(value: &str) -> String {
    use std::fmt::Write;

    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'*' | b'-' | b'.' | b'_') {
            encoded.push(char::from(byte));
        } else if byte == b' ' {
            encoded.push('+');
        } else {
            write!(&mut encoded, "%{byte:02X}").expect("writing to String cannot fail");
        }
    }
    encoded
}

fn login_route(url: &str) -> bool {
    let Some(authority_and_path) = url.strip_prefix("https://") else {
        return false;
    };
    let Some((authority, path)) = authority_and_path.split_once('/') else {
        return false;
    };
    (authority.eq_ignore_ascii_case("suap.ifal.edu.br")
        || authority.eq_ignore_ascii_case("suap.ifal.edu.br:443"))
        && (path.starts_with("accounts/login"))
}

fn contains_verification_challenge(html: &str) -> bool {
    let lowered = html.to_lowercase();
    lowered.contains("captcha") || lowered.contains("verificação")
}

fn contains_invalid_credentials(html: &str) -> bool {
    let lowered = html.to_lowercase();
    lowered.contains("alert-error")
        || lowered.contains("errorlist")
        || lowered.contains("usuário e/ou senha inválidos")
}

fn selector(query: &str) -> Selector {
    Selector::parse(query).expect("static login selector is valid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    const USERNAME: &str = "202400123";
    const PASSWORD: &str = "example-password";
    const CSRF: &str = "csrf-fixture-token";
    type RecordedRequest = (String, Option<String>, Vec<(String, String)>);

    struct MockTransport {
        responses: VecDeque<Result<AuthPage, TransportError>>,
        requests: Vec<RecordedRequest>,
    }

    impl MockTransport {
        fn new(responses: impl IntoIterator<Item = Result<AuthPage, TransportError>>) -> Self {
            Self {
                responses: responses.into_iter().collect(),
                requests: Vec::new(),
            }
        }

        fn response(status: u16, url: &str, body: &str) -> Result<AuthPage, TransportError> {
            Ok(AuthPage::new(status, url, body))
        }

        fn next(&mut self) -> Result<AuthPage, TransportError> {
            self.responses
                .pop_front()
                .expect("test provides one response per request")
        }
    }

    impl AuthTransport for MockTransport {
        fn get(&mut self, url: &str) -> Result<AuthPage, TransportError> {
            self.requests.push((url.to_owned(), None, Vec::new()));
            self.next()
        }

        fn post_form(
            &mut self,
            url: &str,
            referer: &str,
            fields: &[(&str, &str)],
        ) -> Result<AuthPage, TransportError> {
            self.requests.push((
                url.to_owned(),
                Some(referer.to_owned()),
                fields
                    .iter()
                    .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                    .collect(),
            ));
            self.next()
        }
    }

    fn credentials() -> Credentials<'static> {
        Credentials {
            username: USERNAME,
            password: PASSWORD,
        }
    }

    fn csrf_page() -> Result<AuthPage, TransportError> {
        MockTransport::response(
            200,
            SUAP_LOGIN_URL,
            &format!(r#"<input name="csrfmiddlewaretoken" value="{CSRF}">"#),
        )
    }

    #[test]
    fn asynchronous_flow_emits_csrf_post_then_finishes() {
        let (mut flow, get) = LoginFlow::begin(USERNAME, PASSWORD).unwrap();
        assert_eq!(get.method(), AuthMethod::Get);
        assert_eq!(get.url(), SUAP_LOGIN_URL);
        assert!(get.referer().is_none());
        assert!(get.form_body().is_none());

        let post = flow
            .accept_response(AuthPage::new(
                200,
                SUAP_LOGIN_URL,
                format!(r#"<input name="csrfmiddlewaretoken" value="{CSRF}">"#),
            ))
            .unwrap()
            .expect("successful login page yields the single POST");
        assert_eq!(post.method(), AuthMethod::Post);
        assert_eq!(post.referer(), Some(SUAP_LOGIN_URL));
        assert_eq!(
            post.form_body().unwrap(),
            format!(
                "username={USERNAME}&password={PASSWORD}&csrfmiddlewaretoken={CSRF}&this_is_the_login_form=1&next=%2F"
            )
            .into_bytes()
        );

        assert!(flow
            .accept_response(AuthPage::new(
                200,
                "https://suap.ifal.edu.br/",
                "<main>Boletim</main>",
            ))
            .unwrap()
            .is_none());
        assert_eq!(
            flow.accept_response(AuthPage::new(
                200,
                "https://suap.ifal.edu.br/",
                "<main>late response</main>",
            ))
            .unwrap_err(),
            AuthError::UnexpectedResponse
        );
    }

    #[test]
    fn asynchronous_flow_encodes_special_credential_characters() {
        let (mut flow, _) = LoginFlow::begin("user+tag", "a b&c/ç").unwrap();
        let request = flow
            .accept_response(AuthPage::new(
                200,
                SUAP_LOGIN_URL,
                format!(r#"<input name="csrfmiddlewaretoken" value="{CSRF}">"#),
            ))
            .unwrap()
            .unwrap();

        let body = String::from_utf8(request.form_body().unwrap()).unwrap();
        assert!(body.starts_with("username=user%2Btag&password=a+b%26c%2F%C3%A7&"));
    }

    #[test]
    fn asynchronous_flow_stops_before_post_when_csrf_is_missing() {
        let (mut flow, _) = LoginFlow::begin(USERNAME, PASSWORD).unwrap();
        assert_eq!(
            flow.accept_response(AuthPage::new(200, SUAP_LOGIN_URL, "<main>empty</main>"))
                .unwrap_err(),
            AuthError::VerificationRequired
        );
        assert_eq!(
            flow.accept_response(AuthPage::new(
                200,
                "https://suap.ifal.edu.br/",
                "<main>late response</main>",
            ))
            .unwrap_err(),
            AuthError::UnexpectedResponse
        );
    }

    #[test]
    fn refuses_blank_credentials_without_network_requests() {
        let mut transport = MockTransport::new([]);
        let error = login(
            &mut transport,
            Credentials {
                username: "  ",
                password: PASSWORD,
            },
        )
        .unwrap_err();

        assert_eq!(error, AuthError::NoCredentials);
        assert!(transport.requests.is_empty());
    }

    #[test]
    fn sends_legacy_csrf_form_and_accepts_authenticated_page() {
        let mut transport = MockTransport::new([
            csrf_page(),
            MockTransport::response(200, "https://suap.ifal.edu.br/", "<main>Boletim</main>"),
        ]);

        assert!(login(&mut transport, credentials()).is_ok());
        assert_eq!(transport.requests.len(), 2);
        assert_eq!(
            transport.requests[1],
            (
                SUAP_LOGIN_URL.to_owned(),
                Some(SUAP_LOGIN_URL.to_owned()),
                vec![
                    ("username".to_owned(), USERNAME.to_owned()),
                    ("password".to_owned(), PASSWORD.to_owned()),
                    ("csrfmiddlewaretoken".to_owned(), CSRF.to_owned()),
                    ("this_is_the_login_form".to_owned(), "1".to_owned()),
                    ("next".to_owned(), "/".to_owned()),
                ],
            )
        );
    }

    #[test]
    fn missing_csrf_requests_user_verification_and_does_not_post() {
        let mut transport = MockTransport::new([MockTransport::response(
            200,
            SUAP_LOGIN_URL,
            "<form>login</form>",
        )]);

        assert_eq!(
            login(&mut transport, credentials()).unwrap_err(),
            AuthError::VerificationRequired
        );
        assert_eq!(transport.requests.len(), 1);
    }

    #[test]
    fn invalid_credentials_are_reported_without_retrying() {
        let mut transport = MockTransport::new([
            csrf_page(),
            MockTransport::response(
                200,
                SUAP_LOGIN_URL,
                r#"<div class="alert-error">Usuário e/ou senha inválidos</div>"#,
            ),
        ]);

        let error = login(&mut transport, credentials()).unwrap_err();
        assert_eq!(error, AuthError::InvalidCredentials);
        assert_eq!(transport.requests.len(), 2);
    }

    #[test]
    fn captcha_stays_an_interactive_user_action() {
        let mut transport = MockTransport::new([
            csrf_page(),
            MockTransport::response(
                200,
                SUAP_LOGIN_URL,
                r#"<div>CAPTCHA verification required</div><form><input id="id_username"><input id="id_password"></form>"#,
            ),
        ]);

        assert_eq!(
            login(&mut transport, credentials()).unwrap_err(),
            AuthError::VerificationRequired
        );
        assert_eq!(transport.requests.len(), 2);
    }

    #[test]
    fn missing_or_rejected_login_page_is_not_a_success() {
        let mut transport = MockTransport::new([
            csrf_page(),
            MockTransport::response(
                200,
                "https://suap.ifal.edu.br/accounts/login/",
                "<main>not authenticated</main>",
            ),
        ]);

        assert_eq!(
            login(&mut transport, credentials()).unwrap_err(),
            AuthError::VerificationRequired
        );
    }

    #[test]
    fn rejects_external_redirects_before_sending_credentials() {
        let mut transport = MockTransport::new([MockTransport::response(
            200,
            "https://suap.ifal.edu.br.attacker.example/accounts/login/",
            r#"<input name="csrfmiddlewaretoken" value="csrf">"#,
        )]);

        assert_eq!(
            login(&mut transport, credentials()).unwrap_err(),
            AuthError::UnsafeRedirect
        );
        assert_eq!(transport.requests.len(), 1);
    }

    #[test]
    fn rejects_downgrade_or_external_redirect_after_post() {
        let mut transport = MockTransport::new([
            csrf_page(),
            MockTransport::response(200, "http://suap.ifal.edu.br/", "<main>ok</main>"),
        ]);

        assert_eq!(
            login(&mut transport, credentials()).unwrap_err(),
            AuthError::UnsafeRedirect
        );
    }

    #[test]
    fn maps_server_and_transport_failures_to_safe_errors() {
        let mut unavailable = MockTransport::new([MockTransport::response(
            503,
            SUAP_LOGIN_URL,
            "private response body",
        )]);
        assert_eq!(
            login(&mut unavailable, credentials()).unwrap_err(),
            AuthError::SuapUnavailable
        );

        let mut offline = MockTransport::new([Err(TransportError::NoInternet)]);
        assert_eq!(
            login(&mut offline, credentials()).unwrap_err(),
            AuthError::NoInternet
        );
    }

    #[test]
    fn url_allowlist_rejects_lookalikes_and_non_https_origins() {
        for url in [
            "http://suap.ifal.edu.br/accounts/login/",
            "https://suap.ifal.edu.br.attacker.example/",
            "https://suap.ifal.edu.br@attacker.example/",
            "https://attacker.example/suap.ifal.edu.br/",
        ] {
            assert!(!is_official_suap_url(url), "unexpectedly allowed {url}");
        }

        assert!(is_official_suap_url(SUAP_LOGIN_URL));
        assert!(is_official_suap_url("https://suap.ifal.edu.br:443/"));
    }

    #[test]
    fn user_facing_errors_never_include_credentials() {
        let error = AuthError::InvalidCredentials;
        assert!(!error.user_message().contains(USERNAME));
        assert!(!error.user_message().contains(PASSWORD));
    }
}
