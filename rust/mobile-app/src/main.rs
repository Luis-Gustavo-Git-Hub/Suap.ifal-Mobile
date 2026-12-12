use makepad_widgets::event::{ScrollEvent, TouchState};
use makepad_widgets::makepad_platform::event::{
    HttpMethod, HttpRequest, NetworkResponse, NetworkResponseItem,
};
use makepad_widgets::makepad_platform::{HttpResponse, LiveId};
use makepad_widgets::*;
use std::cell::Cell;
use suap_integrations::auth::{AuthMethod, AuthPage, AuthRequest, LoginFlow};
use suap_integrations::student_profile::StudentProfile;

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
                                    text: "Perfil"
                                    width: 72
                                    height: 48
                                }
                            }
                            login_form = <View> {
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 9
                                <Label> {
                                    text: "Salve suas credenciais no Perfil. A conexão começa quando você rolar a tela para baixo."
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
                                    profile_email = <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 1
                                    <Label> { text: "ANO / SEMESTRE DE INGRESSO" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                    profile_ingress = <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 1
                                    <Label> { text: "CURSO" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                    profile_course = <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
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
                                profile_suap_credentials = <Label> { text: "Credenciais ainda não salvas" draw_text: { color: #x5d6b7a text_style: { font_size: 9 } } }
                                profile_username_input = <LoginInput> {
                                    empty_text: "Matrícula"
                                }
                                profile_password_input = <LoginInput> {
                                    empty_text: "Senha do SUAP"
                                }
                                profile_save_credentials_button = <PrimaryAction> {
                                    text: "Salvar credenciais"
                                }
                                profile_official_login_button = <QuickAction> {
                                    text: "Continuar no site oficial"
                                }
                                profile_credentials_status = <Label> {
                                    text: "Salvar apenas guarda os dados com proteção do Android. Role para baixo para conectar."
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 9 } }
                                }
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
const SUAP_CREDENTIAL_SAVE_REQUEST_ID: u64 = 0x5355_4150_0004;
const SUAP_CREDENTIAL_STATUS_REQUEST_ID: u64 = 0x5355_4150_0005;
const SUAP_CREDENTIAL_LOAD_REQUEST_ID: u64 = 0x5355_4150_0006;
const SUAP_PROFILE_REQUEST_ID: u64 = 0x5355_4150_0007;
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
    profile_censored: bool,
    #[rust]
    profile_authenticated: bool,
    #[rust]
    credentials_saved: bool,
    #[rust]
    credential_status_pending: bool,
    #[rust]
    credential_save_pending: bool,
    #[rust]
    credential_load_pending: bool,
    #[rust]
    profile_request_pending: bool,
    #[rust]
    profile_scroll_pending: bool,
    #[rust]
    profile_credential_hint_shown: bool,
    #[rust]
    student_profile: Option<StudentProfile>,
    #[rust]
    profile_login_trigger: ProfileLoginTrigger,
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

#[derive(Default)]
struct ProfileLoginTrigger {
    requested_this_visit: bool,
    downward_distance: f64,
}

impl ProfileLoginTrigger {
    fn on_scroll(&mut self, active_profile: bool, delta_y: f64, credentials_saved: bool) -> bool {
        if !active_profile || !credentials_saved || self.requested_this_visit {
            return false;
        }
        if delta_y <= 0.0 {
            self.downward_distance = 0.0;
            return false;
        }
        self.downward_distance += delta_y;
        if self.downward_distance >= 24.0 {
            self.requested_this_visit = true;
            true
        } else {
            false
        }
    }

    fn begin_profile_visit(&mut self) {
        self.requested_this_visit = false;
        self.downward_distance = 0.0;
    }
}

impl App {
    fn refresh_profile(&mut self, cx: &mut Cx) {
        let profile = self.student_profile.as_ref();
        self.ui.widget(id!(profile_account_status)).set_text(
            cx,
            if self.profile_authenticated {
                "Conectada ao SUAP"
            } else if self.credentials_saved {
                "Credenciais salvas neste dispositivo"
            } else {
                "Credenciais não configuradas"
            },
        );
        self.ui.widget(id!(profile_subtitle)).set_text(
            cx,
            if self.profile_authenticated {
                "Conta conectada ao SUAP"
            } else if self.credentials_saved {
                "Role para baixo para consultar o SUAP"
            } else {
                "Configure sua conta para carregar seus dados"
            },
        );
        let full_name = profile
            .map(|value| value.full_name.as_str())
            .filter(|value| !value.is_empty())
            .unwrap_or("Ainda não carregado do SUAP");
        self.ui.widget(id!(profile_name)).set_text(cx, full_name);
        self.ui
            .widget(id!(profile_full_name))
            .set_text(cx, full_name);
        self.ui.widget(id!(profile_registration)).set_text(
            cx,
            profile
                .map(|value| {
                    if self.profile_censored {
                        "••••••••"
                    } else {
                        value.registration.as_str()
                    }
                })
                .unwrap_or("—"),
        );
        let email = profile
            .map(|value| value.email.as_str())
            .filter(|value| !value.is_empty())
            .unwrap_or("—");
        let ingress = profile
            .map(|value| value.ingress.as_str())
            .filter(|value| !value.is_empty())
            .unwrap_or("—");
        let course = profile
            .map(|value| value.course.as_str())
            .filter(|value| !value.is_empty())
            .unwrap_or("—");
        self.ui.widget(id!(profile_email)).set_text(cx, email);
        self.ui.widget(id!(profile_ingress)).set_text(cx, ingress);
        self.ui.widget(id!(profile_course)).set_text(cx, course);
        self.ui.widget(id!(profile_privacy_button)).set_text(
            cx,
            if profile.is_none() {
                "Dados"
            } else if self.profile_censored {
                "Mostrar"
            } else {
                "Ocultar"
            },
        );
        self.ui.widget(id!(profile_privacy_status)).set_text(
            cx,
            if profile.is_none() {
                if self.profile_censored {
                    "Perfil protegido até carregar os dados do SUAP"
                } else {
                    "Prévia aberta; nenhum dado pessoal carregado"
                }
            } else if self.profile_censored {
                "Dados pessoais protegidos neste dispositivo"
            } else {
                "A matrícula está visível nesta tela"
            },
        );
        self.ui.widget(id!(profile_suap_credentials)).set_text(
            cx,
            if self.profile_authenticated {
                "Sessão SUAP ativa nesta execução"
            } else if self.credentials_saved {
                "Credenciais criptografadas e prontas para uso"
            } else {
                "Credenciais ainda não salvas"
            },
        );
    }

    fn set_profile_status(&mut self, cx: &mut Cx, message: &str) {
        self.ui
            .widget(id!(profile_credentials_status))
            .set_text(cx, message);
    }

    fn request_credential_status(&mut self, cx: &mut Cx) {
        self.credential_status_pending = true;
        let request = HttpRequest::new(
            "suap-native://credentials/status".to_owned(),
            HttpMethod::GET,
        );
        cx.http_request(LiveId(SUAP_CREDENTIAL_STATUS_REQUEST_ID), request);
    }

    fn save_credentials(&mut self, cx: &mut Cx) {
        self.profile_scroll_pending = false;
        let username = self.login_username.trim().to_owned();
        if username.is_empty() || !username.chars().all(|character| character.is_ascii_digit()) {
            self.set_profile_status(cx, "Informe uma matrícula numérica.");
            return;
        }
        if self.login_password.is_empty() || self.login_password.contains('\0') {
            self.set_profile_status(cx, "Informe uma senha válida do SUAP.");
            return;
        }
        if self.credential_save_pending {
            return;
        }

        let mut body = username.as_bytes().to_vec();
        body.push(0);
        body.extend_from_slice(self.login_password.as_bytes());
        let mut request = HttpRequest::new(
            "suap-native://credentials/save".to_owned(),
            HttpMethod::POST,
        );
        request.set_body(body);
        self.credential_save_pending = true;
        self.set_profile_status(cx, "Salvando com proteção do Android…");
        cx.http_request(LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID), request);
    }

    fn request_saved_credentials(&mut self, cx: &mut Cx) {
        if self.credential_load_pending {
            return;
        }
        self.credential_load_pending = true;
        self.set_profile_status(cx, "Lendo as credenciais protegidas…");
        let request =
            HttpRequest::new("suap-native://credentials/load".to_owned(), HttpMethod::GET);
        cx.http_request(LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID), request);
    }

    fn begin_saved_login(&mut self, cx: &mut Cx, username: String, password: String) {
        if username.is_empty() || !username.chars().all(|character| character.is_ascii_digit()) {
            self.set_profile_status(cx, "A matrícula salva é inválida. Atualize as credenciais.");
            return;
        }
        self.login_username = username.trim().to_owned();
        self.login_password.clear();
        match LoginFlow::begin(self.login_username.clone(), password) {
            Ok((flow, request)) => {
                self.login_flow = Some(flow);
                self.profile_authenticated = false;
                self.profile_request_pending = false;
                self.set_profile_status(cx, "Conectando ao SUAP…");
                self.send_auth_request(cx, request);
            }
            Err(error) => self.set_profile_status(cx, error.user_message()),
        }
    }

    fn request_profile_data(&mut self, cx: &mut Cx) {
        if self.login_username.is_empty() || self.profile_request_pending {
            return;
        }
        self.profile_request_pending = true;
        self.set_profile_status(cx, "Sessão confirmada. Carregando seu perfil…");
        let mut request = HttpRequest::new(
            format!("{SUAP_ORIGIN}/edu/aluno/{}/", self.login_username),
            HttpMethod::GET,
        );
        request.set_header("X-SUAP-Request".to_owned(), "1".to_owned());
        request.set_header(
            "User-Agent".to_owned(),
            "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36".to_owned(),
        );
        cx.http_request(LiveId(SUAP_PROFILE_REQUEST_ID), request);
    }

    fn handle_profile_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.profile_request_pending = false;
        if !(200..300).contains(&response.status_code) {
            self.set_profile_status(
                cx,
                "O SUAP não carregou o perfil. Seus dados anteriores foram mantidos.",
            );
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.profile_authenticated = false;
            self.refresh_profile(cx);
            self.set_profile_status(
                cx,
                "Sua sessão expirou. Salve novamente ou entre no SUAP oficial.",
            );
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        match suap_integrations::student_profile::parse_student_profile(&html) {
            Ok(profile) => {
                let profile_registration = profile
                    .registration
                    .chars()
                    .filter(char::is_ascii_digit)
                    .collect::<String>();
                let login_registration = self
                    .login_username
                    .chars()
                    .filter(char::is_ascii_digit)
                    .collect::<String>();
                if profile_registration != login_registration {
                    self.set_profile_status(
                        cx,
                        "O perfil recebido não corresponde à matrícula conectada.",
                    );
                    return;
                }
                self.student_profile = Some(profile);
                self.profile_authenticated = true;
                self.refresh_profile(cx);
                self.set_profile_status(cx, "Perfil carregado do SUAP.");
            }
            Err(_) => self.set_profile_status(
                cx,
                "O formato do perfil mudou. Os dados anteriores foram mantidos.",
            ),
        }
    }

    fn handle_credential_response(
        &mut self,
        cx: &mut Cx,
        request_id: LiveId,
        response: &HttpResponse,
    ) {
        if request_id == LiveId(SUAP_CREDENTIAL_STATUS_REQUEST_ID) {
            self.credential_status_pending = false;
            self.credentials_saved = response.status_code == 200;
            if self.credentials_saved {
                self.login_username = response
                    .get_string_body()
                    .unwrap_or_default()
                    .trim()
                    .to_owned();
                if self.login_username.is_empty()
                    || !self
                        .login_username
                        .chars()
                        .all(|character| character.is_ascii_digit())
                {
                    self.credentials_saved = false;
                    self.login_username.clear();
                }
            }
            self.refresh_profile(cx);
            if self.credentials_saved {
                self.set_profile_status(
                    cx,
                    "Credenciais prontas. Role para conectar; para alterá-las, preencha os campos e salve novamente.",
                );
            } else if response.status_code != 404 {
                self.set_profile_status(
                    cx,
                    "Não foi possível ler o armazenamento seguro do Android.",
                );
            } else if self.profile_scroll_pending {
                self.set_profile_status(cx, "Salve suas credenciais para conectar ao SUAP.");
            }
            self.start_pending_profile_login(cx);
        } else if request_id == LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID) {
            self.credential_save_pending = false;
            self.profile_scroll_pending = false;
            if response.status_code == 200 {
                self.credentials_saved = true;
                self.login_username = self.login_username.trim().to_owned();
                self.login_password.clear();
                self.ui
                    .text_input(id!(profile_password_input))
                    .restore_state(cx, Default::default());
                self.refresh_profile(cx);
                self.set_profile_status(
                    cx,
                    "Credenciais salvas com segurança. Role para baixo para conectar ao SUAP.",
                );
            } else {
                self.profile_scroll_pending = false;
                self.login_password.clear();
                self.ui
                    .text_input(id!(profile_password_input))
                    .restore_state(cx, Default::default());
                self.set_profile_status(
                    cx,
                    "Não foi possível salvar as credenciais com segurança.",
                );
            }
        } else if request_id == LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID) {
            self.credential_load_pending = false;
            if response.status_code != 200 {
                self.set_profile_status(
                    cx,
                    "Não foi possível ler as credenciais salvas. Confira o armazenamento seguro.",
                );
                return;
            }
            let payload = response.get_string_body().unwrap_or_default();
            let Some((username, password)) = payload.split_once('\0') else {
                self.set_profile_status(
                    cx,
                    "As credenciais salvas estão inválidas. Salve-as novamente.",
                );
                return;
            };
            self.begin_saved_login(cx, username.to_owned(), password.to_owned());
        }
    }

    fn handle_credential_request_error(&mut self, cx: &mut Cx, request_id: LiveId) {
        if request_id == LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID) {
            self.credential_save_pending = false;
            self.profile_scroll_pending = false;
            self.login_password.clear();
            self.ui
                .text_input(id!(profile_password_input))
                .restore_state(cx, Default::default());
            self.set_profile_status(cx, "Não foi possível salvar as credenciais com segurança.");
        } else if request_id == LiveId(SUAP_CREDENTIAL_STATUS_REQUEST_ID) {
            self.credential_status_pending = false;
            self.profile_scroll_pending = false;
            self.set_profile_status(cx, "O armazenamento seguro do Android está indisponível.");
        } else if request_id == LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID) {
            self.credential_load_pending = false;
            self.set_profile_status(cx, "Não foi possível ler as credenciais salvas.");
        }
    }

    fn trigger_profile_login_on_scroll(&mut self, cx: &mut Cx, delta_y: f64) {
        if self.credential_save_pending {
            return;
        }
        if !self.credentials_saved {
            if self.credential_status_pending || self.credential_save_pending {
                self.profile_scroll_pending = true;
            } else if !self.profile_credential_hint_shown {
                self.profile_credential_hint_shown = true;
                self.set_profile_status(cx, "Salve suas credenciais para conectar ao SUAP.");
            }
            return;
        }
        if self.profile_authenticated || self.credential_load_pending || self.login_flow.is_some() {
            return;
        }
        if self
            .profile_login_trigger
            .on_scroll(true, delta_y, self.credentials_saved)
        {
            self.request_saved_credentials(cx);
        }
    }

    fn start_pending_profile_login(&mut self, cx: &mut Cx) {
        if !self.profile_scroll_pending {
            return;
        }
        self.profile_scroll_pending = false;
        if self.active_page == 4
            && !self.profile_authenticated
            && self
                .profile_login_trigger
                .on_scroll(true, 24.0, self.credentials_saved)
        {
            self.request_saved_credentials(cx);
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
        let request = HttpRequest::new("suap-native://open-login".to_owned(), HttpMethod::GET);
        cx.http_request(LiveId(SUAP_WEBVIEW_REQUEST_ID), request);
    }

    fn request_bulletin(&mut self, cx: &mut Cx) {
        if self.login_username.is_empty() {
            return;
        }
        let url = format!(
            "{SUAP_ORIGIN}/edu/aluno/{}/?tab=boletim",
            self.login_username
        );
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
                } else if request_id == LiveId(SUAP_PROFILE_REQUEST_ID) {
                    self.handle_profile_response(cx, response);
                } else if request_id == LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID)
                    || request_id == LiveId(SUAP_CREDENTIAL_STATUS_REQUEST_ID)
                    || request_id == LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID)
                {
                    self.handle_credential_response(cx, request_id, response);
                } else if request_id == LiveId(SUAP_WEBVIEW_REQUEST_ID) {
                    if response.status_code == 200 {
                        if self.login_username.is_empty() {
                            self.set_profile_status(
                                cx,
                                "Informe sua matrícula no Perfil para carregar os dados.",
                            );
                        } else {
                            self.profile_authenticated = true;
                            self.refresh_profile(cx);
                            self.request_profile_data(cx);
                            self.request_bulletin(cx);
                        }
                    } else {
                        self.set_profile_status(cx, "A autenticação oficial foi cancelada.");
                    }
                }
            }
            NetworkResponse::HttpRequestError(_) => {
                if request_id == LiveId(SUAP_AUTH_REQUEST_ID) {
                    self.login_flow = None;
                    self.set_profile_status(
                        cx,
                        "Não foi possível conectar ao SUAP. Verifique a internet.",
                    );
                    self.ui
                        .widget(id!(profile_official_login_button))
                        .set_visible(cx, true);
                } else if request_id == LiveId(SUAP_PROFILE_REQUEST_ID) {
                    self.profile_request_pending = false;
                    self.set_profile_status(
                        cx,
                        "Perfil indisponível. Os dados anteriores foram mantidos.",
                    );
                } else if request_id == LiveId(SUAP_BULLETIN_REQUEST_ID) {
                    self.set_profile_status(
                        cx,
                        "Boletim indisponível. O perfil carregado permanece na tela.",
                    );
                } else if request_id == LiveId(SUAP_WEBVIEW_REQUEST_ID) {
                    self.set_profile_status(cx, "Não foi possível abrir a autenticação oficial.");
                } else if request_id == LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID)
                    || request_id == LiveId(SUAP_CREDENTIAL_STATUS_REQUEST_ID)
                    || request_id == LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID)
                {
                    self.handle_credential_request_error(cx, request_id);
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
                self.request_profile_data(cx);
                self.request_bulletin(cx);
            }
            Err(error) => {
                self.login_flow = None;
                self.set_profile_status(cx, error.user_message());
                self.ui
                    .widget(id!(profile_official_login_button))
                    .set_visible(cx, true);
            }
        }
    }

    fn handle_bulletin_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        if !(200..300).contains(&response.status_code) {
            self.set_profile_status(cx, "O SUAP não conseguiu carregar o boletim.");
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.set_profile_status(
                cx,
                "Sua sessão expirou. Salve as credenciais e role para conectar novamente.",
            );
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        match suap_integrations::bulletin::parse_subjects(&html) {
            Ok(subjects) => {
                self.apply_subjects(cx, &subjects);
                self.ui.widget(id!(home_demo_badge)).set_visible(cx, false);
                self.set_profile_status(cx, "Dados acadêmicos atualizados do SUAP.");
            }
            Err(_) => self.set_profile_status(
                cx,
                "O formato do boletim mudou. Os dados exibidos foram mantidos.",
            ),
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
        self.ui.widget(id!(bulletin_average)).set_text(cx, &overall);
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
                                if self.active_page == 4 && delta_y > 0.0 {
                                    self.trigger_profile_login_on_scroll(cx, delta_y);
                                }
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
                                self.ui.handle_event(cx, &scroll_event, &mut Scope::empty());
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
        const DEMO_BULLETIN: &str =
            include_str!("../../crates/suap-integrations/tests/fixtures/boletim.html");

        if let Ok(subjects) = suap_integrations::bulletin::parse_subjects(DEMO_BULLETIN) {
            self.apply_subjects(cx, &subjects);
        }
        self.ui
            .text_input(id!(profile_password_input))
            .set_is_password(cx, true);
        self.ui
            .widget(id!(profile_official_login_button))
            .set_visible(cx, true);
        self.profile_censored = true;
        self.refresh_profile(cx);
        self.request_credential_status(cx);
        cx.redraw_all();
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let connect_account_clicked = self.ui.button(id!(connect_account_button)).clicked(actions);
        if let Some(username) = self
            .ui
            .text_input(id!(profile_username_input))
            .changed(actions)
        {
            self.login_username = username;
        }
        if let Some(password) = self
            .ui
            .text_input(id!(profile_password_input))
            .changed(actions)
        {
            self.login_password = password;
        }
        if self
            .ui
            .button(id!(profile_save_credentials_button))
            .clicked(actions)
        {
            self.save_credentials(cx);
        }
        if self
            .ui
            .button(id!(profile_official_login_button))
            .clicked(actions)
        {
            self.open_official_login(cx);
        }
        if self.ui.button(id!(profile_privacy_button)).clicked(actions) {
            self.profile_censored = !self.profile_censored;
            self.refresh_profile(cx);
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
        } else if connect_account_clicked {
            Some(4)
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
            if selected == 4 {
                self.profile_login_trigger.begin_profile_visit();
                self.profile_credential_hint_shown = false;
            } else {
                self.profile_scroll_pending = false;
            }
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
            self.ui.widget(id!(tab_home)).set_text(
                cx,
                if selected == 0 {
                    "• Painel"
                } else {
                    "Painel"
                },
            );
            self.ui.widget(id!(tab_grades)).set_text(
                cx,
                if selected == 1 {
                    "• Boletim"
                } else {
                    "Boletim"
                },
            );
            self.ui.widget(id!(tab_schedule)).set_text(
                cx,
                if selected == 2 {
                    "• Horários"
                } else {
                    "Horários"
                },
            );
            self.ui.widget(id!(tab_notices)).set_text(
                cx,
                if selected == 3 {
                    "• Avisos"
                } else {
                    "Avisos"
                },
            );
            self.ui.widget(id!(tab_profile)).set_text(
                cx,
                if selected == 4 {
                    "• Perfil"
                } else {
                    "Perfil"
                },
            );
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

#[cfg(test)]
mod profile_login_trigger_tests {
    use super::ProfileLoginTrigger;

    #[test]
    fn starts_only_on_downward_profile_scroll_after_credentials_are_saved() {
        let mut trigger = ProfileLoginTrigger::default();
        assert!(!trigger.on_scroll(true, -12.0, true));
        assert!(!trigger.on_scroll(true, 12.0, false));
        assert!(!trigger.on_scroll(true, 12.0, true));
        assert!(trigger.on_scroll(true, 12.0, true));
    }

    #[test]
    fn triggers_at_most_once_during_a_profile_visit() {
        let mut trigger = ProfileLoginTrigger::default();
        assert!(trigger.on_scroll(true, 1.0, true));
        assert!(!trigger.on_scroll(true, 40.0, true));
        trigger.begin_profile_visit();
        assert!(trigger.on_scroll(true, 1.0, true));
    }

    #[test]
    fn does_not_trigger_when_profile_is_not_active() {
        let mut trigger = ProfileLoginTrigger::default();
        assert!(!trigger.on_scroll(false, 1.0, true));
    }
}
