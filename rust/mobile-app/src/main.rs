use makepad_widgets::*;
use makepad_widgets::event::{ScrollEvent, TouchState};
use std::cell::Cell;
use makepad_widgets::makepad_platform::event::{HttpMethod, HttpRequest, NetworkResponse, NetworkResponseItem};
use makepad_widgets::makepad_platform::{HttpResponse, LiveId};
use suap_integrations::auth::{AuthMethod, AuthPage, AuthRequest, LoginFlow};

// Keep this manifest compatible with makepad-widgets 1.0.0. The CI's current
// cargo-makepad packaging tool reads the font list from the linked native app.
#[used]
#[cfg_attr(target_arch = "wasm32", link_section = "makepad.font-assets.v1")]
#[cfg_attr(
    all(not(target_arch = "wasm32"), target_vendor = "apple"),
    link_section = "__DATA,__mp_font_v1"
)]
#[cfg_attr(
    all(not(target_arch = "wasm32"), not(target_vendor = "apple")),
    link_section = ".makepad.font-assets.v1"
)]
static MAKEPAD_FONT_ASSETS_V1: [u8; 425] = *b"format=makepad.font-assets.v1\nset=Latin\nasset=makepad_widgets/resources/IBMPlexSans-Text.ttf\nasset=makepad_widgets/resources/IBMPlexSans-SemiBold.ttf\nasset=makepad_widgets/resources/IBMPlexSans-Italic.ttf\nasset=makepad_widgets/resources/IBMPlexSans-BoldItalic.ttf\nasset=makepad_widgets/resources/LiberationMono-Regular.ttf\nasset=makepad_widgets/resources/fa-solid-900.ttf\nasset=makepad_widgets/resources/NotoSans-Regular.ttf\n";

