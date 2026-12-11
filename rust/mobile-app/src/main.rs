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
        padding: 10
        flow: Down
        spacing: 6
        draw_bg: { color: #xffffff border_radius: 14.0 border_size: 1.0 border_color: #xe3e9ed }
    }

    DemoBadge = <RoundedView> {
        width: Fit
        height: Fit
        padding: 5
        flow: Right
        align: { x: 0.5, y: 0.5 }
        draw_bg: { color: #xe7f5ef border_radius: 999.0 }
        <Label> {
            text: "DEMO"
            draw_text: { color: #x276257 text_style: { font_size: 9 } }
        }
    }

    LoginInput = <TextInput> {
        width: Fill
        height: 46
        draw_bg: { color: #xf1f5f8 border_radius: 12.0 }
        draw_text: { color: #x142f4f text_style: { font_size: 13 } }
    }

    PrimaryAction = <Button> {
        width: Fill
        height: 48
        draw_bg: { color: #x005b96 border_radius: 14.0 border_size: 0.0 }
        draw_text: {
            color: #xffffff
            color_focus: #xffffff
            color_hover: #xffffff
            color_down: #xffffff
            text_style: { font_size: 13 }
        }
    }

    QuickAction = <Button> {
        width: Fill
        height: 48
        draw_bg: { color: #xffffff border_radius: 12.0 border_size: 0.0 }
        draw_text: {
            color: #x142f4f
            color_focus: #x142f4f
            color_hover: #x142f4f
            color_down: #x142f4f
            text_style: { font_size: 10 }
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
                    draw_bg: { color: #xf4f6f8 }

                    home_page = <ScrollYView> {
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 6
                        padding: 12

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            align: { y: 0.5 }
                            spacing: 8
                            <RoundedView> {
                                width: 36
                                height: 36
                                align: { x: 0.5, y: 0.5 }
                                draw_bg: { color: #x005b96 border_radius: 12.0 }
                                <Label> {
                                    text: "IFAL"
                                    draw_text: { color: #xffffff text_style: { font_size: 10 } }
                                }
                            }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 1
                                <Label> {
                                    text: "SUAP IFAL"
                                    draw_text: { color: #x142f4f text_style: { font_size: 13 } }
                                }
                                <Label> {
                                    text: "PORTAL DO ESTUDANTE · IFAL"
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 9 } }
                                }
                            }
                            home_demo_badge = <DemoBadge> {}
                        }

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 2
                            <Label> {
                                text: "Olá, estudante!"
                                draw_text: { color: #x142f4f text_style: { font_size: 18 } }
                            }
                            <Label> {
                                text: "Seu resumo acadêmico de hoje"
                                draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                            }
                        }

                        <SurfaceCard> {
                            width: Fill
                            padding: 8
                            spacing: 8
                            draw_bg: { color: #xeaf2f7 border_radius: 14.0 border_size: 1.0 border_color: #xd8e4ec }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                align: { y: 0.5 }
                                <RoundedView> {
                                    width: 30
                                    height: 30
                                    align: { x: 0.5, y: 0.5 }
                                    draw_bg: { color: #xe7f5ef border_radius: 10.0 }
                                    <Label> {
                                        text: "S"
                                        draw_text: { color: #x087f72 text_style: { font_size: 12 } }
                                    }
                                }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 1
                                    <Label> {
                                        text: "Conta SUAP"
                                        draw_text: { color: #x142f4f text_style: { font_size: 11 } }
                                    }
                                    <Label> {
                                        text: "Sincronize notas e avisos."
                                        draw_text: { color: #x5d6b7a text_style: { font_size: 9 } }
                                    }
                                }
                                connect_account_button = <PrimaryAction> {
                                    text: "Entrar"
                                    width: 68
                                    height: 48
                                }
                            }
                            login_form = <View> {
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 9
                                username_input = <LoginInput> {
                                    empty_text: "Matrícula"
                                }
                                password_input = <LoginInput> {
                                    empty_text: "Senha do SUAP"
                                }
                                login_button = <PrimaryAction> {
                                    text: "Entrar no SUAP"
                                }
                                verification_button = <QuickAction> {
                                    text: "Continuar no site oficial"
                                    visible: true
                                }
                                login_status = <Label> {
                                    text: "Sua senha é validada no SUAP oficial."
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                                }
                            }
                        }

                        <RoundedView> {
                            width: Fill
                            height: Fit
                            flow: Right
                            spacing: 8
                            padding: 10
                            draw_bg: { color: #xe2eee9 border_radius: 16.0 border_size: 1.0 border_color: #xd2e2dc }
                            <RoundedView> {
                                width: 44
                                height: 44
                                align: { x: 0.5, y: 0.5 }
                                draw_bg: { color: #xcce4dc border_radius: 11.0 }
                                <Label> {
                                    text: "09:40"
                                    draw_text: { color: #x276257 text_style: { font_size: 9 } }
                                }
                            }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 2
                                <Label> {
                                    text: "PRÓXIMA AULA  ·  HOJE"
                                    draw_text: { color: #x087f72 text_style: { font_size: 9 } }
                                }
                                <Label> {
                                    text: "Matemática"
                                    draw_text: { color: #x142f4f text_style: { font_size: 14 } }
                                }
                                <Label> {
                                    text: "Funções  ·  Sala 04"
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                                }
                            }
                        }

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            spacing: 8
                            <SurfaceCard> {
                                width: Fill
                                height: 82
                                padding: 9
                                spacing: 2
                                draw_bg: { color: #xeaf2f7 border_radius: 14.0 border_size: 1.0 border_color: #xd8e4ec }
                                <Label> {
                                    text: "MÉDIA GERAL"
                                    draw_text: { color: #x005b96 text_style: { font_size: 9 } }
                                }
                                average_value = <Label> {
                                    text: "—"
                                    draw_text: { color: #x142f4f text_style: { font_size: 18 } }
                                }
                                <Label> {
                                    text: "Boletim"
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 9 } }
                                }
                            }
                            <SurfaceCard> {
                                width: Fill
                                height: 82
                                padding: 9
                                spacing: 2
                                draw_bg: { color: #xe7f5ef border_radius: 14.0 border_size: 1.0 border_color: #xd2e2dc }
                                <Label> {
                                    text: "DISCIPLINAS"
                                    draw_text: { color: #x087f72 text_style: { font_size: 9 } }
                                }
                                subject_count = <Label> {
                                    text: "—"
                                    draw_text: { color: #x142f4f text_style: { font_size: 18 } }
                                }
                                <Label> {
                                    text: "No período"
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 9 } }
                                }
                            }
                        }

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 5
                            <Label> {
                                text: "SERVIÇOS ACADÊMICOS"
                                draw_text: { color: #x142f4f text_style: { font_size: 11 } }
                            }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 6
                                shortcut_bulletin = <QuickAction> {
                                    text: "B  Boletim"
                                    draw_bg: { color: #xeaf2f7 border_radius: 12.0 border_size: 0.0 }
                                    draw_text: { color: #x005b96 color_focus: #x005b96 color_hover: #x005b96 color_down: #x005b96 text_style: { font_size: 10 } }
                                }
                                shortcut_schedule = <QuickAction> {
                                    text: "H  Horários"
                                    draw_bg: { color: #xe7f5ef border_radius: 12.0 border_size: 0.0 }
                                    draw_text: { color: #x087f72 color_focus: #x087f72 color_hover: #x087f72 color_down: #x087f72 text_style: { font_size: 10 } }
                                }
                                shortcut_notices = <QuickAction> {
                                    text: "A  Avisos"
                                    draw_bg: { color: #xfaf0d9 border_radius: 12.0 border_size: 0.0 }
                                    draw_text: { color: #x815b0c color_focus: #x815b0c color_hover: #x815b0c color_down: #x815b0c text_style: { font_size: 10 } }
                                }
                            }
                        }

                        <Label> {
                            text: "DADOS DE DEMONSTRAÇÃO · CONECTE O SUAP PARA ATUALIZAR"
                            draw_text: { color: #x718096 text_style: { font_size: 9 } }
                        }
                    }

                    grades_page = <ScrollYView> {
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 8
                        padding: 16
                        <Label> {
                            text: "Boletim"
                            draw_text: { color: #x142f4f text_style: { font_size: 18 } }
                        }
                        <DemoBadge> {}
                        <SurfaceCard> {
                            <Label> { text: "PERÍODO LETIVO" draw_text: { color: #x5d6b7a text_style: { font_size: 10 } } }
                            <Label> { text: "Boletim atual" draw_text: { color: #x142f4f text_style: { font_size: 16 } } }
                            <Label> { text: "Média geral" draw_text: { color: #x5d6b7a text_style: { font_size: 11 } } }
                            bulletin_average = <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 28 } } }
                        }
                        <Label> { text: "Disciplinas" draw_text: { color: #x142f4f text_style: { font_size: 16 } } }
                        <SurfaceCard> {
                            subject_1_name = <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 14 } } }
                            subject_1_summary = <Label> { text: "Prévia de demonstração" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            subject_2_name = <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 14 } } }
                            subject_2_summary = <Label> { text: "Prévia de demonstração" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            subject_3_name = <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 14 } } }
                            subject_3_summary = <Label> { text: "Prévia de demonstração" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                            <Label> { text: "Dados demonstrativos para validar a interface." draw_text: { color: #x718096 text_style: { font_size: 10 } } }
                    }

                    schedule_page = <ScrollYView> {
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 8
                        padding: 16
                        <Label> { text: "Horários" draw_text: { color: #x142f4f text_style: { font_size: 18 } } }
                        <DemoBadge> {}
                        <Label> { text: "Hoje  ·  Sexta-feira" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        <SurfaceCard> {
                            <Label> { text: "08:00 — 09:30" draw_text: { color: #x087f72 text_style: { font_size: 11 } } }
                            <Label> { text: "Programação I" draw_text: { color: #x142f4f text_style: { font_size: 15 } } }
                            <Label> { text: "Laboratório 02" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            <Label> { text: "09:40 — 11:10" draw_text: { color: #x087f72 text_style: { font_size: 11 } } }
                            <Label> { text: "Matemática" draw_text: { color: #x142f4f text_style: { font_size: 15 } } }
                            <Label> { text: "Sala 04" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            <Label> { text: "11:20 — 12:50" draw_text: { color: #x087f72 text_style: { font_size: 11 } } }
                            <Label> { text: "Física" draw_text: { color: #x142f4f text_style: { font_size: 15 } } }
                            <Label> { text: "Sala 08" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                        <Label> { text: "Dados demonstrativos para validar a interface." draw_text: { color: #x718096 text_style: { font_size: 10 } } }
                    }

                    notices_page = <ScrollYView> {
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 8
                        padding: 16
                        <Label> { text: "Avisos" draw_text: { color: #x142f4f text_style: { font_size: 18 } } }
                        <DemoBadge> {}
                        <Label> { text: "Comunicados recentes" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        <SurfaceCard> {
                            <Label> { text: "ACADÊMICO  ·  HOJE" draw_text: { color: #x087f72 text_style: { font_size: 10 } } }
                            <Label> { text: "Calendário de avaliações" draw_text: { color: #x142f4f text_style: { font_size: 16 } } }
                            <Label> { text: "Consulte as próximas datas no portal." draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            <Label> { text: "CAMPUS  ·  ONTEM" draw_text: { color: #x087f72 text_style: { font_size: 10 } } }
                            <Label> { text: "Funcionamento da biblioteca" draw_text: { color: #x142f4f text_style: { font_size: 16 } } }
                            <Label> { text: "Veja o horário da biblioteca." draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                        <Label> { text: "Dados demonstrativos para validar a interface." draw_text: { color: #x718096 text_style: { font_size: 10 } } }
                    }

                    profile_page = <ScrollYView> {
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 8
                        padding: 12

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            spacing: 10
                            align: { y: 0.5 }
                            <RoundedView> {
                                width: 48
                                height: 48
                                align: { x: 0.5, y: 0.5 }
                                draw_bg: { color: #xeaf2f7 border_radius: 24.0 border_size: 1.0 border_color: #xd8e4ec }
                                <Label> {
                                    text: "AL"
                                    draw_text: { color: #x005b96 text_style: { font_size: 14 } }
                                }
                            }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 2
                                <Label> {
                                    text: "PERFIL ACADÊMICO"
                                    draw_text: { color: #x087f72 text_style: { font_size: 9 } }
                                }
                                profile_name = <Label> {
                                    text: "Aluno IFAL"
                                    draw_text: { color: #x142f4f text_style: { font_size: 17 } }
                                }
                                profile_subtitle = <Label> {
                                    text: "Seus dados e preferências do SUAP"
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                                }
                            }
                            profile_privacy_button = <QuickAction> {
                                text: "Ocultar"
                                width: 64
                                height: 48
                                draw_bg: { color: #xeaf2f7 border_radius: 12.0 border_size: 0.0 }
                                draw_text: { color: #x005b96 color_focus: #x005b96 color_hover: #x005b96 color_down: #x005b96 text_style: { font_size: 9 } }
                            }
                        }

                        <SurfaceCard> {
                            padding: 10
                            spacing: 8
                            draw_bg: { color: #xeaf2f7 border_radius: 14.0 border_size: 1.0 border_color: #xd8e4ec }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 8
                                align: { y: 0.5 }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 2
                                    <Label> {
                                        text: "Conta SUAP"
                                        draw_text: { color: #x142f4f text_style: { font_size: 12 } }
                                    }
                                    profile_account_status = <Label> {
                                        text: "Não conectada"
                                        draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                                    }
                                }
                                profile_login_button = <PrimaryAction> {
                                    text: "Entrar"
                                    width: 78
                                    height: 44
                                }
                            }
                            profile_privacy_status = <Label> {
                                text: "Dados pessoais protegidos neste dispositivo"
                                draw_text: { color: #x5d6b7a text_style: { font_size: 9 } }
                            }
                        }

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 5
                            <Label> {
                                text: "Informações Acadêmicas"
                                draw_text: { color: #x142f4f text_style: { font_size: 14 } }
                            }
                            <SurfaceCard> {
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 1
                                    <Label> { text: "NOME COMPLETO" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                    profile_full_name = <Label> { text: "Entre no SUAP para carregar seus dados" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 1
                                    <Label> { text: "MATRÍCULA" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                    profile_registration = <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 1
                                    <Label> { text: "E-MAIL PESSOAL" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                    <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 1
                                    <Label> { text: "ANO / SEMESTRE DE INGRESSO" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                    <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 1
                                    <Label> { text: "CURSO" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                    <Label> { text: "Disponível após integração do perfil" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                }
                            }
                        }

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 5
                            <Label> {
                                text: "Aparência & Notificações"
                                draw_text: { color: #x142f4f text_style: { font_size: 14 } }
                            }
                            <SurfaceCard> {
                                <Label> { text: "Temas e fontes" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                <Label> { text: "Preferências do app antigo ainda serão migradas" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                <Label> { text: "Lembrete de almoço" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                <Label> { text: "Preferência ainda será migrada" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                <Label> { text: "Avisos do SUAP e lembretes de aulas" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                <Label> { text: "Configuração ainda será migrada" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                <Label> { text: "Alterações de notas" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                <Label> { text: "Configuração ainda será migrada" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                            }
                        }

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 5
                            <Label> {
                                text: "Contas Institucionais"
                                draw_text: { color: #x142f4f text_style: { font_size: 14 } }
                            }
                            <SurfaceCard> {
                                <Label> { text: "SUAP" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                profile_suap_credentials = <Label> { text: "Entre para conectar sua conta" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                            }
                            <SurfaceCard> {
                                <Label> { text: "SIGAA" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                <Label> { text: "Conexão ainda não migrada" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                            }
                        }

                        <View> {
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 5
                            <Label> {
                                text: "Sobre o Aplicativo"
                                draw_text: { color: #x142f4f text_style: { font_size: 14 } }
                            }
                            <SurfaceCard> {
                                <Label> { text: "Logs de diagnóstico" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                <Label> { text: "Documentos/SUAP · sem senhas ou notas" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                <Label> { text: "Prévia Makepad · interface em migração" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                            }
                        }

                        <Label> {
                            text: "As informações acadêmicas aparecem após conectar sua conta."
                            draw_text: { color: #x718096 text_style: { font_size: 9 } }
                        }
                    }

                    <View> {
                        width: Fill
                        height: Fit
                            padding: 6
                        <RoundedView> {
                            width: Fill
                            height: Fit
                            flow: Right
                            spacing: 4
                            padding: 4
                            draw_bg: { color: #xffffff border_radius: 24.0 }
                            tab_home = <Button> {
                                text: "• Painel"
                                width: Fill
                                height: 48
                                draw_bg: { color: #xeaf2f7 border_radius: 18.0 border_size: 0.0 }
                                draw_text: {
                                    color: #x142f4f
                                    color_focus: #x142f4f
                                    color_hover: #x142f4f
                                    color_down: #x142f4f
                                    text_style: { font_size: 10 }
                                }
                            }
                            tab_grades = <Button> {
                                text: "Boletim"
                                width: Fill
                                height: 48
                                draw_bg: { color: #xffffff border_radius: 18.0 border_size: 0.0 }
                                draw_text: {
                                    color: #x5d6b7a
                                    color_focus: #x5d6b7a
                                    color_hover: #x5d6b7a
                                    color_down: #x5d6b7a
                                    text_style: { font_size: 10 }
                                }
                            }
                            tab_schedule = <Button> {
                                text: "Horários"
                                width: Fill
                                height: 48
                                draw_bg: { color: #xffffff border_radius: 18.0 border_size: 0.0 }
                                draw_text: {
                                    color: #x5d6b7a
                                    color_focus: #x5d6b7a
                                    color_hover: #x5d6b7a
                                    color_down: #x5d6b7a
                                    text_style: { font_size: 10 }
                                }
                            }
                            tab_notices = <Button> {
                                text: "Avisos"
                                width: Fill
                                height: 48
                                draw_bg: { color: #xffffff border_radius: 18.0 border_size: 0.0 }
                                draw_text: {
                                    color: #x5d6b7a
                                    color_focus: #x5d6b7a
                                    color_hover: #x5d6b7a
                                    color_down: #x5d6b7a
                                    text_style: { font_size: 10 }
                                }
                            }
                            tab_profile = <Button> {
                                text: "Perfil"
                                width: Fill
                                height: 48
                                draw_bg: { color: #xffffff border_radius: 18.0 border_size: 0.0 }
                                draw_text: {
                                    color: #x5d6b7a
                                    color_focus: #x5d6b7a
                                    color_hover: #x5d6b7a
                                    color_down: #x5d6b7a
                                    text_style: { font_size: 10 }
                                }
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
    #[rust]
    login_expanded: bool,
    #[rust]
    profile_censored: bool,
    #[rust]
    profile_authenticated: bool,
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
    fn refresh_profile(&mut self, cx: &mut Cx) {
        self.ui.widget(id!(profile_account_status)).set_text(
            cx,
            if self.profile_authenticated { "Conectada ao SUAP" } else { "Não conectada" },
        );
        self.ui.widget(id!(profile_subtitle)).set_text(
            cx,
            if self.profile_authenticated {
                "Conta conectada ao SUAP"
            } else {
                "Seus dados e preferências do SUAP"
            },
        );
        self.ui.widget(id!(profile_full_name)).set_text(
            cx,
            if self.profile_authenticated {
                "Nome ainda não disponível no protótipo"
            } else {
                "Entre no SUAP para carregar seus dados"
            },
        );
        self.ui.widget(id!(profile_registration)).set_text(
            cx,
            if !self.profile_authenticated {
                "—"
            } else if self.profile_censored {
                "••••••••"
            } else {
                &self.login_username
            },
        );
        self.ui.widget(id!(profile_privacy_button)).set_text(
            cx,
            if !self.profile_authenticated {
                "Privacidade"
            } else if self.profile_censored {
                "Mostrar"
            } else {
                "Ocultar"
            },
        );
        self.ui.widget(id!(profile_privacy_status)).set_text(
            cx,
            if !self.profile_authenticated && self.profile_censored {
                "Perfil protegido até conectar o SUAP"
            } else if !self.profile_authenticated {
                "Prévia aberta; nenhum dado pessoal carregado"
            } else if self.profile_censored {
                "Dados pessoais protegidos neste dispositivo"
            } else {
                "A matrícula está visível nesta tela"
            },
        );
        self.ui.widget(id!(profile_suap_credentials)).set_text(
            cx,
            if self.profile_authenticated {
                "Sessão ativa nesta execução"
            } else {
                "Entre para conectar sua conta"
            },
        );
        self.ui
            .widget(id!(profile_login_button))
            .set_visible(cx, !self.profile_authenticated);
    }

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
                    self.ui
                        .widget(id!(verification_button))
                        .set_visible(cx, true);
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
                self.profile_authenticated = true;
                self.refresh_profile(cx);
                self.ui
                    .widget(id!(verification_button))
                    .set_visible(cx, false);
                self.request_bulletin(cx);
            }
            Err(error) => {
                self.login_flow = None;
                self.set_login_status(cx, error.user_message());
                self.ui
                    .widget(id!(verification_button))
                    .set_visible(cx, true);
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
        self.ui
            .widget(id!(subject_count))
            .set_text(cx, &subjects.len().to_string());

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
                        4 => self.ui.widget(id!(profile_page)),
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
            .set_visible(cx, true);
        self.profile_censored = true;
        self.refresh_profile(cx);
        cx.redraw_all();
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(id!(connect_account_button)).clicked(actions) {
            self.login_expanded = !self.login_expanded;
            self.ui
                .widget(id!(login_form))
                .set_visible(cx, self.login_expanded);
            self.ui.button(id!(connect_account_button)).set_text(
                cx,
                if self.login_expanded {
                    "Fechar"
                } else {
                    "Entrar"
                },
            );
        }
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
        let profile_login_clicked = self.ui.button(id!(profile_login_button)).clicked(actions);
        if self.ui.button(id!(profile_privacy_button)).clicked(actions) {
            self.profile_censored = !self.profile_censored;
            self.refresh_profile(cx);
        }
        if profile_login_clicked {
            self.login_expanded = true;
            self.ui.widget(id!(login_form)).set_visible(cx, true);
            self.ui.button(id!(connect_account_button)).set_text(cx, "Fechar");
        }

        let selected = if self.ui.button(id!(tab_home)).clicked(actions) {
            Some(0)
        } else if self.ui.button(id!(tab_grades)).clicked(actions) {
            Some(1)
        } else if self.ui.button(id!(tab_schedule)).clicked(actions) {
            Some(2)
        } else if self.ui.button(id!(tab_notices)).clicked(actions) {
            Some(3)
        } else if self.ui.button(id!(tab_profile)).clicked(actions) {
            Some(4)
        } else if profile_login_clicked {
            Some(0)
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
            self.ui
                .widget(id!(profile_page))
                .set_visible(cx, selected == 4);
            self.ui.widget(id!(tab_home)).set_text(cx, if selected == 0 { "• Painel" } else { "Painel" });
            self.ui.widget(id!(tab_grades)).set_text(cx, if selected == 1 { "• Boletim" } else { "Boletim" });
            self.ui.widget(id!(tab_schedule)).set_text(cx, if selected == 2 { "• Horários" } else { "Horários" });
            self.ui.widget(id!(tab_notices)).set_text(cx, if selected == 3 { "• Avisos" } else { "Avisos" });
            self.ui.widget(id!(tab_profile)).set_text(cx, if selected == 4 { "• Perfil" } else { "Perfil" });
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