live_design! {
    use link::widgets::*;
    use link::theme::*;

    SurfaceCard = <RoundedView> {
        width: Fill
        height: Fit
        padding: 18
        flow: Down
        spacing: 10
        draw_bg: { color: #xffffff border_radius: 18.0 }
    }

    DemoBadge = <RoundedView> {
        width: Fit
        height: Fit
        padding: 8
        flow: Right
        align: { x: 0.5, y: 0.5 }
        draw_bg: { color: #xe8f2ef border_radius: 999.0 }
        <Label> {
            text: "PRÉVIA COM DADOS DE EXEMPLO"
            draw_text: { color: #x276257 text_style: { font_size: 10 } }
        }
    }

    App = {{App}} {
        ui: <Root> {
            main_window = <Window> {
                window: {
                    title: "SUAP IFAL"
                    inner_size: vec2(400, 820)
                }
                body = <View> {
                    width: Fill
                    height: Fill
                    flow: Down
                    show_bg: true
                    draw_bg: { color: #xf4f6f5 }

                    home_page = <ScrollYView> {
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 18
                        padding: 22

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            align: { y: 0.5 }
                            spacing: 12
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 3
                                <Label> {
                                    text: "SUAP IFAL"
                                    draw_text: { color: #x183d37 text_style: { font_size: 13 } }
                                }
                                <Label> {
                                    text: "ACOMPANHAMENTO ACADÊMICO"
                                    draw_text: { color: #x71807c text_style: { font_size: 9 } }
                                }
                            }
                            <RoundedView> {
                                width: 42
                                height: 42
                                align: { x: 0.5, y: 0.5 }
                                draw_bg: { color: #xdcebe6 border_radius: 21.0 }
                                <Label> {
                                    text: "IF"
                                    draw_text: { color: #x183d37 text_style: { font_size: 13 } }
                                }
                            }
                        }

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 4
                            <Label> {
                                text: "Olá, estudante"
                                draw_text: { color: #x172b27 text_style: { font_size: 28 } }
                            }
                            <Label> {
                                text: "Seu dia acadêmico, em um só lugar."
                                draw_text: { color: #x71807c text_style: { font_size: 14 } }
                            }
                        }

                        home_demo_badge = <DemoBadge> {}
                        <SurfaceCard> {
                            <Label> {
                                text: "CONECTE SUA CONTA"
                                draw_text: { color: #x398171 text_style: { font_size: 10 } }
                            }
                            <Label> {
                                text: "Entre pelo SUAP oficial para carregar seu boletim."
                                draw_text: { color: #x71807c text_style: { font_size: 12 } }
                            }
                            username_input = <TextInput> {
                                width: Fill
                                height: 48
                                empty_text: "Matrícula"
                            }
                            password_input = <TextInput> {
                                width: Fill
                                height: 48
                                empty_text: "Senha do SUAP"
                            }
                            login_button = <Button> {
                                text: "Entrar no SUAP"
                                width: Fill
                                height: 48
                                draw_bg: { color: #x173f39 border_radius: 14.0 }
                                draw_text: {
                                    color: #xffffff
                                    color_focus: #xffffff
                                    color_hover: #xffffff
                                    color_down: #xffffff
                                    text_style: { font_size: 13 }
                                }
                            }
                            verification_button = <Button> {
                                text: "Continuar no site oficial"
                                width: Fill
                                height: 44
                                draw_bg: { color: #xe8f2ef border_radius: 14.0 }
                                draw_text: {
                                    color: #x183d37
                                    color_focus: #x183d37
                                    color_hover: #x183d37
                                    color_down: #x183d37
                                    text_style: { font_size: 12 }
                                }
                            }
                            login_status = <Label> {
                                text: "A senha é enviada apenas ao SUAP oficial."
                                draw_text: { color: #x71807c text_style: { font_size: 11 } }
                            }
                        }

                        <RoundedView> {
                            width: Fill
                            height: Fit
                            padding: 20
                            flow: Down
                            spacing: 12
                            draw_bg: { color: #x173f39 border_radius: 22.0 }
                            <Label> {
                                text: "PRÓXIMA AULA"
                                draw_text: { color: #xb6d8ce text_style: { font_size: 10 } }
                            }
                            <Label> {
                                text: "Matemática"
                                draw_text: { color: #xffffff text_style: { font_size: 23 } }
                            }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 8
                                <Label> {
                                    text: "Funções  ·  Sala 04"
                                    draw_text: { color: #xd2e4df text_style: { font_size: 13 } }
                                }
                            }
                            <View> {
                                width: Fill
                                height: 1
                                show_bg: true
                                draw_bg: { color: #x3d655f }
                            }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                align: { y: 0.5 }
                                <Label> {
                                    text: "09:40  ·  começa em breve"
                                    draw_text: { color: #xffffff text_style: { font_size: 13 } }
                                }
                            }
                        }

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            spacing: 12
                            <RoundedView> {
                                width: Fill
                                height: Fit
                                padding: 15
                                flow: Down
                                spacing: 5
                                draw_bg: { color: #xffffff border_radius: 18.0 }
                                <Label> {
                                    text: "MÉDIA GERAL"
                                    draw_text: { color: #x71807c text_style: { font_size: 9 } }
                                }
                                average_value = <Label> {
                                    text: "8,4"
                                    draw_text: { color: #x183d37 text_style: { font_size: 25 } }
                                }
                                <Label> {
                                    text: "Boletim atual"
                                    draw_text: { color: #x71807c text_style: { font_size: 11 } }
                                }
                            }
                            <RoundedView> {
                                width: Fill
                                height: Fit
                                padding: 15
                                flow: Down
                                spacing: 5
                                draw_bg: { color: #xffffff border_radius: 18.0 }
                                <Label> {
                                    text: "FREQUÊNCIA"
                                    draw_text: { color: #x71807c text_style: { font_size: 9 } }
                                }
                                <Label> {
                                    text: "92%"
                                    draw_text: { color: #x183d37 text_style: { font_size: 25 } }
                                }
                                <Label> {
                                    text: "Neste período"
                                    draw_text: { color: #x71807c text_style: { font_size: 11 } }
                                }
                            }
                        }

                        <Label> {
                            text: "Acesso rápido"
                            draw_text: { color: #x172b27 text_style: { font_size: 18 } }
                        }
                        shortcut_bulletin = <Button> {
                            text: "Boletim  ·  Notas e frequência"
                            width: Fill
                            height: 54
                            draw_bg: { color: #xffffff border_radius: 16.0 }
                            draw_text: { color: #x183d37 text_style: { font_size: 13 } }
                        }
                        shortcut_schedule = <Button> {
                            text: "Horários  ·  Aulas da semana"
                            width: Fill
                            height: 54
                            draw_bg: { color: #xffffff border_radius: 16.0 }
                            draw_text: { color: #x183d37 text_style: { font_size: 13 } }
                        }
                        shortcut_notices = <Button> {
                            text: "Avisos  ·  Comunicados recentes"
                            width: Fill
                            height: 54
                            draw_bg: { color: #xffffff border_radius: 16.0 }
                            draw_text: { color: #x183d37 text_style: { font_size: 13 } }
                        }
                        <Label> {
                            text: "Os dados desta tela são demonstrativos."
                            draw_text: { color: #x89938f text_style: { font_size: 10 } }
                        }
                    }

                    grades_page = <ScrollYView> {
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 16
                        padding: 22
                        <Label> {
                            text: "Boletim"
                            draw_text: { color: #x172b27 text_style: { font_size: 28 } }
                        }
                        <DemoBadge> {}
                        <SurfaceCard> {
                            <Label> { text: "PERÍODO LETIVO" draw_text: { color: #x71807c text_style: { font_size: 10 } } }
                            <Label> { text: "1º semestre  ·  2026" draw_text: { color: #x183d37 text_style: { font_size: 18 } } }
                            <Label> { text: "Média geral" draw_text: { color: #x71807c text_style: { font_size: 12 } } }
                            bulletin_average = <Label> { text: "—" draw_text: { color: #x183d37 text_style: { font_size: 32 } } }
                        }
                        <Label> { text: "Disciplinas" draw_text: { color: #x172b27 text_style: { font_size: 18 } } }
                        <SurfaceCard> {
                            subject_1_name = <Label> { text: "—" draw_text: { color: #x183d37 text_style: { font_size: 15 } } }
                            subject_1_summary = <Label> { text: "Prévia de demonstração" draw_text: { color: #x71807c text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            subject_2_name = <Label> { text: "—" draw_text: { color: #x183d37 text_style: { font_size: 15 } } }
                            subject_2_summary = <Label> { text: "Prévia de demonstração" draw_text: { color: #x71807c text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            subject_3_name = <Label> { text: "—" draw_text: { color: #x183d37 text_style: { font_size: 15 } } }
                            subject_3_summary = <Label> { text: "Prévia de demonstração" draw_text: { color: #x71807c text_style: { font_size: 12 } } }
                        }
                        <Label> { text: "Dados demonstrativos para validar a interface." draw_text: { color: #x89938f text_style: { font_size: 10 } } }
                    }

                    schedule_page = <ScrollYView> {
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 16
                        padding: 22
                        <Label> { text: "Horários" draw_text: { color: #x172b27 text_style: { font_size: 28 } } }
                        <DemoBadge> {}
                        <Label> { text: "Hoje  ·  Sexta-feira" draw_text: { color: #x71807c text_style: { font_size: 14 } } }
                        <SurfaceCard> {
                            <Label> { text: "08:00 — 09:30" draw_text: { color: #x398171 text_style: { font_size: 11 } } }
                            <Label> { text: "Programação I" draw_text: { color: #x183d37 text_style: { font_size: 17 } } }
                            <Label> { text: "Laboratório 02" draw_text: { color: #x71807c text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            <Label> { text: "09:40 — 11:10" draw_text: { color: #x398171 text_style: { font_size: 11 } } }
                            <Label> { text: "Matemática" draw_text: { color: #x183d37 text_style: { font_size: 17 } } }
                            <Label> { text: "Sala 04" draw_text: { color: #x71807c text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            <Label> { text: "11:20 — 12:50" draw_text: { color: #x398171 text_style: { font_size: 11 } } }
                            <Label> { text: "Física" draw_text: { color: #x183d37 text_style: { font_size: 17 } } }
                            <Label> { text: "Sala 08" draw_text: { color: #x71807c text_style: { font_size: 12 } } }
                        }
                        <Label> { text: "Dados demonstrativos para validar a interface." draw_text: { color: #x89938f text_style: { font_size: 10 } } }
                    }

                    notices_page = <ScrollYView> {
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 16
                        padding: 22
                        <Label> { text: "Avisos" draw_text: { color: #x172b27 text_style: { font_size: 28 } } }
                        <DemoBadge> {}
                        <Label> { text: "Comunicados recentes" draw_text: { color: #x71807c text_style: { font_size: 14 } } }
                        <SurfaceCard> {
                            <Label> { text: "ACADÊMICO  ·  HOJE" draw_text: { color: #x398171 text_style: { font_size: 10 } } }
                            <Label> { text: "Calendário de avaliações" draw_text: { color: #x183d37 text_style: { font_size: 16 } } }
                            <Label> { text: "Confira as datas das próximas avaliações no portal acadêmico." draw_text: { color: #x71807c text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            <Label> { text: "CAMPUS  ·  ONTEM" draw_text: { color: #x398171 text_style: { font_size: 10 } } }
                            <Label> { text: "Funcionamento da biblioteca" draw_text: { color: #x183d37 text_style: { font_size: 16 } } }
                            <Label> { text: "Veja os horários de atendimento desta semana." draw_text: { color: #x71807c text_style: { font_size: 12 } } }
                        }
                        <Label> { text: "Dados demonstrativos para validar a interface." draw_text: { color: #x89938f text_style: { font_size: 10 } } }
                    }

                    <View> {
                        width: Fill
                        height: Fit
                        flow: Right
                        spacing: 4
                        padding: 8
                        show_bg: true
                        draw_bg: { color: #xffffff }
                        tab_home = <Button> {
                            text: "Painel"
                            width: Fill
                            height: 48
                            draw_bg: { color: #xffffff border_radius: 14.0 }
                            draw_text: {
                                color: #x183d37
                                color_focus: #x183d37
                                color_hover: #x183d37
                                color_down: #x183d37
                                text_style: { font_size: 10 }
                            }
                        }
                        tab_grades = <Button> {
                            text: "Boletim"
                            width: Fill
                            height: 48
                            draw_bg: { color: #xffffff border_radius: 14.0 }
                            draw_text: {
                                color: #x71807c
                                color_focus: #x71807c
                                color_hover: #x71807c
                                color_down: #x71807c
                                text_style: { font_size: 10 }
                            }
                        }
                        tab_schedule = <Button> {
                            text: "Horários"
                            width: Fill
                            height: 48
                            draw_bg: { color: #xffffff border_radius: 14.0 }
                            draw_text: {
                                color: #x71807c
                                color_focus: #x71807c
                                color_hover: #x71807c
                                color_down: #x71807c
                                text_style: { font_size: 10 }
                            }
                        }
                        tab_notices = <Button> {
                            text: "Avisos"
                            width: Fill
                            height: 48
                            draw_bg: { color: #xffffff border_radius: 14.0 }
                            draw_text: {
                                color: #x71807c
                                color_focus: #x71807c
                                color_hover: #x71807c
                                color_down: #x71807c
                                text_style: { font_size: 10 }
                            }
                        }
                    }
                }
            }
        }
    }
}

impl LiveRegister for App {
    fn live_register(cx: &mut Cx) {
        makepad_widgets::live_design(cx);
    }
}

app_main!(App);

const SUAP_AUTH_REQUEST_ID: u64 = 0x5355_4150_0001;
const SUAP_BULLETIN_REQUEST_ID: u64 = 0x5355_4150_0002;
const SUAP_WEBVIEW_REQUEST_ID: u64 = 0x5355_4150_0003;
const SUAP_ORIGIN: &str = "https://suap.ifal.edu.br";

#[derive(Live, LiveHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    active_page: usize,
    #[rust]
    scroll_touch: Option<ScrollTouch>,
    #[rust]
    login_flow: Option<LoginFlow>,
    #[rust]
    login_username: String,
    #[rust]
    login_password: String,
}

fn suap_response_url(response: &HttpResponse, fallback_path: &str) -> String {
    let path = response
        .headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("X-SUAP-Final-Path"))
        .and_then(|(_, values)| values.first())
        .map(|value| value.trim())
        .filter(|value| value.starts_with('/') && !value.starts_with("//"))
        .unwrap_or(fallback_path);
    format!("{SUAP_ORIGIN}{path}")
}

#[derive(Clone, Copy)]
struct ScrollTouch {
    pointer: u64,
    last_y: f64,
}

impl App {
    fn set_login_status(&mut self, cx: &mut Cx, message: &str) {
        self.ui.widget(id!(login_status)).set_text(cx, message);
    }

    fn begin_login(&mut self, cx: &mut Cx) {
        let username = self.login_username.trim().to_owned();
        if username.is_empty() || !username.chars().all(|character| character.is_ascii_digit()) {
            self.set_login_status(cx, "Informe uma matrícula numérica.");
            return;
        }

        let password = std::mem::take(&mut self.login_password);
        self.ui
            .text_input(id!(password_input))
            .restore_state(cx, Default::default());
        match LoginFlow::begin(username.clone(), password) {
            Ok((flow, request)) => {
                self.login_username = username;
                self.login_flow = Some(flow);
                self.ui
                    .widget(id!(verification_button))
                    .set_visible(cx, false);
                self.set_login_status(cx, "Conectando ao SUAP…");
                self.send_auth_request(cx, request);
            }
            Err(error) => self.set_login_status(cx, error.user_message()),
        }
    }

    fn send_auth_request(&self, cx: &mut Cx, auth: AuthRequest) {
        let method = match auth.method() {
            AuthMethod::Get => HttpMethod::GET,
            AuthMethod::Post => HttpMethod::POST,
        };
        let mut request = HttpRequest::new(auth.url().to_owned(), method);
        request.set_header("X-SUAP-Request".to_owned(), "1".to_owned());
        request.set_header(
            "User-Agent".to_owned(),
            "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36".to_owned(),
        );
        if let Some(referer) = auth.referer() {
            request.set_header("Referer".to_owned(), referer.to_owned());
        }
        if let Some(body) = auth.form_body() {
            request.set_header(
                "Content-Type".to_owned(),
                "application/x-www-form-urlencoded".to_owned(),
            );
            request.set_body(body);
        }
        cx.http_request(LiveId(SUAP_AUTH_REQUEST_ID), request);
    }

    fn open_official_login(&self, cx: &mut Cx) {
        let request = HttpRequest::new(
            "suap-native://open-login".to_owned(),
            HttpMethod::GET,
        );
        cx.http_request(LiveId(SUAP_WEBVIEW_REQUEST_ID), request);
    }

    fn request_bulletin(&mut self, cx: &mut Cx) {
        let url = format!(
            "{SUAP_ORIGIN}/edu/aluno/{}/?tab=boletim",
            self.login_username
        );
        self.set_login_status(cx, "Sessão confirmada. Carregando boletim…");
        let mut request = HttpRequest::new(url, HttpMethod::GET);
        request.set_header("X-SUAP-Request".to_owned(), "1".to_owned());
        request.set_header(
            "User-Agent".to_owned(),
            "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36".to_owned(),
        );
        cx.http_request(LiveId(SUAP_BULLETIN_REQUEST_ID), request);
    }

    fn handle_network_response(&mut self, cx: &mut Cx, item: &NetworkResponseItem) {
        let request_id = item.request_id;
        match &item.response {
            NetworkResponse::HttpResponse(response) => {
                if request_id == LiveId(SUAP_AUTH_REQUEST_ID) {
                    self.handle_auth_response(cx, response);
                } else if request_id == LiveId(SUAP_BULLETIN_REQUEST_ID) {
                    self.handle_bulletin_response(cx, response);
                } else if request_id == LiveId(SUAP_WEBVIEW_REQUEST_ID) {
                    if response.status_code == 200 {
                        self.request_bulletin(cx);
                    } else {
                        self.set_login_status(cx, "A autenticação oficial foi cancelada.");
                    }
                }
            }
            NetworkResponse::HttpRequestError(_) => {
                if request_id == LiveId(SUAP_AUTH_REQUEST_ID) {
                    self.login_flow = None;
                    self.set_login_status(cx, "Não foi possível conectar ao SUAP. Verifique a internet.");
                } else if request_id == LiveId(SUAP_BULLETIN_REQUEST_ID) {
                    self.set_login_status(cx, "Boletim indisponível. O último conteúdo permanece na tela.");
                } else if request_id == LiveId(SUAP_WEBVIEW_REQUEST_ID) {
                    self.set_login_status(cx, "Não foi possível abrir a autenticação oficial.");
                }
            }
            _ => {}
        }
    }

    fn handle_auth_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        let final_url = suap_response_url(response, "/accounts/login/");
        let body = response.get_string_body().unwrap_or_default();
        let page = AuthPage::new(response.status_code, final_url, body);
        let Some(flow) = self.login_flow.as_mut() else {
            return;
        };
        match flow.accept_response(page) {
            Ok(Some(request)) => self.send_auth_request(cx, request),
            Ok(None) => {
                self.login_flow = None;
                self.ui
                    .widget(id!(verification_button))
                    .set_visible(cx, false);
                self.request_bulletin(cx);
            }
            Err(error) => {
                self.login_flow = None;
                self.set_login_status(cx, error.user_message());
                if error == suap_integrations::auth::AuthError::VerificationRequired {
                    self.ui
                        .widget(id!(verification_button))
                        .set_visible(cx, true);
                }
            }
        }
    }

    fn handle_bulletin_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        if !(200..300).contains(&response.status_code) {
            self.set_login_status(cx, "O SUAP não conseguiu carregar o boletim.");
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.set_login_status(cx, "Sua sessão expirou. Entre novamente no SUAP.");
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        match suap_integrations::bulletin::parse_subjects(&html) {
            Ok(subjects) => {
                self.apply_subjects(cx, &subjects);
                self.ui
                    .widget(id!(home_demo_badge))
                    .set_visible(cx, false);
                self.set_login_status(cx, "Boletim carregado do SUAP.");
            }
            Err(_) => self.set_login_status(cx, "O formato do boletim mudou. Os dados exibidos foram mantidos."),
        }
    }

    fn apply_subjects(&mut self, cx: &mut Cx, subjects: &[suap_domain::Subject]) {
        let statistics = suap_domain::calculate_statistics(subjects, None, None, None, None);
        let overall = statistics
            .overall_average
            .map(|value| suap_domain::format_grade(Some(value)))
            .unwrap_or_else(|| "—".to_owned())
            .replace('.', ",");
        self.ui.widget(id!(average_value)).set_text(cx, &overall);
        self.ui
            .widget(id!(bulletin_average))
            .set_text(cx, &overall);

        let name_widgets = [
            self.ui.widget(id!(subject_1_name)),
            self.ui.widget(id!(subject_2_name)),
            self.ui.widget(id!(subject_3_name)),
        ];
        let summary_widgets = [
            self.ui.widget(id!(subject_1_summary)),
            self.ui.widget(id!(subject_2_summary)),
            self.ui.widget(id!(subject_3_summary)),
        ];

        for (index, subject) in subjects.iter().take(3).enumerate() {
            name_widgets[index].set_text(cx, &subject.name);
            let average = statistics.subjects[index]
                .average
                .map(|value| suap_domain::format_grade(Some(value)))
                .unwrap_or_else(|| "—".to_owned())
                .replace('.', ",");
            let absences = subject.absences.as_deref().unwrap_or("—");
            let summary = format!("Média {average}  ·  {absences} faltas");
            summary_widgets[index].set_text(cx, &summary);
        }
    }

    fn handle_touch_scroll(&mut self, cx: &mut Cx, event: &Event) {
        let Event::TouchUpdate(update) = event else {
            return;
        };

        for touch in &update.touches {
            match touch.state {
                TouchState::Start if self.scroll_touch.is_none() => {
                    let page = match self.active_page {
                        1 => self.ui.widget(id!(grades_page)),
                        2 => self.ui.widget(id!(schedule_page)),
                        3 => self.ui.widget(id!(notices_page)),
                        _ => self.ui.widget(id!(home_page)),
                    };
                    if page.visible() && page.area().rect(cx).contains(touch.abs) {
                        self.scroll_touch = Some(ScrollTouch {
                            pointer: touch.uid,
                            last_y: touch.abs.y,
                        });
                    }
                }
                TouchState::Move => {
                    if let Some(mut active_touch) = self.scroll_touch {
                        if active_touch.pointer == touch.uid {
                            let delta_y = active_touch.last_y - touch.abs.y;
                            if delta_y.abs() > f64::EPSILON {
                                let scroll_event = Event::Scroll(ScrollEvent {
                                    window_id: update.window_id,
                                    scroll: dvec2(0.0, delta_y),
                                    abs: touch.abs,
                                    modifiers: update.modifiers,
                                    handled_x: Cell::new(false),
                                    handled_y: Cell::new(false),
                                    is_mouse: false,
                                    time: update.time,
                                });
                                self.ui
                                    .handle_event(cx, &scroll_event, &mut Scope::empty());
                            }
                            active_touch.last_y = touch.abs.y;
                            self.scroll_touch = Some(active_touch);
                        }
                    }
                }
                TouchState::Stop => {
                    if self
                        .scroll_touch
                        .is_some_and(|active_touch| active_touch.pointer == touch.uid)
                    {
                        self.scroll_touch = None;
                    }
                }
                TouchState::Start | TouchState::Stable => {}
            }
        }
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        const DEMO_BULLETIN: &str = include_str!(
            "../../crates/suap-integrations/tests/fixtures/boletim.html"
        );

        if let Ok(subjects) = suap_integrations::bulletin::parse_subjects(DEMO_BULLETIN) {
            self.apply_subjects(cx, &subjects);
        }
        self.ui
            .text_input(id!(password_input))
            .set_is_password(cx, true);
        self.ui
            .widget(id!(verification_button))
            .set_visible(cx, false);
        cx.redraw_all();
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if let Some(username) = self.ui.text_input(id!(username_input)).changed(actions) {
            self.login_username = username;
        }
        if let Some(password) = self.ui.text_input(id!(password_input)).changed(actions) {
            self.login_password = password;
        }
        if self.ui.button(id!(login_button)).clicked(actions) {
            self.begin_login(cx);
        }
        if self.ui.button(id!(verification_button)).clicked(actions) {
            self.open_official_login(cx);
        }

        let selected = if self.ui.button(id!(tab_home)).clicked(actions) {
            Some(0)
        } else if self.ui.button(id!(tab_grades)).clicked(actions) {
            Some(1)
        } else if self.ui.button(id!(tab_schedule)).clicked(actions) {
            Some(2)
        } else if self.ui.button(id!(tab_notices)).clicked(actions) {
            Some(3)
        } else if self.ui.button(id!(shortcut_bulletin)).clicked(actions) {
            Some(1)
        } else if self.ui.button(id!(shortcut_schedule)).clicked(actions) {
            Some(2)
        } else if self.ui.button(id!(shortcut_notices)).clicked(actions) {
            Some(3)
        } else {
            None
        };

        if let Some(selected) = selected {
            self.active_page = selected;
            self.scroll_touch = None;
            self.ui
                .widget(id!(home_page))
                .set_visible(cx, selected == 0);
            self.ui
                .widget(id!(grades_page))
                .set_visible(cx, selected == 1);
            self.ui
                .widget(id!(schedule_page))
                .set_visible(cx, selected == 2);
            self.ui
                .widget(id!(notices_page))
                .set_visible(cx, selected == 3);

        }
    }
}

impl AppMain for App {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.handle_touch_scroll(cx, event);
        if let Event::NetworkResponses(responses) = event {
            for response in responses {
                self.handle_network_response(cx, response);
            }
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}

#[cfg(not(target_os = "android"))]
#[allow(dead_code)]
fn main() {
    app_main();
}
