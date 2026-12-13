use makepad_widgets::event::{ScrollEvent, TouchState};
use makepad_widgets::makepad_platform::event::{
    HttpMethod, HttpRequest, NetworkResponse, NetworkResponseItem,
};
use makepad_widgets::makepad_platform::thread::{ToUIReceiver, ToUISender};
use makepad_widgets::makepad_platform::{HttpResponse, LiveId};
use makepad_widgets::*;
use std::cell::Cell;
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use suap_application::sync::SyncModule;
use suap_domain::{
    AcademicEvent, BulletinMetrics, DiaryEntry, EvaluationEntry, MealOption, Notice, NoticeDetail,
    ScheduleEntry, Subject, SubjectClassEntry, SubjectMaterial, TeacherContact,
};
use suap_integrations::academic_calendar::{academic_calendar_path, parse_academic_calendar};
use suap_integrations::auth::{AuthError, AuthMethod, AuthPage, AuthRequest, LoginFlow};
use suap_integrations::evaluations::parse_evaluations;
use suap_integrations::notices::{parse_notice_detail, parse_notices};
use suap_integrations::schedule::parse_schedule;
use suap_integrations::sigaa::{meal_confirmation_succeeded, parse_meal_options};
use suap_integrations::student_profile::StudentProfile;
use suap_storage::{CacheScope, SqliteSubjectStore};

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
        height: 52
        padding: { left: 14, right: 14, top: 10, bottom: 10 }
        draw_bg: {
            color: #xffffff
            color_focus: #xffffff
            color_empty: #xf1f5f8
            color_dither: 0.0
            border_radius: 12.0
            border_size: 1.0
            border_color_1: #xdce5eb
            border_color_2: #xdce5eb
            border_color_1_focus: #x005b96
            border_color_2_focus: #x005b96
            border_color_1_empty: #xdce5eb
            border_color_2_empty: #xdce5eb
        }
        draw_text: {
            color: #x142f4f
            color_empty: #x718096
            color_focus: #x142f4f
            color_empty_focus: #x718096
            text_style: { font_size: 14 }
        }
    }

    CredentialFieldLabel = <Label> {
        width: Fill
        height: Fit
        draw_text: { color: #x34495e text_style: { font_size: 11 } }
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
        draw_bg: { color: #xeaf2f7 border_radius: 12.0 border_size: 0.0 }
        draw_text: {
            color: #x142f4f
            color_focus: #x142f4f
            color_hover: #x142f4f
            color_down: #x142f4f
            text_style: { font_size: 10 }
        }
    }

    ClipboardAction = <Button> {
        width: 68
        height: 52
        draw_bg: { color: #xeaf2f7 border_radius: 12.0 border_size: 0.0 }
        draw_text: {
            color: #x005b96
            color_focus: #x005b96
            color_hover: #x005b96
            color_down: #x005b96
            text_style: { font_size: 11 }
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
                        bulletin_demo_badge = <DemoBadge> {}
                        <SurfaceCard> {
                            <Label> { text: "PERÍODO LETIVO" draw_text: { color: #x5d6b7a text_style: { font_size: 10 } } }
                            <Label> { text: "Boletim atual" draw_text: { color: #x142f4f text_style: { font_size: 16 } } }
                            <Label> { text: "Média geral" draw_text: { color: #x5d6b7a text_style: { font_size: 11 } } }
                            bulletin_average = <Label> { text: "—" draw_text: { color: #x142f4f text_style: { font_size: 28 } } }
                        }
                        <SurfaceCard> {
                            <Label> { text: "Resumo acadêmico" draw_text: { color: #x142f4f text_style: { font_size: 13 } } }
                            bulletin_statistics_summary = <Label> {
                                text: "As estatísticas aparecem quando o boletim for carregado."
                                draw_text: { color: #x5d6b7a text_style: { font_size: 11 } }
                            }
                        }
                        <SurfaceCard> {
                            <Label> { text: "Frequência e desempenho por etapa" draw_text: { color: #x142f4f text_style: { font_size: 13 } } }
                            bulletin_statistics_details = <Label> {
                                text: "As estatísticas detalhadas aparecem quando o boletim for carregado."
                                draw_text: { color: #x5d6b7a text_style: { font_size: 11 } }
                            }
                        }
                        bulletin_export_status = <Label> {
                            text: ""
                            draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                        }
                        bulletin_export_button = <QuickAction> {
                            text: "Exportar boletim em PDF"
                            width: Fill
                            height: 42
                        }
                        <Label> { text: "Disciplinas" draw_text: { color: #x142f4f text_style: { font_size: 16 } } }
                        <SurfaceCard> {
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                align: { y: 0.5 }
                                subject_1_name = <Label> { width: Fill text: "—" draw_text: { color: #x142f4f text_style: { font_size: 14 } } }
                                subject_1_favorite_button = <QuickAction> { width: 88 height: 48 text: "Favoritar" }
                            }
                            subject_1_summary = <Label> { text: "Prévia de demonstração" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                align: { y: 0.5 }
                                subject_2_name = <Label> { width: Fill text: "—" draw_text: { color: #x142f4f text_style: { font_size: 14 } } }
                                subject_2_favorite_button = <QuickAction> { width: 88 height: 48 text: "Favoritar" }
                            }
                            subject_2_summary = <Label> { text: "Prévia de demonstração" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                        <SurfaceCard> {
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                align: { y: 0.5 }
                                subject_3_name = <Label> { width: Fill text: "—" draw_text: { color: #x142f4f text_style: { font_size: 14 } } }
                                subject_3_favorite_button = <QuickAction> { width: 88 height: 48 text: "Favoritar" }
                            }
                            subject_3_summary = <Label> { text: "Prévia de demonstração" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        }
                        bulletin_remaining_subjects = <Label> {
                            width: Fill
                            text: ""
                            draw_text: { color: #x5d6b7a text_style: { font_size: 12 } }
                        }
                        <SurfaceCard> {
                            <Label> { text: "Aulas e materiais" draw_text: { color: #x142f4f text_style: { font_size: 13 } } }
                            subject_content_selection = <Label> {
                                text: "Escolha uma disciplina para ver o conteúdo."
                                draw_text: { color: #x5d6b7a text_style: { font_size: 11 } }
                            }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 8
                                subject_previous_button = <QuickAction> { text: "Anterior" width: 88 height: 44 }
                                subject_open_content_button = <PrimaryAction> { text: "Aulas e materiais" width: Fill height: 44 }
                                subject_next_button = <QuickAction> { text: "Próxima" width: 88 height: 44 }
                            }
                        }
                            <Label> { text: "Dados demonstrativos para validar a interface." draw_text: { color: #x718096 text_style: { font_size: 10 } } }
                    }

                    subject_materials_page = <ScrollYView> {
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 8
                        padding: 16
                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            align: { y: 0.5 }
                            subject_materials_back_button = <QuickAction> { text: "Voltar" width: 84 height: 40 }
                            subject_materials_refresh_button = <QuickAction> { text: "Atualizar" width: 92 height: 40 }
                        }
                        subject_materials_title = <Label> {
                            text: "Materiais da disciplina"
                            draw_text: { color: #x142f4f text_style: { font_size: 18 } }
                        }
                        subject_materials_status = <Label> {
                            text: "Os materiais carregados ficam disponíveis no cache local."
                            draw_text: { color: #x5d6b7a text_style: { font_size: 11 } }
                        }
                        <SurfaceCard> {
                            subject_materials_content = <Label> {
                                text: "Nenhum material salvo para esta disciplina."
                                draw_text: { color: #x142f4f text_style: { font_size: 12 } }
                            }
                        }
                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            spacing: 8
                            subject_material_previous_button = <QuickAction> { text: "Anterior" width: 88 height: 42 }
                            subject_material_next_button = <QuickAction> { text: "Próximo" width: 88 height: 42 }
                            subject_material_download_button = <PrimaryAction> { text: "Baixar arquivo" width: Fill height: 42 }
                        }
                        <SurfaceCard> {
                            subject_classes_content = <Label> {
                                text: "Nenhum registro de aula salvo para esta disciplina."
                                draw_text: { color: #x142f4f text_style: { font_size: 12 } }
                            }
                        }
                    }

                    schedule_page = <ScrollYView> {
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 8
                        padding: 16
                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            align: { y: 0.5 }
                            <Label> { text: "Horários" draw_text: { color: #x142f4f text_style: { font_size: 18 } } }
                            schedule_refresh_button = <QuickAction> { text: "Atualizar" width: 88 height: 40 }
                        }
                        schedule_demo_badge = <DemoBadge> {}
                        <Label> { text: "Hoje  ·  Sexta-feira" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        schedule_demo_content = <View> {
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 8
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
                        }
                        schedule_live_card = <SurfaceCard> {
                            visible: false
                            schedule_live_content = <Label> {
                                text: "Horários carregados do SUAP"
                                draw_text: { color: #x142f4f text_style: { font_size: 12 } }
                            }
                        }
                        <SurfaceCard> {
                            <Label> {
                                text: "Contatos docentes"
                                draw_text: { color: #x142f4f text_style: { font_size: 13 } }
                            }
                            <Label> {
                                text: "Salve ou edite localmente o e-mail de um docente."
                                draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                            }
                            teacher_contact_name_input = <LoginInput> { empty_text: "Nome do docente" }
                            teacher_contact_email_input = <LoginInput> { empty_text: "E-mail" }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 8
                                teacher_contact_save_button = <PrimaryAction> {
                                    text: "Salvar e-mail"
                                    width: Fill
                                    height: 44
                                }
                                teacher_contact_delete_button = <QuickAction> {
                                    text: "Remover"
                                    width: 88
                                    height: 44
                                }
                            }
                            teacher_contact_status = <Label> {
                                text: "Os contatos ficam salvos neste dispositivo."
                                draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                            }
                            teacher_contact_list = <Label> {
                                text: ""
                                draw_text: { color: #x142f4f text_style: { font_size: 11 } }
                            }
                        }
                        schedule_demo_footer = <Label> { text: "Dados demonstrativos para validar a interface." draw_text: { color: #x718096 text_style: { font_size: 10 } } }
                    }

                    notices_page = <ScrollYView> {
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 8
                        padding: 16
                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            align: { y: 0.5 }
                            <Label> { text: "Avisos" draw_text: { color: #x142f4f text_style: { font_size: 18 } } }
                            notices_refresh_button = <QuickAction> { text: "Atualizar" width: 88 height: 40 }
                        }
                        notices_demo_badge = <DemoBadge> {}
                        <Label> { text: "Comunicados recentes" draw_text: { color: #x5d6b7a text_style: { font_size: 12 } } }
                        notices_demo_content = <View> {
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 8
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
                        }
                        notices_live_card = <SurfaceCard> {
                            visible: false
                            notices_live_content = <Label> {
                                text: "Avisos carregados do SUAP"
                                draw_text: { color: #x142f4f text_style: { font_size: 12 } }
                            }
                        }
                        notices_open_first_button = <QuickAction> {
                            visible: false
                            text: "Abrir detalhes do aviso"
                            width: Fill
                            height: 40
                        }
                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            spacing: 8
                            notice_previous_button = <QuickAction> {
                                visible: false
                                text: "‹ Anterior"
                                width: Fill
                                height: 40
                            }
                            notice_next_button = <QuickAction> {
                                visible: false
                                text: "Próximo ›"
                                width: Fill
                                height: 40
                            }
                        }
                        notices_detail_card = <SurfaceCard> {
                            visible: false
                            notices_detail_heading = <Label> {
                                text: "Detalhe do aviso"
                                draw_text: { color: #x005b96 text_style: { font_size: 13 } }
                            }
                            notices_detail_content = <Label> {
                                text: ""
                                draw_text: { color: #x142f4f text_style: { font_size: 12 } }
                            }
                            notice_attachment_selection = <Label> {
                                text: ""
                                draw_text: { color: #x142f4f text_style: { font_size: 11 } }
                            }
                            <View> {
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 8
                                notice_attachment_previous_button = <QuickAction> {
                                    visible: false
                                    text: "‹"
                                    width: 44
                                    height: 40
                                }
                                notice_attachment_next_button = <QuickAction> {
                                    visible: false
                                    text: "›"
                                    width: 44
                                    height: 40
                                }
                                notice_attachment_download_button = <PrimaryAction> {
                                    visible: false
                                    text: "Baixar anexo"
                                    width: Fill
                                    height: 40
                                }
                            }
                            notice_attachment_status = <Label> {
                                text: ""
                                draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                            }
                        }
                        notices_demo_footer = <Label> { text: "Dados demonstrativos para validar a interface." draw_text: { color: #x718096 text_style: { font_size: 10 } } }
                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            align: { y: 0.5 }
                            <Label> { text: "Avaliações" draw_text: { color: #x142f4f text_style: { font_size: 16 } } }
                            evaluations_refresh_button = <QuickAction> { text: "Atualizar" width: 88 height: 40 }
                        }
                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            align: { y: 0.5 }
                            <Label> { text: "Calendário acadêmico" draw_text: { color: #x142f4f text_style: { font_size: 16 } } }
                            academic_calendar_refresh_button = <QuickAction> { text: "Atualizar" width: 88 height: 40 }
                        }
                        <View> {
                            width: Fill
                            height: Fit
                            flow: Right
                            spacing: 8
                            calendar_month_previous_button = <QuickAction> { text: "‹" width: 44 height: 40 }
                            calendar_month_title = <Label> {
                                text: "Calendário"
                                width: Fill
                                draw_text: { color: #x142f4f text_style: { font_size: 13 } }
                            }
                            calendar_month_next_button = <QuickAction> { text: "›" width: 44 height: 40 }
                        }
                        <SurfaceCard> {
                            calendar_month_content = <Label> {
                                text: "Seg  Ter  Qua  Qui  Sex  Sáb  Dom"
                                draw_text: { color: #x142f4f text_style: { font_size: 11 } }
                            }
                            <Label> {
                                text: "* dia com avaliação ou evento"
                                draw_text: { color: #x5d6b7a text_style: { font_size: 9 } }
                            }
                        }
                        <SurfaceCard> {
                            academic_agenda_live_content = <Label> {
                                text: "Nenhuma avaliação ou evento acadêmico disponível."
                                draw_text: { color: #x142f4f text_style: { font_size: 12 } }
                            }
                        }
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
                                padding: 14
                                spacing: 10
                                <Label> { text: "SUAP" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                profile_suap_credentials = <Label> { text: "Credenciais ainda não salvas" draw_text: { color: #x5d6b7a text_style: { font_size: 10 } } }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 4
                                    <CredentialFieldLabel> { text: "Matrícula" }
                                    <View> {
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        spacing: 8
                                        profile_username_input = <LoginInput> {
                                            width: Fill
                                            empty_text: "Digite sua matrícula"
                                        }
                                        profile_username_paste_button = <ClipboardAction> { text: "Colar" }
                                    }
                                }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 4
                                    <CredentialFieldLabel> { text: "Senha" }
                                    <View> {
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        spacing: 8
                                        profile_password_input = <LoginInput> {
                                            width: Fill
                                            empty_text: "Senha da conta SUAP"
                                        }
                                        profile_password_paste_button = <ClipboardAction> { text: "Colar" }
                                    }
                                }
                                <Label> {
                                    text: "Toque em Colar ou segure um campo para colar."
                                    draw_text: { color: #x718096 text_style: { font_size: 10 } }
                                }
                                profile_save_credentials_button = <PrimaryAction> {
                                    text: "Salvar credenciais"
                                }
                                profile_official_login_button = <QuickAction> {
                                    text: "Continuar no site oficial"
                                }
                                profile_credentials_status = <Label> {
                                    text: "Após salvar, o Android protege as credenciais. Ao rolar o Perfil, o app conecta ao SUAP."
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                                }
                            }
                            <SurfaceCard> {
                                padding: 14
                                spacing: 10
                                <Label> { text: "SIGAA" draw_text: { color: #x142f4f text_style: { font_size: 11 } } }
                                profile_sigaa_credentials = <Label> { text: "Credenciais ainda não salvas" draw_text: { color: #x5d6b7a text_style: { font_size: 10 } } }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 4
                                    <CredentialFieldLabel> { text: "Usuário ou CPF" }
                                    <View> {
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        spacing: 8
                                        profile_sigaa_username_input = <LoginInput> {
                                            width: Fill
                                            empty_text: "Digite seu usuário ou CPF"
                                        }
                                        profile_sigaa_username_paste_button = <ClipboardAction> { text: "Colar" }
                                    }
                                }
                                <View> {
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 4
                                    <CredentialFieldLabel> { text: "Senha" }
                                    <View> {
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        spacing: 8
                                        profile_sigaa_password_input = <LoginInput> {
                                            width: Fill
                                            empty_text: "Senha da conta SIGAA"
                                        }
                                        profile_sigaa_password_paste_button = <ClipboardAction> { text: "Colar" }
                                    }
                                }
                                <Label> {
                                    text: "Toque em Colar ou segure um campo para colar."
                                    draw_text: { color: #x718096 text_style: { font_size: 10 } }
                                }
                                profile_sigaa_save_button = <PrimaryAction> {
                                    text: "Salvar credenciais SIGAA"
                                }
                                profile_sigaa_credentials_status = <Label> {
                                    text: "Ao salvar, o Android protege as credenciais neste dispositivo."
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 10 } }
                                }
                                profile_sigaa_status = <Label> { text: "Sessão não conectada" draw_text: { color: #x5d6b7a text_style: { font_size: 10 } } }
                                profile_sigaa_login_button = <QuickAction> {
                                    text: "Entrar no SIGAA oficial"
                                }
                            }
                            <SurfaceCard> {
                                <Label> { text: "Refeitório" draw_text: { color: #x142f4f text_style: { font_size: 13 } } }
                                <Label> {
                                    text: "Carregue as datas do SIGAA, escolha os dias e confirme para enviar."
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 9 } }
                                }
                                sigaa_meal_status = <Label> {
                                    text: "As marcações ainda não foram carregadas."
                                    draw_text: { color: #x5d6b7a text_style: { font_size: 9 } }
                                }
                                sigaa_meals_load_button = <QuickAction> { text: "Carregar datas do refeitório" }
                                sigaa_meal_option_0 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_1 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_2 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_3 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_4 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_5 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_6 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_7 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_8 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_9 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_10 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_11 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_12 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_13 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_14 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_15 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_16 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_17 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_18 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_19 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_20 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_21 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_22 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_23 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_24 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_25 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_26 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_27 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_28 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_29 = <QuickAction> { visible: false text: "" }
                                sigaa_meal_option_30 = <QuickAction> { visible: false text: "" }
                                sigaa_meals_confirm_button = <PrimaryAction> {
                                    visible: false
                                    text: "Confirmar marcações no SIGAA"
                                }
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
const SUAP_SCHEDULE_REQUEST_ID: u64 = 0x5355_4150_0008;
const SUAP_NOTICES_REQUEST_ID: u64 = 0x5355_4150_0009;
const SUAP_STORAGE_PATH_REQUEST_ID: u64 = 0x5355_4150_000a;
const SUAP_EVALUATIONS_REQUEST_ID: u64 = 0x5355_4150_000b;
const SUAP_ACADEMIC_CALENDAR_REQUEST_ID: u64 = 0x5355_4150_000c;
const SUAP_NOTICE_DETAIL_REQUEST_ID: u64 = 0x5355_4150_000d;
const SUAP_SUBJECT_MATERIALS_REQUEST_ID: u64 = 0x5355_4150_000e;
const SUAP_SUBJECT_CLASSES_REQUEST_ID: u64 = 0x5355_4150_000f;
const SUAP_DOCUMENT_DOWNLOAD_REQUEST_ID: u64 = 0x5355_4150_0010;
const SUAP_BULLETIN_EXPORT_REQUEST_ID: u64 = 0x5355_4150_0011;
const SUAP_DIAGNOSTIC_REQUEST_ID: u64 = 0x5355_4150_0012;
const SIGAA_WEBVIEW_REQUEST_ID: u64 = 0x5349_4741_0001;
const SIGAA_CREDENTIAL_SAVE_REQUEST_ID: u64 = 0x5349_4741_0002;
const SIGAA_CREDENTIAL_STATUS_REQUEST_ID: u64 = 0x5349_4741_0003;
const SIGAA_CREDENTIAL_LOGIN_LOAD_REQUEST_ID: u64 = 0x5349_4741_0004;
const SIGAA_MEAL_CREDENTIAL_LOAD_REQUEST_ID: u64 = 0x5349_4741_0005;
const SIGAA_MEALS_REQUEST_ID: u64 = 0x5349_4741_0006;
const SUAP_ORIGIN: &str = "https://suap.ifal.edu.br";

enum CacheCommand {
    LoadSubjects(CacheScope),
    LoadBulletinMetrics(CacheScope),
    SaveBulletinMetrics(CacheScope, BulletinMetrics),
    SaveSubjects(CacheScope, Vec<Subject>, i64),
    SetFavorite(CacheScope, String, bool),
    LoadSchedule(CacheScope),
    SaveSchedule(CacheScope, Vec<ScheduleEntry>, Vec<DiaryEntry>, i64),
    LoadTeacherContacts(CacheScope),
    SaveTeacherContact(CacheScope, TeacherContact),
    DeleteTeacherContact(CacheScope, String),
    LoadSubjectMaterials(CacheScope, String),
    SaveSubjectMaterials(CacheScope, String, Vec<SubjectMaterial>),
    LoadSubjectClasses(CacheScope, String),
    SaveSubjectClasses(CacheScope, String, Vec<SubjectClassEntry>),
    LoadNotices(CacheScope),
    SaveNotices(CacheScope, Vec<Notice>, i64),
    LoadNoticeDetail(CacheScope, String),
    SaveNoticeDetail(CacheScope, String, NoticeDetail),
    LoadEvaluations(CacheScope),
    SaveEvaluations(CacheScope, Vec<EvaluationEntry>, i64),
    LoadAcademicEvents(CacheScope),
    SaveAcademicEvents(CacheScope, Vec<AcademicEvent>, i64),
}

enum CacheEvent {
    Ready(bool),
    SubjectsLoaded {
        scope: CacheScope,
        subjects: Vec<Subject>,
        has_cache: bool,
    },
    BulletinMetricsLoaded {
        scope: CacheScope,
        metrics: Option<BulletinMetrics>,
    },
    ScheduleLoaded {
        scope: CacheScope,
        lessons: Vec<ScheduleEntry>,
        diaries: Vec<DiaryEntry>,
        has_cache: bool,
    },
    TeacherContactsLoaded {
        scope: CacheScope,
        contacts: Vec<TeacherContact>,
    },
    SubjectMaterialsLoaded {
        scope: CacheScope,
        subject_id: String,
        materials: Vec<SubjectMaterial>,
    },
    SubjectClassesLoaded {
        scope: CacheScope,
        subject_id: String,
        classes: Vec<SubjectClassEntry>,
    },
    NoticesLoaded {
        scope: CacheScope,
        notices: Vec<Notice>,
        has_cache: bool,
    },
    NoticeDetailLoaded {
        scope: CacheScope,
        notice_id: String,
        detail: Option<NoticeDetail>,
    },
    EvaluationsLoaded {
        scope: CacheScope,
        evaluations: Vec<EvaluationEntry>,
        has_cache: bool,
    },
    AcademicEventsLoaded {
        scope: CacheScope,
        events: Vec<AcademicEvent>,
        has_cache: bool,
    },
    Saved {
        module: &'static str,
        success: bool,
    },
}

fn start_cache_worker(path: String, events: ToUISender<CacheEvent>) -> Sender<CacheCommand> {
    let (sender, receiver) = mpsc::channel::<CacheCommand>();
    std::thread::spawn(move || {
        let mut store = SqliteSubjectStore::open(path).ok();
        let _ = events.send(CacheEvent::Ready(store.is_some()));
        let Some(mut store) = store.take() else {
            return;
        };

        while let Ok(command) = receiver.recv() {
            let event = match command {
                CacheCommand::LoadBulletinMetrics(scope) => CacheEvent::BulletinMetricsLoaded {
                    metrics: store.load_bulletin_metrics(&scope).ok().flatten(),
                    scope,
                },
                CacheCommand::SaveBulletinMetrics(scope, metrics) => CacheEvent::Saved {
                    module: "bulletin_metrics",
                    success: store.save_bulletin_metrics(&scope, &metrics).is_ok(),
                },
                CacheCommand::LoadSubjects(scope) => {
                    let has_cache = store.last_synced_at_ms(&scope).ok().flatten().is_some();
                    CacheEvent::SubjectsLoaded {
                        subjects: store.load_subjects(&scope).unwrap_or_default(),
                        scope,
                        has_cache,
                    }
                }
                CacheCommand::SaveSubjects(scope, subjects, at_ms) => CacheEvent::Saved {
                    module: "bulletin",
                    success: store.sync_subjects(&scope, &subjects, at_ms).is_ok(),
                },
                CacheCommand::SetFavorite(scope, subject_id, is_favorite) => CacheEvent::Saved {
                    module: "favorite",
                    success: store
                        .set_favorite(&scope, &subject_id, is_favorite)
                        .unwrap_or(false),
                },
                CacheCommand::LoadSchedule(scope) => {
                    let has_cache = store
                        .last_module_synced_at_ms(&scope, "schedule")
                        .ok()
                        .flatten()
                        .is_some();
                    CacheEvent::ScheduleLoaded {
                        lessons: store.load_schedule(&scope).unwrap_or_default(),
                        diaries: store.load_diaries(&scope).unwrap_or_default(),
                        scope,
                        has_cache,
                    }
                }
                CacheCommand::SaveSchedule(scope, lessons, diaries, at_ms) => CacheEvent::Saved {
                    module: "schedule",
                    success: store
                        .sync_schedule(&scope, &lessons, &diaries, at_ms)
                        .is_ok(),
                },
                CacheCommand::LoadTeacherContacts(scope) => CacheEvent::TeacherContactsLoaded {
                    contacts: store.load_teacher_contacts(&scope).unwrap_or_default(),
                    scope,
                },
                CacheCommand::SaveTeacherContact(scope, contact) => CacheEvent::Saved {
                    module: "teacher_contact",
                    success: store.save_teacher_contact(&scope, &contact).is_ok(),
                },
                CacheCommand::DeleteTeacherContact(scope, name) => CacheEvent::Saved {
                    module: "teacher_contact",
                    success: store.delete_teacher_contact(&scope, &name).unwrap_or(false),
                },
                CacheCommand::LoadSubjectMaterials(scope, subject_id) => {
                    CacheEvent::SubjectMaterialsLoaded {
                        materials: store
                            .load_subject_materials(&scope, &subject_id)
                            .unwrap_or_default(),
                        scope,
                        subject_id,
                    }
                }
                CacheCommand::SaveSubjectMaterials(scope, subject_id, materials) => {
                    CacheEvent::Saved {
                        module: "subject_materials",
                        success: store
                            .save_subject_materials(&scope, &subject_id, &materials)
                            .is_ok(),
                    }
                }
                CacheCommand::LoadSubjectClasses(scope, subject_id) => {
                    CacheEvent::SubjectClassesLoaded {
                        classes: store
                            .load_subject_classes(&scope, &subject_id)
                            .unwrap_or_default(),
                        scope,
                        subject_id,
                    }
                }
                CacheCommand::SaveSubjectClasses(scope, subject_id, classes) => CacheEvent::Saved {
                    module: "subject_classes",
                    success: store
                        .save_subject_classes(&scope, &subject_id, &classes)
                        .is_ok(),
                },
                CacheCommand::LoadNotices(scope) => {
                    let has_cache = store
                        .last_module_synced_at_ms(&scope, "notices")
                        .ok()
                        .flatten()
                        .is_some();
                    CacheEvent::NoticesLoaded {
                        notices: store.load_notices(&scope).unwrap_or_default(),
                        scope,
                        has_cache,
                    }
                }
                CacheCommand::SaveNotices(scope, notices, at_ms) => CacheEvent::Saved {
                    module: "notices",
                    success: store.sync_notices(&scope, &notices, at_ms).is_ok(),
                },
                CacheCommand::LoadNoticeDetail(scope, notice_id) => {
                    CacheEvent::NoticeDetailLoaded {
                        detail: store.load_notice_detail(&scope, &notice_id).ok().flatten(),
                        scope,
                        notice_id,
                    }
                }
                CacheCommand::SaveNoticeDetail(scope, notice_id, detail) => CacheEvent::Saved {
                    module: "notice_detail",
                    success: store
                        .save_notice_detail(&scope, &notice_id, &detail)
                        .is_ok(),
                },
                CacheCommand::LoadEvaluations(scope) => {
                    let has_cache = store
                        .last_module_synced_at_ms(&scope, "evaluations")
                        .ok()
                        .flatten()
                        .is_some();
                    CacheEvent::EvaluationsLoaded {
                        evaluations: store.load_evaluations(&scope).unwrap_or_default(),
                        scope,
                        has_cache,
                    }
                }
                CacheCommand::SaveEvaluations(scope, evaluations, at_ms) => CacheEvent::Saved {
                    module: "evaluations",
                    success: store.sync_evaluations(&scope, &evaluations, at_ms).is_ok(),
                },
                CacheCommand::LoadAcademicEvents(scope) => {
                    let has_cache = store
                        .last_module_synced_at_ms(&scope, "academic_calendar")
                        .ok()
                        .flatten()
                        .is_some();
                    CacheEvent::AcademicEventsLoaded {
                        events: store.load_academic_events(&scope).unwrap_or_default(),
                        scope,
                        has_cache,
                    }
                }
                CacheCommand::SaveAcademicEvents(scope, events, at_ms) => CacheEvent::Saved {
                    module: "academic_calendar",
                    success: store.sync_academic_events(&scope, &events, at_ms).is_ok(),
                },
            };
            let _ = events.send(event);
        }
    });
    sender
}

fn now_unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(i64::MAX as u128) as i64
}

fn current_utc_year() -> i32 {
    let days_since_epoch = now_unix_ms().div_euclid(86_400_000);
    utc_year_from_days(days_since_epoch)
}

fn current_utc_month() -> u8 {
    let days_since_epoch = now_unix_ms().div_euclid(86_400_000);
    utc_date_from_days(days_since_epoch).1
}

fn utc_year_from_days(days_since_epoch: i64) -> i32 {
    utc_date_from_days(days_since_epoch).0
}

fn utc_date_from_days(days_since_epoch: i64) -> (i32, u8, u8) {
    let z = days_since_epoch + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let leap_correction = day_of_era / 1_460 - day_of_era / 36_524;
    let year_correction = leap_correction + day_of_era / 146_096;
    let year_of_era = (day_of_era - year_correction) / 365;
    let mut year = year_of_era + era * 400;
    let year_days = 365 * year_of_era + year_of_era / 4 - year_of_era / 100;
    let day_of_year = day_of_era - year_days;
    let month_prime = (5 * day_of_year + 2) / 153;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    (year as i32, month as u8, day as u8)
}

fn calendar_month_name(month: u8) -> &'static str {
    [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ]
    .get(month.saturating_sub(1) as usize)
    .copied()
    .unwrap_or("janeiro")
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year.rem_euclid(400) == 0
            || (year.rem_euclid(4) == 0 && year.rem_euclid(100) != 0) =>
        {
            29
        }
        2 => 28,
        _ => 0,
    }
}

fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let adjusted_year = year - i32::from(month <= 2);
    let era = adjusted_year.div_euclid(400);
    let year_of_era = adjusted_year - era * 400;
    let shifted_month = i32::from(month) + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * shifted_month + 2) / 5 + i32::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    i64::from(era) * 146_097 + i64::from(day_of_era) - 719_468
}

fn step_calendar_month(year: i32, month: u8, direction: i8) -> (i32, u8) {
    let current = if (1..=12).contains(&month) {
        i32::from(month) - 1
    } else {
        0
    };
    let shifted = current + i32::from(direction.signum());
    if shifted < 0 {
        (year - 1, 12)
    } else if shifted > 11 {
        (year + 1, 1)
    } else {
        (year, (shifted + 1) as u8)
    }
}

fn academic_calendar_month_content(
    year: i32,
    month: u8,
    evaluations: &[EvaluationEntry],
    events: &[AcademicEvent],
) -> String {
    let day_count = days_in_month(year, month);
    if day_count == 0 {
        return "Calendário indisponível.".to_owned();
    }
    let month_name = calendar_month_name(month);
    let mut marked_days = [false; 32];
    for evaluation in evaluations {
        let key = calendar_date_key(&evaluation.date);
        for day in 1..=day_count {
            if key == format!("{year:04}-{month:02}-{day:02}") {
                marked_days[usize::from(day)] = true;
            }
        }
    }
    for event in events {
        let start = calendar_date_key(&event.start_date);
        let end = if event.end_date.is_empty() {
            start.clone()
        } else {
            calendar_date_key(&event.end_date)
        };
        for day in 1..=day_count {
            let key = format!("{year:04}-{month:02}-{day:02}");
            if start <= key && key <= end {
                marked_days[usize::from(day)] = true;
            }
        }
    }
    let first_weekday = (days_from_civil(year, month, 1) + 3).rem_euclid(7) as usize;
    let mut lines = vec![format!("{} {}", month_name.to_uppercase(), year)];
    lines.push("Seg  Ter  Qua  Qui  Sex  Sáb  Dom".to_owned());
    let mut cells = vec!["   ".to_owned(); first_weekday];
    for day in 1..=day_count {
        let marker = if marked_days[usize::from(day)] {
            "*"
        } else {
            " "
        };
        cells.push(format!("{day:>2}{marker}"));
        if cells.len() == 7 {
            lines.push(cells.join("  "));
            cells.clear();
        }
    }
    if !cells.is_empty() {
        cells.resize(7, "   ".to_owned());
        lines.push(cells.join("  "));
    }
    lines.join("\n")
}

fn manual_refresh_is_allowed(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|last| now.saturating_duration_since(last) >= Duration::from_secs(60))
}

fn schedule_content(lessons: &[ScheduleEntry], diaries: &[DiaryEntry]) -> String {
    let mut sections = lessons
        .iter()
        .map(|lesson| {
            let location = if lesson.room.is_empty() {
                String::new()
            } else {
                format!("\n{}", lesson.room)
            };
            let teacher = if lesson.teacher.is_empty() {
                String::new()
            } else {
                format!("\n{}", lesson.teacher)
            };
            format!(
                "{}  ·  {}\n{}{}{}",
                lesson.day_of_week, lesson.time_slot, lesson.subject_name, location, teacher
            )
        })
        .collect::<Vec<_>>();
    if !diaries.is_empty() {
        sections.push(format!(
            "Diário\n{}",
            diaries
                .iter()
                .map(|entry| {
                    let teacher = if entry.teacher.is_empty() {
                        String::new()
                    } else {
                        format!(" · {}", entry.teacher)
                    };
                    format!("{}  ·  {}{}", entry.code, entry.component, teacher)
                })
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    let mut teachers = Vec::new();
    for teacher in lessons
        .iter()
        .map(|lesson| lesson.teacher.as_str())
        .chain(diaries.iter().map(|entry| entry.teacher.as_str()))
    {
        let teacher = teacher.trim();
        if !teacher.is_empty()
            && !teachers
                .iter()
                .any(|known: &String| known.to_lowercase() == teacher.to_lowercase())
        {
            teachers.push(teacher.to_owned());
        }
    }
    if !teachers.is_empty() {
        sections.push(format!("Docentes na grade\n{}", teachers.join("\n")));
    }
    if sections.is_empty() {
        "Nenhum horário disponível no cache.".to_owned()
    } else {
        sections.join("\n\n")
    }
}

fn teacher_contacts_content(contacts: &[TeacherContact]) -> String {
    if contacts.is_empty() {
        return "Nenhum e-mail de docente salvo.".to_owned();
    }
    contacts
        .iter()
        .map(|contact| format!("{}\n{}", contact.name, contact.email))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn is_valid_teacher_email(value: &str) -> bool {
    let email = value.trim();
    if email.chars().any(char::is_whitespace) || email.len() > 254 {
        return false;
    }
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && domain.contains('.')
        && !email[local.len() + 1..].contains('@')
}

fn notices_content(notices: &[Notice]) -> String {
    if notices.is_empty() {
        return "Nenhum aviso recebido no SUAP.".to_owned();
    }
    notices
        .iter()
        .map(|notice| {
            format!(
                "{}  ·  {}\n{}\n{}",
                if notice.is_read { "Lido" } else { "Novo" },
                notice.date,
                notice.subject,
                notice.sender
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn subject_materials_content(materials: &[SubjectMaterial], selected_index: usize) -> String {
    if materials.is_empty() {
        return "Nenhum material salvo para esta disciplina.".to_owned();
    }
    let index = selected_index.min(materials.len() - 1);
    let material = &materials[index];
    let date = if material.date.is_empty() {
        String::new()
    } else {
        format!("\n{}", material.date)
    };
    format!(
        "Material {} de {}\n{}{}\n{}",
        index + 1,
        materials.len(),
        material.title,
        date,
        material.url
    )
}

fn step_material_index(current: usize, length: usize, direction: i8) -> usize {
    if length == 0 {
        return 0;
    }
    let current = current.min(length - 1);
    if direction < 0 {
        if current == 0 {
            length - 1
        } else {
            current - 1
        }
    } else {
        (current + 1) % length
    }
}

fn suap_document_download_payload(url: &str, title: &str) -> Option<Vec<u8>> {
    if !suap_integrations::auth::is_official_suap_url(url)
        || url.contains(['\r', '\n', '\0'])
        || title.contains(['\r', '\n', '\0'])
    {
        return None;
    }
    let path = url.strip_prefix("https://suap.ifal.edu.br")?;
    if !path.starts_with('/') || path.starts_with("//") || path.starts_with("/accounts/login") {
        return None;
    }
    let name = title.trim();
    let name = if name.is_empty() {
        "arquivo-suap"
    } else {
        name
    };
    if name.len() > 240 {
        return None;
    }
    let mut payload = Vec::with_capacity(url.len() + name.len() + 1);
    payload.extend_from_slice(url.as_bytes());
    payload.push(0);
    payload.extend_from_slice(name.as_bytes());
    Some(payload)
}

fn subject_classes_content(classes: &[SubjectClassEntry]) -> String {
    if classes.is_empty() {
        return "Nenhum registro de aula salvo para esta disciplina.".to_owned();
    }
    classes
        .iter()
        .map(|class| {
            let mut details = vec![class.date.clone()];
            if !class.stage.is_empty() {
                details.push(class.stage.clone());
            }
            if !class.class_count.is_empty() {
                details.push(format!("{} aula(s)", class.class_count));
            }
            if !class.absences.is_empty() {
                details.push(format!("{} falta(s)", class.absences));
            }
            if !class.teacher.is_empty() {
                details.push(class.teacher.clone());
            }
            format!("{}\n{}", details.join("  ·  "), class.content)
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn subject_materials_request_url(subject_url: &str) -> Option<String> {
    subject_tab_request_url(subject_url, "materiais")
}

fn subject_classes_request_url(subject_url: &str) -> Option<String> {
    subject_tab_request_url(subject_url, "aulas")
}

fn subject_tab_request_url(subject_url: &str, tab: &str) -> Option<String> {
    if !matches!(tab, "materiais" | "aulas") {
        return None;
    }
    let value = subject_url.trim();
    if value.contains(['\r', '\n']) {
        return None;
    }
    let path = if value.starts_with('/') && !value.starts_with("//") {
        value
    } else if value.starts_with(&format!("{SUAP_ORIGIN}/")) {
        value.strip_prefix(SUAP_ORIGIN)?
    } else {
        return None;
    };
    let path = path.split(['?', '#']).next().unwrap_or_default();
    if !["/edu/disciplina/", "/edu/aluno_disciplina/"]
        .iter()
        .any(|prefix| path.starts_with(prefix) && path.len() > prefix.len())
    {
        return None;
    }
    Some(format!("{SUAP_ORIGIN}{path}?tab={tab}"))
}

fn latest_openable_notice(notices: &[Notice]) -> Option<&Notice> {
    notices
        .iter()
        .find(|notice| !notice.is_read && notice.detail_url.starts_with("/admin/edu/mensagem/"))
        .or_else(|| {
            notices
                .iter()
                .find(|notice| notice.detail_url.starts_with("/admin/edu/mensagem/"))
        })
}

fn step_openable_notice<'a>(
    notices: &'a [Notice],
    selected_id: Option<&str>,
    direction: i8,
) -> Option<&'a Notice> {
    let openable = notices
        .iter()
        .filter(|notice| notice.detail_url.starts_with("/admin/edu/mensagem/"))
        .collect::<Vec<_>>();
    if openable.is_empty() {
        return None;
    }
    let current = selected_id.and_then(|id| openable.iter().position(|notice| notice.id == id));
    let next = match current {
        None if direction < 0 => openable.len() - 1,
        None => 0,
        Some(index) if direction < 0 => (index + openable.len() - 1) % openable.len(),
        Some(index) => (index + 1) % openable.len(),
    };
    openable.get(next).copied()
}

fn bulletin_statistics_content(statistics: &suap_domain::StatisticsSnapshot) -> String {
    if !statistics.has_data() {
        return "As estatísticas aparecem quando o boletim for carregado.".to_owned();
    }
    let average = statistics
        .overall_average
        .map(|value| suap_domain::format_grade(Some(value)).replace('.', ","))
        .unwrap_or_else(|| "—".to_owned());
    let frequency = statistics
        .global_frequency
        .map(|value| {
            format!(
                "{}%",
                suap_domain::format_grade(Some(value)).replace('.', ",")
            )
        })
        .unwrap_or_else(|| "não informada pelo SUAP".to_owned());
    format!(
        "Média {average} · Aprovadas {} · Em andamento {} · Atenção {} · Recuperação {}\nFrequência geral: {frequency} · Faltas: {} · Aulas dadas: {} / {}",
        statistics.approved_count,
        statistics.ongoing_count,
        statistics.at_risk_count,
        statistics.recovery_count,
        statistics.global_absences.map_or_else(|| "—".to_owned(), |value| value.to_string()),
        statistics.passed_classes.map_or_else(|| "—".to_owned(), |value| value.to_string()),
        statistics.total_classes.map_or_else(|| "—".to_owned(), |value| value.to_string())
    )
}

fn bulletin_statistics_details_content(
    statistics: &suap_domain::StatisticsSnapshot,
    metrics: &BulletinMetrics,
) -> String {
    if !statistics.has_data() {
        return "As estatísticas detalhadas aparecem quando o boletim for carregado.".to_owned();
    }
    let grade = |value| suap_domain::format_grade(value).replace('.', ",");
    let mut lines = vec![format!(
        "Média da turma: {} · Acima da turma: {}",
        grade(statistics.class_average),
        statistics
            .above_class_percent
            .map(|value| format!("{}%", grade(Some(value))))
            .unwrap_or_else(|| "—".to_owned())
    )];
    if metrics.student_average.is_some() || metrics.class_average.is_some() {
        lines.push(format!(
            "Indicadores do SUAP · aluno {} · turma {}",
            metrics
                .student_average
                .as_deref()
                .and_then(|value| suap_domain::parse_grade(Some(value)))
                .map(|value| grade(Some(value)))
                .unwrap_or_else(|| "—".to_owned()),
            metrics
                .class_average
                .as_deref()
                .and_then(|value| suap_domain::parse_grade(Some(value)))
                .map(|value| grade(Some(value)))
                .unwrap_or_else(|| "—".to_owned())
        ));
    }
    for stage in &statistics.stages {
        lines.push(format!(
            "Etapa {} · sua média {} · turma {}",
            stage.stage,
            grade(stage.student_average),
            grade(stage.class_average)
        ));
    }
    for subject in &statistics.subjects {
        let status = match subject.status {
            suap_domain::AcademicStatus::Approved => "Aprovada",
            suap_domain::AcademicStatus::Ongoing => "Em andamento",
            suap_domain::AcademicStatus::AtRisk => "Atenção",
            suap_domain::AcademicStatus::Recovery => "Recuperação",
            suap_domain::AcademicStatus::Other => "Outro",
        };
        let needed = subject
            .needed_average
            .map(|value| format!(" · necessária {}", grade(Some(value))))
            .unwrap_or_default();
        lines.push(format!(
            "{} · {} · média {} · {} falta(s){}",
            subject.subject.name,
            status,
            grade(subject.average),
            subject.absences,
            needed
        ));
    }
    lines.join("\n")
}

fn bulletin_export_content(subjects: &[Subject], metrics: &BulletinMetrics) -> String {
    let statistics = suap_domain::calculate_statistics(
        subjects,
        metrics.global_frequency.as_deref(),
        metrics.global_absences.as_deref(),
        metrics.total_classes.as_deref(),
        metrics.passed_classes.as_deref(),
    );
    let (year, month, day) = utc_date_from_days(now_unix_ms().div_euclid(86_400_000));
    let mut lines = vec![
        "SUAP IFAL — Boletim acadêmico".to_owned(),
        format!("Gerado em {day:02}/{month:02}/{year:04}"),
        bulletin_statistics_content(&statistics),
        bulletin_statistics_details_content(&statistics, metrics),
        String::new(),
        "Notas por disciplina".to_owned(),
    ];
    for subject in subjects {
        lines.push(subject.name.clone());
        for (index, note) in subject.grades.iter().enumerate() {
            lines.push(format!(
                "Etapa {}: {}",
                index + 1,
                note.as_deref().unwrap_or("—")
            ));
        }
        if let Some(recovery) = subject.final_recovery.as_deref() {
            lines.push(format!("Recuperação final: {recovery}"));
        }
        lines.push(format!(
            "Faltas: {} · Situação: {}",
            subject.absences.as_deref().unwrap_or("—"),
            if subject.status.is_empty() {
                "não informada"
            } else {
                subject.status.as_str()
            }
        ));
        lines.push(String::new());
    }
    lines.join("\n")
}

fn notice_detail_content(detail: &NoticeDetail) -> String {
    if detail.attachments.is_empty() {
        return detail.content.clone();
    }
    let attachments = detail
        .attachments
        .iter()
        .map(|attachment| format!("• {}", attachment.name))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{}\n\nAnexos disponíveis\n{attachments}", detail.content)
}

fn notice_attachment_selection_content(detail: &NoticeDetail, index: usize) -> String {
    if detail.attachments.is_empty() {
        return "Este aviso não possui anexos.".to_owned();
    }
    let index = index.min(detail.attachments.len() - 1);
    format!(
        "Anexo {} de {} · {}",
        index + 1,
        detail.attachments.len(),
        detail.attachments[index].name
    )
}

#[cfg(test)]
fn evaluations_content(evaluations: &[EvaluationEntry]) -> String {
    if evaluations.is_empty() {
        return "Nenhuma avaliação encontrada no calendário do SUAP.".to_owned();
    }
    evaluations
        .iter()
        .map(|evaluation| {
            let detail = if evaluation.time_or_detail.is_empty() {
                String::new()
            } else {
                format!("\n{}", evaluation.time_or_detail)
            };
            format!(
                "{}  ·  {}\n{}{}",
                evaluation.date, evaluation.subject_name, evaluation.title, detail
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
fn academic_events_content(events: &[AcademicEvent]) -> String {
    if events.is_empty() {
        return "Nenhum evento encontrado no calendário acadêmico do SUAP.".to_owned();
    }
    events
        .iter()
        .map(|event| format!("{}\n{}", event.date_info, event.description))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn calendar_agenda_content(evaluations: &[EvaluationEntry], events: &[AcademicEvent]) -> String {
    let mut entries = Vec::with_capacity(evaluations.len() + events.len());
    for evaluation in evaluations {
        let detail = if evaluation.time_or_detail.is_empty() {
            String::new()
        } else {
            format!("\n{}", evaluation.time_or_detail)
        };
        entries.push((
            calendar_date_key(&evaluation.date),
            0_u8,
            format!(
                "{} · Avaliação · {}\n{}{}",
                evaluation.date, evaluation.subject_name, evaluation.title, detail
            ),
        ));
    }
    for event in events {
        let date = if event.date_info.is_empty() {
            event.start_date.clone()
        } else {
            event.date_info.clone()
        };
        let period = if !event.end_date.is_empty() && event.end_date != event.start_date {
            format!(" até {}", event.end_date)
        } else {
            String::new()
        };
        entries.push((
            calendar_date_key(&event.start_date),
            1_u8,
            format!(
                "{date}{period} · Calendário acadêmico\n{}",
                event.description
            ),
        ));
    }
    if entries.is_empty() {
        return "Nenhuma avaliação ou evento acadêmico disponível.".to_owned();
    }
    entries.sort_by(|left, right| left.0.cmp(&right.0).then(left.1.cmp(&right.1)));
    entries
        .into_iter()
        .map(|(_, _, content)| content)
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn calendar_date_key(date: &str) -> String {
    let parts = date
        .split(|character| character == '-' || character == '/')
        .collect::<Vec<_>>();
    if parts.len() != 3 || parts.iter().any(|part| part.len() != 2 && part.len() != 4) {
        return "9999-99-99".to_owned();
    }
    let (year, month, day) = if parts[0].len() == 4 {
        (parts[0], parts[1], parts[2])
    } else if parts[2].len() == 4 {
        (parts[2], parts[1], parts[0])
    } else {
        return "9999-99-99".to_owned();
    };
    if year.parse::<u16>().is_err() || month.parse::<u8>().is_err() || day.parse::<u8>().is_err() {
        return "9999-99-99".to_owned();
    }
    format!("{year}-{month}-{day}")
}

fn remaining_subjects_content(subjects: &[Subject]) -> String {
    subjects
        .iter()
        .skip(3)
        .map(|subject| {
            let grades = subject
                .grades
                .iter()
                .enumerate()
                .filter_map(|(index, grade)| {
                    grade
                        .as_ref()
                        .map(|grade| format!("{}ª: {grade}", index + 1))
                })
                .collect::<Vec<_>>()
                .join("  ·  ");
            let absences = subject
                .absences
                .as_deref()
                .map(|value| format!("{value} faltas"))
                .unwrap_or_default();
            let status = if subject.is_favorite { "★  " } else { "" };
            let detail = [grades, absences]
                .into_iter()
                .filter(|value| !value.is_empty())
                .collect::<Vec<_>>()
                .join("  ·  ");
            if detail.is_empty() {
                format!("{status}{}", subject.name)
            } else {
                format!("{status}{}\n{detail}", subject.name)
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn toggle_subject_favorite(subjects: &mut [Subject], index: usize) -> Option<(String, bool)> {
    let subject = subjects.get_mut(index)?;
    subject.is_favorite = !subject.is_favorite;
    Some((subject.id.clone(), subject.is_favorite))
}

fn scoped_request_id(base: u64, generation: u64) -> LiveId {
    LiveId(base.wrapping_add(generation.wrapping_mul(1 << 16)))
}

#[cfg(test)]
mod mobile_content_tests {
    use super::{
        academic_calendar_month_content, academic_events_content, bulletin_export_content,
        bulletin_statistics_content, bulletin_statistics_details_content, calendar_agenda_content,
        days_from_civil, days_in_month, evaluations_content, is_valid_teacher_email,
        latest_openable_notice, notice_attachment_selection_content, notice_detail_content,
        notices_content, remaining_subjects_content, schedule_content, scoped_request_id,
        step_calendar_month, step_material_index, step_openable_notice,
        suap_document_download_payload, subject_classes_content, subject_classes_request_url,
        subject_materials_content, subject_materials_request_url, teacher_contacts_content,
        toggle_subject_favorite, utc_date_from_days, utc_year_from_days, BulletinMetrics,
    };
    use suap_domain::{
        AcademicEvent, DiaryEntry, EvaluationEntry, Notice, NoticeAttachment, NoticeDetail,
        ScheduleEntry, Subject, SubjectClassEntry, SubjectMaterial, TeacherContact,
    };

    #[test]
    fn schedule_shows_empty_state_instead_of_sample_data() {
        assert_eq!(
            schedule_content(&[], &[]),
            "Nenhum horário disponível no cache."
        );
    }

    #[test]
    fn schedule_includes_lesson_and_diary_details() {
        let lesson = ScheduleEntry {
            day_of_week: "Segunda-feira".to_owned(),
            time_slot: "08:00–09:30".to_owned(),
            subject_name: "Matemática".to_owned(),
            teacher: "Professora Ana".to_owned(),
            room: "Sala 2".to_owned(),
            ..ScheduleEntry::default()
        };
        let diary = DiaryEntry {
            code: "MAT1".to_owned(),
            component: "Matemática I".to_owned(),
            teacher: "Professora Ana".to_owned(),
            ..DiaryEntry::default()
        };
        let rendered = schedule_content(&[lesson], &[diary]);
        assert!(rendered.contains("Segunda-feira"));
        assert!(rendered.contains("Sala 2"));
        assert!(rendered.contains("Diário\nMAT1  ·  Matemática I"));
        assert!(rendered.contains("Docentes na grade\nProfessora Ana"));
    }

    #[test]
    fn teacher_list_deduplicates_names_and_has_an_explicit_empty_state() {
        assert_eq!(
            schedule_content(&[], &[]),
            "Nenhum horário disponível no cache."
        );
        let lessons = [
            ScheduleEntry {
                teacher: "Professora Ana".into(),
                ..ScheduleEntry::default()
            },
            ScheduleEntry {
                teacher: "professora ana".into(),
                ..ScheduleEntry::default()
            },
        ];
        let rendered = schedule_content(&lessons, &[]);
        assert_eq!(rendered.matches("Professora Ana").count(), 2);
        assert!(rendered.contains("professora ana"));
        assert_eq!(rendered.matches("Docentes na grade").count(), 1);
    }

    #[test]
    fn teacher_contact_email_validation_and_saved_contact_list_are_explicit() {
        assert!(is_valid_teacher_email("ana.silva@ifal.edu.br"));
        assert!(!is_valid_teacher_email("ana.silva@ifal"));
        assert!(!is_valid_teacher_email("ana silva@ifal.edu.br"));
        assert!(!is_valid_teacher_email("@ifal.edu.br"));
        assert_eq!(
            teacher_contacts_content(&[]),
            "Nenhum e-mail de docente salvo."
        );
        let content = teacher_contacts_content(&[TeacherContact {
            name: "Professora Ana".into(),
            email: "ana.silva@ifal.edu.br".into(),
        }]);
        assert!(content.contains("Professora Ana\nana.silva@ifal.edu.br"));
    }

    #[test]
    fn subject_materials_show_empty_and_saved_states() {
        assert_eq!(
            subject_materials_content(&[], 0),
            "Nenhum material salvo para esta disciplina."
        );
        let rendered = subject_materials_content(
            &[SubjectMaterial {
                title: "Apostila".into(),
                url: "https://suap.ifal.edu.br/media/apostila.pdf".into(),
                date: "10/12/2026".into(),
            }],
            0,
        );
        assert!(rendered.contains("Apostila\n10/12/2026"));
        assert!(rendered.contains("https://suap.ifal.edu.br/media/apostila.pdf"));
    }

    #[test]
    fn material_selection_wraps_and_download_payload_is_origin_scoped() {
        assert_eq!(step_material_index(0, 3, -1), 2);
        assert_eq!(step_material_index(2, 3, 1), 0);
        assert_eq!(step_material_index(0, 0, 1), 0);
        assert_eq!(
            suap_document_download_payload("https://suap.ifal.edu.br/media/aula.pdf", "Aula 1.pdf"),
            Some(b"https://suap.ifal.edu.br/media/aula.pdf\0Aula 1.pdf".to_vec())
        );
        assert!(
            suap_document_download_payload("http://suap.ifal.edu.br/aula.pdf", "aula.pdf")
                .is_none()
        );
        assert!(suap_document_download_payload(
            "https://suap.ifal.edu.br.evil.test/aula.pdf",
            "aula.pdf"
        )
        .is_none());
        assert!(suap_document_download_payload(
            "https://suap.ifal.edu.br/accounts/login/",
            "aula.pdf"
        )
        .is_none());
        assert!(suap_document_download_payload(
            "https://suap.ifal.edu.br/aula.pdf\nX-Header: 1",
            "aula.pdf"
        )
        .is_none());
    }

    #[test]
    fn subject_materials_fetch_only_uses_official_discipline_routes() {
        assert_eq!(
            subject_materials_request_url("/edu/disciplina/101/?tab=boletim"),
            Some("https://suap.ifal.edu.br/edu/disciplina/101/?tab=materiais".into())
        );
        assert_eq!(
            subject_materials_request_url("https://suap.ifal.edu.br/edu/aluno_disciplina/202/"),
            Some("https://suap.ifal.edu.br/edu/aluno_disciplina/202/?tab=materiais".into())
        );
        assert_eq!(
            subject_materials_request_url("https://evil.example/edu/disciplina/1/"),
            None
        );
        assert_eq!(subject_materials_request_url("/accounts/login/"), None);
    }

    #[test]
    fn subject_class_history_renders_details_and_fetches_official_tab() {
        assert_eq!(
            subject_classes_content(&[]),
            "Nenhum registro de aula salvo para esta disciplina."
        );
        let rendered = subject_classes_content(&[SubjectClassEntry {
            id: "class-1".into(),
            date: "10/12/2026".into(),
            stage: "3ª etapa".into(),
            class_count: "2".into(),
            absences: "0".into(),
            content: "Funções e limites".into(),
            teacher: "Professora Ana".into(),
        }]);
        assert!(rendered.contains("10/12/2026  ·  3ª etapa  ·  2 aula(s)  ·  0 falta(s)"));
        assert!(rendered.contains("Funções e limites"));
        assert!(rendered.contains("Professora Ana"));
        assert_eq!(
            subject_classes_request_url("/edu/disciplina/101/?tab=boletim"),
            Some("https://suap.ifal.edu.br/edu/disciplina/101/?tab=aulas".into())
        );
        assert_eq!(
            subject_classes_request_url("https://evil.example/edu/disciplina/1/"),
            None
        );
    }

    #[test]
    fn notice_content_has_read_state_and_explicit_empty_state() {
        assert_eq!(notices_content(&[]), "Nenhum aviso recebido no SUAP.");
        let unread = Notice {
            subject: "Reunião".to_owned(),
            sender: "Coordenação".to_owned(),
            date: "12/12".to_owned(),
            ..Notice::default()
        };
        let rendered = notices_content(&[unread]);
        assert!(rendered.contains("Novo  ·  12/12"));
        assert!(rendered.contains("Reunião\nCoordenação"));
    }

    #[test]
    fn notice_detail_shows_body_and_attachment_names_without_exposing_link_urls() {
        let rendered = notice_detail_content(&NoticeDetail {
            content: "Compareça amanhã.".into(),
            attachments: vec![NoticeAttachment {
                name: "Comunicado.pdf".into(),
                url: "https://suap.ifal.edu.br/media/secret.pdf".into(),
            }],
        });
        assert!(rendered.contains("Compareça amanhã."));
        assert!(rendered.contains("Comunicado.pdf"));
        assert!(!rendered.contains("secret.pdf"));
    }

    #[test]
    fn notice_attachment_selection_shows_only_the_safe_display_name() {
        let detail = NoticeDetail {
            attachments: vec![
                NoticeAttachment {
                    name: "Comunicado.pdf".into(),
                    url: "https://suap.ifal.edu.br/media/secret.pdf".into(),
                },
                NoticeAttachment {
                    name: "Plano.pdf".into(),
                    url: "https://suap.ifal.edu.br/media/secret2.pdf".into(),
                },
            ],
            ..NoticeDetail::default()
        };
        assert_eq!(
            notice_attachment_selection_content(&detail, 1),
            "Anexo 2 de 2 · Plano.pdf"
        );
        assert!(!notice_attachment_selection_content(&detail, 0).contains("secret.pdf"));
    }

    #[test]
    fn latest_openable_notice_prefers_unread_and_rejects_external_detail_urls() {
        let read = Notice {
            id: "read".into(),
            detail_url: "/admin/edu/mensagem/1/".into(),
            is_read: true,
            ..Notice::default()
        };
        let malicious = Notice {
            id: "external".into(),
            detail_url: "https://evil.example/admin/edu/mensagem/2/".into(),
            is_read: false,
            ..Notice::default()
        };
        let unread = Notice {
            id: "unread".into(),
            detail_url: "/admin/edu/mensagem/3/".into(),
            is_read: false,
            ..Notice::default()
        };

        assert_eq!(
            latest_openable_notice(&[read, malicious, unread]).map(|notice| notice.id.as_str()),
            Some("unread")
        );
    }

    #[test]
    fn notice_detail_navigation_cycles_only_official_messages() {
        let notices = [
            Notice {
                id: "one".into(),
                detail_url: "/admin/edu/mensagem/1/".into(),
                ..Notice::default()
            },
            Notice {
                id: "external".into(),
                detail_url: "https://evil.example/admin/edu/mensagem/2/".into(),
                ..Notice::default()
            },
            Notice {
                id: "two".into(),
                detail_url: "/admin/edu/mensagem/2/".into(),
                ..Notice::default()
            },
        ];
        assert_eq!(
            step_openable_notice(&notices, Some("one"), 1).map(|notice| notice.id.as_str()),
            Some("two")
        );
        assert_eq!(
            step_openable_notice(&notices, Some("one"), -1).map(|notice| notice.id.as_str()),
            Some("two")
        );
    }

    #[test]
    fn bulletin_statistics_are_honest_about_missing_global_frequency() {
        let statistics = suap_domain::calculate_statistics(
            &[Subject {
                name: "Matemática".into(),
                grades: [Some("8".into()), Some("7".into()), None, None],
                status: "Cursando".into(),
                ..Subject::default()
            }],
            None,
            None,
            None,
            None,
        );
        let rendered = bulletin_statistics_content(&statistics);
        assert!(rendered.contains("Média 7,5"));
        assert!(rendered.contains("Em andamento 1"));
        assert!(rendered.contains("Frequência geral: não informada pelo SUAP"));
    }

    #[test]
    fn bulletin_statistics_details_show_stages_class_and_subject_status() {
        let statistics = suap_domain::calculate_statistics(
            &[Subject {
                name: "Matemática".into(),
                grades: [Some("8".into()), Some("7".into()), None, None],
                class_grades: [Some("6".into()), Some("7".into()), None, None],
                absences: Some("2".into()),
                status: "Cursando".into(),
                ..Subject::default()
            }],
            Some("94,5"),
            Some("2"),
            Some("100"),
            Some("40"),
        );
        let rendered = bulletin_statistics_details_content(
            &statistics,
            &BulletinMetrics {
                student_average: Some("7.86".into()),
                class_average: Some("6.42".into()),
                ..BulletinMetrics::default()
            },
        );
        assert!(rendered.contains("Média da turma: 6,5"));
        assert!(rendered.contains("Etapa 1 · sua média 8 · turma 6"));
        assert!(rendered.contains("Matemática · Em andamento · média 7,5 · 2 falta(s)"));
        assert!(rendered.contains("necessária"));
        assert!(rendered.contains("Indicadores do SUAP · aluno 7,9 · turma 6,4"));
        let summary = bulletin_statistics_content(&statistics);
        assert!(summary.contains("94,5%"));
        assert!(summary.contains("Faltas: 2 · Aulas dadas: 40 / 100"));
    }

    #[test]
    fn bulletin_pdf_export_contains_academic_data_without_account_secrets() {
        let content = bulletin_export_content(
            &[Subject {
                name: "Matemática".into(),
                grades: [Some("8,5".into()), Some("7".into()), None, None],
                absences: Some("2".into()),
                status: "Cursando".into(),
                ..Subject::default()
            }],
            &BulletinMetrics {
                global_frequency: Some("94,5".into()),
                ..BulletinMetrics::default()
            },
        );
        assert!(content.contains("SUAP IFAL — Boletim acadêmico"));
        assert!(content.contains("Matemática"));
        assert!(content.contains("Etapa 1: 8,5"));
        assert!(content.contains("94,5%"));
        assert!(!content.contains("senha"));
        assert!(!content.contains("matrícula"));
    }

    #[test]
    fn account_generation_makes_stale_network_responses_distinguishable() {
        assert_ne!(scoped_request_id(0x10001, 1), scoped_request_id(0x10001, 2));
        assert_ne!(scoped_request_id(0x10001, 1), scoped_request_id(0x10002, 1));
    }

    #[test]
    fn calendar_default_year_uses_utc_epoch_dates() {
        assert_eq!(utc_year_from_days(0), 1970);
        assert_eq!(utc_year_from_days(20_089), 2025);
        assert_eq!(utc_year_from_days(20_454), 2026);
        assert_eq!(utc_date_from_days(0), (1970, 1, 1));
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2025, 2), 28);
        assert_eq!(step_calendar_month(2026, 1, -1), (2025, 12));
        assert_eq!(step_calendar_month(2026, 12, 1), (2027, 1));
    }

    #[test]
    fn academic_month_marks_evaluations_and_multi_day_events() {
        let month = academic_calendar_month_content(
            2026,
            12,
            &[EvaluationEntry {
                date: "15/12/2026".into(),
                ..EvaluationEntry::default()
            }],
            &[AcademicEvent {
                start_date: "2026-12-30".into(),
                end_date: "2026-12-31".into(),
                ..AcademicEvent::default()
            }],
        );
        assert!(month.contains("DEZEMBRO 2026"));
        assert!(month.contains("15*"));
        assert!(month.contains("30*"));
        assert!(month.contains("31*"));
    }

    #[test]
    fn evaluation_content_has_explicit_empty_and_populated_states() {
        assert_eq!(
            evaluations_content(&[]),
            "Nenhuma avaliação encontrada no calendário do SUAP."
        );
        let exam = EvaluationEntry {
            subject_name: "Matemática I".into(),
            title: "Prova final".into(),
            date: "15/12/2026".into(),
            ..EvaluationEntry::default()
        };
        let rendered = evaluations_content(&[exam]);
        assert!(rendered.contains("15/12/2026  ·  Matemática I"));
        assert!(rendered.contains("Prova final"));
    }

    #[test]
    fn academic_agenda_merges_evaluations_and_calendar_events_by_date() {
        let content = calendar_agenda_content(
            &[EvaluationEntry {
                subject_name: "Matemática".into(),
                title: "Prova".into(),
                date: "15/12/2026".into(),
                time_or_detail: "08:00".into(),
                ..EvaluationEntry::default()
            }],
            &[AcademicEvent {
                description: "Início do semestre".into(),
                date_info: "09/02/2027".into(),
                start_date: "2027-02-09".into(),
                end_date: "2027-02-09".into(),
                ..AcademicEvent::default()
            }],
        );
        assert!(
            content.find("15/12/2026 · Avaliação").unwrap()
                < content.find("Calendário acadêmico").unwrap()
        );
        assert!(content.contains("Prova\n08:00"));
        assert!(content.contains("Início do semestre"));
        assert_eq!(
            calendar_agenda_content(&[], &[]),
            "Nenhuma avaliação ou evento acadêmico disponível."
        );
    }

    #[test]
    fn academic_calendar_content_has_explicit_empty_and_populated_states() {
        assert_eq!(
            academic_events_content(&[]),
            "Nenhum evento encontrado no calendário acadêmico do SUAP."
        );
        let event = AcademicEvent {
            date_info: "09/02/2026".into(),
            description: "Início do semestre letivo".into(),
            ..AcademicEvent::default()
        };
        let rendered = academic_events_content(&[event]);
        assert!(rendered.contains("09/02/2026"));
        assert!(rendered.contains("Início do semestre letivo"));
    }

    #[test]
    fn bulletin_renders_subjects_beyond_the_three_summary_cards() {
        let subjects = (1..=5)
            .map(|number| Subject {
                name: format!("Disciplina {number}"),
                grades: [Some("8,0".into()), None, None, None],
                absences: Some("2".into()),
                ..Subject::default()
            })
            .collect::<Vec<_>>();
        let rendered = remaining_subjects_content(&subjects);
        assert!(rendered.contains("Disciplina 4"));
        assert!(rendered.contains("1ª: 8,0"));
        assert!(!rendered.contains("Disciplina 2"));
    }

    #[test]
    fn favorite_toggle_updates_one_subject_and_ignores_unknown_indexes() {
        let mut subjects = vec![Subject {
            id: "programming".into(),
            is_favorite: false,
            ..Subject::default()
        }];
        assert_eq!(
            toggle_subject_favorite(&mut subjects, 0),
            Some(("programming".into(), true))
        );
        assert!(subjects[0].is_favorite);
        assert_eq!(toggle_subject_favorite(&mut subjects, 1), None);
    }
}

#[cfg(test)]
mod manual_refresh_tests {
    use super::manual_refresh_is_allowed;
    use std::time::{Duration, Instant};

    #[test]
    fn permits_first_refresh_and_enforces_sixty_second_cooldown() {
        let start = Instant::now();
        assert!(manual_refresh_is_allowed(None, start));
        assert!(!manual_refresh_is_allowed(
            Some(start),
            start + Duration::from_secs(59)
        ));
        assert!(manual_refresh_is_allowed(
            Some(start),
            start + Duration::from_secs(60)
        ));
    }
}

fn cache_scope_for_registration(registration: &str) -> Option<CacheScope> {
    let registration = registration.trim();
    if registration.is_empty()
        || !registration
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return None;
    }
    // Stable FNV-1a pseudonym. The raw registration stays in memory only and
    // is never written into SQLite or diagnostics.
    let hash = registration
        .as_bytes()
        .iter()
        .fold(0xcbf29ce484222325u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        });
    CacheScope::new(format!("student-{hash:016x}"), "active").ok()
}

fn demo_cache_scope() -> CacheScope {
    CacheScope::new("demo", "active").expect("static demo cache scope is valid")
}

const DEMO_BULLETIN: &str =
    include_str!("../../crates/suap-integrations/tests/fixtures/boletim.html");
const DEMO_SCHEDULE: &str =
    include_str!("../../crates/suap-integrations/tests/fixtures/horarios.html");
const DEMO_NOTICES: &str =
    include_str!("../../crates/suap-integrations/tests/fixtures/avisos.html");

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
    login_post_submitted: bool,
    #[rust]
    suap_webview_login_pending: bool,
    #[rust]
    login_username: String,
    #[rust]
    login_password: String,
    #[rust]
    profile_censored: bool,
    #[rust]
    profile_authenticated: bool,
    #[rust]
    profile_session_confirmed: bool,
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
    bulletin_request_pending: bool,
    #[rust]
    profile_scroll_pending: bool,
    #[rust]
    profile_credential_hint_shown: bool,
    #[rust]
    student_profile: Option<StudentProfile>,
    #[rust]
    profile_login_trigger: ProfileLoginTrigger,
    #[rust]
    profile_scroll_diagnostic_logged: bool,
    #[rust]
    profile_scroll_block_reason_logged: bool,
    #[rust]
    sigaa_session_authenticated: bool,
    #[rust]
    sigaa_login_pending: bool,
    #[rust]
    sigaa_username: String,
    #[rust]
    sigaa_password: String,
    #[rust]
    sigaa_credentials_saved: bool,
    #[rust]
    sigaa_credential_status_pending: bool,
    #[rust]
    sigaa_credential_save_pending: bool,
    #[rust]
    sigaa_login_credential_load_pending: bool,
    #[rust]
    sigaa_meal_options: Vec<MealOption>,
    #[rust]
    sigaa_meal_options_current: bool,
    #[rust]
    sigaa_meal_credential_load_pending: bool,
    #[rust]
    sigaa_meal_request_pending: bool,
    #[rust]
    sigaa_meal_confirm_pending: bool,
    #[rust]
    cache_sender: Option<Sender<CacheCommand>>,
    #[rust]
    cache_events: ToUIReceiver<CacheEvent>,
    #[rust]
    cache_scope: Option<CacheScope>,
    #[rust]
    account_generation: u64,
    #[rust]
    subject_entries: Vec<Subject>,
    #[rust]
    bulletin_metrics: BulletinMetrics,
    #[rust]
    bulletin_metrics_network_loaded: bool,
    #[rust]
    selected_subject_index: usize,
    #[rust]
    subject_materials_page_open: bool,
    #[rust]
    selected_material_subject: Option<Subject>,
    #[rust]
    subject_materials: Vec<SubjectMaterial>,
    #[rust]
    selected_material_index: usize,
    #[rust]
    subject_classes: Vec<SubjectClassEntry>,
    #[rust]
    subject_materials_request_pending: bool,
    #[rust]
    subject_materials_network_loaded: bool,
    #[rust]
    subject_materials_request_serial: u64,
    #[rust]
    subject_materials_request_id: u64,
    #[rust]
    subject_download_request_pending: bool,
    #[rust]
    document_download_is_notice_attachment: bool,
    #[rust]
    subject_download_request_serial: u64,
    #[rust]
    subject_download_request_id: u64,
    #[rust]
    bulletin_export_pending: bool,
    #[rust]
    bulletin_export_serial: u64,
    #[rust]
    bulletin_export_request_id: u64,
    #[rust]
    subject_classes_request_pending: bool,
    #[rust]
    subject_classes_network_loaded: bool,
    #[rust]
    subject_classes_request_serial: u64,
    #[rust]
    subject_classes_request_id: u64,
    #[rust]
    schedule_entries: Vec<ScheduleEntry>,
    #[rust]
    schedule_diaries: Vec<DiaryEntry>,
    #[rust]
    teacher_contacts: Vec<TeacherContact>,
    #[rust]
    teacher_contact_name: String,
    #[rust]
    teacher_contact_email: String,
    #[rust]
    notices: Vec<Notice>,
    #[rust]
    selected_notice_id: Option<String>,
    #[rust]
    notice_detail: Option<NoticeDetail>,
    #[rust]
    notice_detail_request_pending: bool,
    #[rust]
    selected_notice_attachment_index: usize,
    #[rust]
    evaluations: Vec<EvaluationEntry>,
    #[rust]
    academic_events: Vec<AcademicEvent>,
    #[rust]
    schedule_request_pending: bool,
    #[rust]
    notices_request_pending: bool,
    #[rust]
    evaluations_request_pending: bool,
    #[rust]
    calendar_request_pending: bool,
    #[rust]
    calendar_display_year: i32,
    #[rust]
    calendar_display_month: u8,
    #[rust]
    calendar_discovery_pending: bool,
    #[rust]
    calendar_page_path: String,
    #[rust]
    academic_sync_pending: bool,
    #[rust]
    last_manual_refresh: Option<Instant>,
    #[rust]
    demo_mode: bool,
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

fn auth_error_diagnostic(error: AuthError, post_submitted: bool) -> &'static str {
    match error {
        AuthError::NoCredentials => "login_failed_no_credentials",
        AuthError::InvalidCredentials => "login_failed_invalid_credentials",
        AuthError::VerificationRequired if !post_submitted => "login_csrf_missing",
        AuthError::VerificationRequired => "login_failed_verification_required",
        AuthError::NoInternet => "login_failed_no_internet",
        AuthError::Timeout => "login_failed_timeout",
        AuthError::SuapUnavailable => "login_failed_suap_unavailable",
        AuthError::UnsafeRedirect => "login_failed_unsafe_redirect",
        AuthError::UnexpectedResponse => "login_failed_unexpected_response",
    }
}

#[cfg(test)]
mod auth_error_diagnostic_tests {
    use super::{auth_error_diagnostic, AuthError};

    #[test]
    fn classifies_authentication_failures_without_sensitive_details() {
        assert_eq!(
            auth_error_diagnostic(AuthError::VerificationRequired, false),
            "login_csrf_missing"
        );
        assert_eq!(
            auth_error_diagnostic(AuthError::VerificationRequired, true),
            "login_failed_verification_required"
        );
        assert_eq!(
            auth_error_diagnostic(AuthError::InvalidCredentials, true),
            "login_failed_invalid_credentials"
        );
        assert_eq!(
            auth_error_diagnostic(AuthError::Timeout, false),
            "login_failed_timeout"
        );
        assert_eq!(
            auth_error_diagnostic(AuthError::UnsafeRedirect, true),
            "login_failed_unsafe_redirect"
        );
    }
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

    fn request_cache_directory(&mut self, cx: &mut Cx) {
        #[cfg(target_os = "android")]
        {
            let request =
                HttpRequest::new("suap-native://storage/path".to_owned(), HttpMethod::GET);
            cx.http_request(LiveId(SUAP_STORAGE_PATH_REQUEST_ID), request);
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = cx;
        }
    }

    fn start_cache_worker(&mut self, path: String) {
        if self.cache_sender.is_some() || path.trim().is_empty() {
            return;
        }
        self.cache_sender = Some(start_cache_worker(path, self.cache_events.sender()));
    }

    fn load_cache_scope(&self, scope: CacheScope) {
        if let Some(sender) = &self.cache_sender {
            let _ = sender.send(CacheCommand::LoadSubjects(scope.clone()));
            let _ = sender.send(CacheCommand::LoadBulletinMetrics(scope.clone()));
            let _ = sender.send(CacheCommand::LoadSchedule(scope.clone()));
            let _ = sender.send(CacheCommand::LoadTeacherContacts(scope.clone()));
            let _ = sender.send(CacheCommand::LoadNotices(scope.clone()));
            let _ = sender.send(CacheCommand::LoadEvaluations(scope.clone()));
            let _ = sender.send(CacheCommand::LoadAcademicEvents(scope));
        }
    }

    /// Fence responses from an earlier authentication attempt, even for the same account.
    fn advance_session_generation(&mut self) {
        self.account_generation = self.account_generation.wrapping_add(1);
        self.login_flow = None;
        self.login_post_submitted = false;
        self.suap_webview_login_pending = false;
        self.profile_request_pending = false;
        self.bulletin_request_pending = false;
        self.schedule_request_pending = false;
        self.notices_request_pending = false;
        self.notice_detail_request_pending = false;
        self.subject_materials_request_pending = false;
        self.subject_materials_request_id = 0;
        self.subject_download_request_pending = false;
        self.document_download_is_notice_attachment = false;
        self.subject_download_request_id = 0;
        self.bulletin_export_pending = false;
        self.bulletin_export_request_id = 0;
        self.subject_classes_request_pending = false;
        self.subject_classes_request_id = 0;
        self.evaluations_request_pending = false;
        self.calendar_request_pending = false;
        self.calendar_discovery_pending = false;
        self.academic_sync_pending = false;
    }

    fn set_cache_scope_for_registration(&mut self, cx: &mut Cx, registration: &str) {
        let Some(scope) = cache_scope_for_registration(registration) else {
            return;
        };
        self.demo_mode = false;
        if self.cache_scope.as_ref() != Some(&scope) {
            self.advance_session_generation();
            self.profile_authenticated = false;
            self.profile_session_confirmed = false;
            self.student_profile = None;
            self.bulletin_metrics = BulletinMetrics::default();
            self.bulletin_metrics_network_loaded = false;
            self.schedule_entries.clear();
            self.schedule_diaries.clear();
            self.teacher_contacts.clear();
            self.selected_material_subject = None;
            self.subject_materials.clear();
            self.selected_material_index = 0;
            self.subject_classes.clear();
            self.subject_materials_page_open = false;
            self.subject_materials_network_loaded = false;
            self.subject_classes_network_loaded = false;
            self.ui
                .widget(id!(subject_materials_page))
                .set_visible(cx, false);
            self.notices.clear();
            self.selected_notice_id = None;
            self.notice_detail = None;
            self.notice_detail_request_pending = false;
            self.ui
                .widget(id!(notices_detail_card))
                .set_visible(cx, false);
            self.evaluations.clear();
            self.academic_events.clear();
            self.apply_subjects(cx, &[]);
            self.render_schedule(cx);
            self.render_notices(cx);
            self.render_evaluations(cx);
            self.render_academic_events(cx);
            self.ui.widget(id!(home_demo_badge)).set_visible(cx, false);
            self.ui
                .widget(id!(bulletin_demo_badge))
                .set_visible(cx, false);
            self.refresh_profile(cx);
        }
        self.cache_scope = Some(scope.clone());
        self.load_cache_scope(scope);
    }

    fn is_current_suap_request(&self, request_id: LiveId, request_kind: u64) -> bool {
        request_id == scoped_request_id(request_kind, self.account_generation)
    }

    fn save_subjects_to_cache(&self, subjects: &[Subject]) {
        if let (Some(sender), Some(scope)) = (&self.cache_sender, &self.cache_scope) {
            let _ = sender.send(CacheCommand::SaveSubjects(
                scope.clone(),
                subjects.to_vec(),
                now_unix_ms(),
            ));
        }
    }

    fn save_schedule_to_cache(&self) {
        if let (Some(sender), Some(scope)) = (&self.cache_sender, &self.cache_scope) {
            let _ = sender.send(CacheCommand::SaveSchedule(
                scope.clone(),
                self.schedule_entries.clone(),
                self.schedule_diaries.clone(),
                now_unix_ms(),
            ));
        }
    }

    fn save_notices_to_cache(&self) {
        if let (Some(sender), Some(scope)) = (&self.cache_sender, &self.cache_scope) {
            let _ = sender.send(CacheCommand::SaveNotices(
                scope.clone(),
                self.notices.clone(),
                now_unix_ms(),
            ));
        }
    }

    fn save_evaluations_to_cache(&self) {
        if let (Some(sender), Some(scope)) = (&self.cache_sender, &self.cache_scope) {
            let _ = sender.send(CacheCommand::SaveEvaluations(
                scope.clone(),
                self.evaluations.clone(),
                now_unix_ms(),
            ));
        }
    }

    fn save_academic_events_to_cache(&self) {
        if let (Some(sender), Some(scope)) = (&self.cache_sender, &self.cache_scope) {
            let _ = sender.send(CacheCommand::SaveAcademicEvents(
                scope.clone(),
                self.academic_events.clone(),
                now_unix_ms(),
            ));
        }
    }

    fn render_schedule(&mut self, cx: &mut Cx) {
        let content = schedule_content(&self.schedule_entries, &self.schedule_diaries);
        self.ui
            .widget(id!(schedule_live_content))
            .set_text(cx, &content);
        self.ui
            .widget(id!(schedule_demo_content))
            .set_visible(cx, false);
        self.ui
            .widget(id!(schedule_live_card))
            .set_visible(cx, true);
        self.ui
            .widget(id!(schedule_demo_badge))
            .set_visible(cx, self.demo_mode);
        self.ui
            .widget(id!(schedule_demo_footer))
            .set_visible(cx, self.demo_mode);
        self.render_teacher_contacts(cx);
    }

    fn render_teacher_contacts(&mut self, cx: &mut Cx) {
        self.ui
            .widget(id!(teacher_contact_list))
            .set_text(cx, &teacher_contacts_content(&self.teacher_contacts));
    }

    fn render_subject_content_selection(&mut self, cx: &mut Cx) {
        let text = self
            .subject_entries
            .get(self.selected_subject_index)
            .map(|subject| {
                format!(
                    "{}  ·  {} de {}",
                    subject.name,
                    self.selected_subject_index + 1,
                    self.subject_entries.len()
                )
            })
            .unwrap_or_else(|| "Nenhuma disciplina disponível no boletim.".to_owned());
        self.ui
            .widget(id!(subject_content_selection))
            .set_text(cx, &text);
    }

    fn render_subject_materials(&mut self, cx: &mut Cx) {
        let title = self
            .selected_material_subject
            .as_ref()
            .map(|subject| format!("Materiais · {}", subject.name))
            .unwrap_or_else(|| "Materiais da disciplina".to_owned());
        self.ui
            .widget(id!(subject_materials_title))
            .set_text(cx, &title);
        self.ui.widget(id!(subject_materials_content)).set_text(
            cx,
            &subject_materials_content(&self.subject_materials, self.selected_material_index),
        );
        self.ui
            .widget(id!(subject_classes_content))
            .set_text(cx, &subject_classes_content(&self.subject_classes));
    }

    fn step_subject_selection(&mut self, cx: &mut Cx, direction: i8) {
        if self.subject_entries.is_empty() {
            self.selected_subject_index = 0;
        } else if direction < 0 {
            self.selected_subject_index = if self.selected_subject_index == 0 {
                self.subject_entries.len() - 1
            } else {
                self.selected_subject_index - 1
            };
        } else {
            self.selected_subject_index =
                (self.selected_subject_index + 1) % self.subject_entries.len();
        }
        self.render_subject_content_selection(cx);
    }

    fn step_material_selection(&mut self, cx: &mut Cx, direction: i8) {
        self.selected_material_index = step_material_index(
            self.selected_material_index,
            self.subject_materials.len(),
            direction,
        );
        self.render_subject_materials(cx);
    }

    fn download_selected_material(&mut self, cx: &mut Cx) {
        let Some(material) = self.subject_materials.get(self.selected_material_index) else {
            self.ui
                .widget(id!(subject_materials_status))
                .set_text(cx, "Não há material selecionado para baixar.");
            return;
        };
        let url = material.url.clone();
        let title = material.title.clone();
        self.start_document_download(cx, &url, &title, false);
    }

    fn start_document_download(
        &mut self,
        cx: &mut Cx,
        url: &str,
        title: &str,
        notice_attachment: bool,
    ) {
        if self.subject_download_request_pending {
            return;
        }
        let status_widget = if notice_attachment {
            id!(notice_attachment_status)
        } else {
            id!(subject_materials_status)
        };
        if !self.profile_authenticated || !self.profile_session_confirmed {
            self.ui
                .widget(status_widget)
                .set_text(cx, "Conecte ao SUAP no Perfil para baixar este arquivo.");
            return;
        }
        let Some(payload) = suap_document_download_payload(url, title) else {
            self.ui
                .widget(status_widget)
                .set_text(cx, "O link do arquivo não pertence a uma rota SUAP válida.");
            return;
        };
        let mut request = HttpRequest::new(
            "suap-native://documents/download".to_owned(),
            HttpMethod::GET,
        );
        request.set_body(payload);
        self.subject_download_request_pending = true;
        self.document_download_is_notice_attachment = notice_attachment;
        self.subject_download_request_serial = self.subject_download_request_serial.wrapping_add(1);
        let request_id = scoped_request_id(
            SUAP_DOCUMENT_DOWNLOAD_REQUEST_ID,
            self.account_generation
                .wrapping_add(self.subject_download_request_serial),
        );
        self.subject_download_request_id = request_id.0;
        self.ui
            .widget(status_widget)
            .set_text(cx, "Baixando arquivo pelo SUAP…");
        cx.http_request(request_id, request);
    }

    fn handle_subject_download_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.subject_download_request_pending = false;
        let status_widget = if self.document_download_is_notice_attachment {
            id!(notice_attachment_status)
        } else {
            id!(subject_materials_status)
        };
        let message = response
            .get_string_body()
            .unwrap_or_else(|| "O download terminou sem uma mensagem.".to_owned());
        self.ui.widget(status_widget).set_text(
            cx,
            if response.status_code == 200 {
                &message
            } else {
                "Não foi possível baixar o arquivo; confira sua sessão e tente novamente."
            },
        );
        self.document_download_is_notice_attachment = false;
    }

    fn step_notice_attachment(&mut self, cx: &mut Cx, direction: i8) {
        let Some(detail) = self.notice_detail.as_ref() else {
            return;
        };
        self.selected_notice_attachment_index = step_material_index(
            self.selected_notice_attachment_index,
            detail.attachments.len(),
            direction,
        );
        self.render_notice_detail(cx);
    }

    fn download_selected_notice_attachment(&mut self, cx: &mut Cx) {
        let Some(attachment) = self.notice_detail.as_ref().and_then(|detail| {
            detail
                .attachments
                .get(self.selected_notice_attachment_index)
        }) else {
            self.ui
                .widget(id!(notice_attachment_status))
                .set_text(cx, "Este aviso não possui anexos para baixar.");
            return;
        };
        let url = attachment.url.clone();
        let name = attachment.name.clone();
        self.start_document_download(cx, &url, &name, true);
    }

    fn open_subject_materials(&mut self, cx: &mut Cx) {
        let Some(subject) = self
            .subject_entries
            .get(self.selected_subject_index)
            .cloned()
        else {
            self.ui
                .widget(id!(subject_materials_status))
                .set_text(cx, "Carregue o boletim antes de abrir materiais.");
            return;
        };
        self.selected_material_subject = Some(subject.clone());
        self.subject_materials.clear();
        self.selected_material_index = 0;
        self.subject_download_request_pending = false;
        self.document_download_is_notice_attachment = false;
        self.subject_download_request_id = 0;
        self.subject_classes.clear();
        self.subject_materials_request_pending = false;
        self.subject_materials_network_loaded = false;
        self.subject_materials_request_id = 0;
        self.subject_classes_request_pending = false;
        self.subject_classes_network_loaded = false;
        self.subject_classes_request_id = 0;
        self.subject_materials_page_open = true;
        self.ui.widget(id!(grades_page)).set_visible(cx, false);
        self.ui
            .widget(id!(subject_materials_page))
            .set_visible(cx, true);
        self.ui
            .widget(id!(subject_materials_status))
            .set_text(cx, "Carregando materiais salvos neste dispositivo…");
        self.render_subject_materials(cx);
        if let (Some(sender), Some(scope)) = (&self.cache_sender, &self.cache_scope) {
            let _ = sender.send(CacheCommand::LoadSubjectMaterials(
                scope.clone(),
                subject.id.clone(),
            ));
            let _ = sender.send(CacheCommand::LoadSubjectClasses(
                scope.clone(),
                subject.id.clone(),
            ));
        }
        if self.profile_authenticated && self.profile_session_confirmed {
            self.fetch_subject_materials(cx);
            self.fetch_subject_classes(cx);
        } else if self.cache_scope.as_ref() == Some(&demo_cache_scope()) {
            self.ui.widget(id!(subject_materials_status)).set_text(
                cx,
                "Aulas e materiais reais aparecem após conectar sua conta SUAP.",
            );
        } else {
            self.ui
                .widget(id!(subject_materials_status))
                .set_text(cx, "Conecte ao SUAP no Perfil para atualizar os materiais.");
        }
    }

    fn close_subject_materials(&mut self, cx: &mut Cx) {
        self.subject_materials_page_open = false;
        self.subject_download_request_pending = false;
        self.document_download_is_notice_attachment = false;
        self.subject_download_request_id = 0;
        self.subject_materials_request_pending = false;
        self.subject_materials_request_id = 0;
        self.subject_classes_request_pending = false;
        self.subject_classes_request_id = 0;
        self.ui
            .widget(id!(subject_materials_page))
            .set_visible(cx, false);
        self.ui
            .widget(id!(grades_page))
            .set_visible(cx, self.active_page == 1);
    }

    fn fetch_subject_materials(&mut self, cx: &mut Cx) {
        if self.subject_materials_request_pending {
            return;
        }
        if !self.profile_authenticated || !self.profile_session_confirmed {
            self.ui
                .widget(id!(subject_materials_status))
                .set_text(cx, "Conecte ao SUAP no Perfil para atualizar os materiais.");
            return;
        }
        let Some(subject) = self.selected_material_subject.as_ref() else {
            return;
        };
        let Some(url) = subject_materials_request_url(&subject.url) else {
            self.ui.widget(id!(subject_materials_status)).set_text(
                cx,
                "O link da disciplina não pertence a uma rota SUAP reconhecida.",
            );
            return;
        };
        let mut request = HttpRequest::new(url, HttpMethod::GET);
        request.set_header("X-SUAP-Request".to_owned(), "1".to_owned());
        request.set_header(
            "User-Agent".to_owned(),
            "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36".to_owned(),
        );
        self.subject_materials_request_pending = true;
        self.ui
            .widget(id!(subject_materials_status))
            .set_text(cx, "Atualizando materiais pelo SUAP…");
        self.subject_materials_request_serial =
            self.subject_materials_request_serial.wrapping_add(1);
        let request_id = scoped_request_id(
            SUAP_SUBJECT_MATERIALS_REQUEST_ID,
            self.account_generation
                .wrapping_add(self.subject_materials_request_serial),
        );
        self.subject_materials_request_id = request_id.0;
        cx.http_request(request_id, request);
    }

    fn handle_subject_materials_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.subject_materials_request_pending = false;
        if !(200..300).contains(&response.status_code) {
            self.ui.widget(id!(subject_materials_status)).set_text(
                cx,
                "SUAP não carregou os materiais; o cache salvo foi mantido.",
            );
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.profile_authenticated = false;
            self.profile_session_confirmed = false;
            self.refresh_profile(cx);
            self.ui
                .widget(id!(subject_materials_status))
                .set_text(cx, "Sua sessão SUAP expirou. Conecte novamente no Perfil.");
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        match suap_integrations::materials::parse_subject_materials(&html) {
            Ok(materials) => {
                self.subject_materials_network_loaded = true;
                self.subject_materials = materials;
                self.selected_material_index = 0;
                self.render_subject_materials(cx);
                self.ui.widget(id!(subject_materials_status)).set_text(
                    cx,
                    if self.subject_materials.is_empty() {
                        "O SUAP confirmou que não há materiais cadastrados."
                    } else {
                        "Materiais atualizados; a lista também foi salva para consulta offline."
                    },
                );
                if let (Some(sender), Some(scope), Some(subject)) = (
                    &self.cache_sender,
                    &self.cache_scope,
                    &self.selected_material_subject,
                ) {
                    let _ = sender.send(CacheCommand::SaveSubjectMaterials(
                        scope.clone(),
                        subject.id.clone(),
                        self.subject_materials.clone(),
                    ));
                }
            }
            Err(_) => self.ui.widget(id!(subject_materials_status)).set_text(
                cx,
                "A página de materiais mudou. Os dados salvos foram mantidos.",
            ),
        }
    }

    fn fetch_subject_classes(&mut self, cx: &mut Cx) {
        if self.subject_classes_request_pending {
            return;
        }
        if !self.profile_authenticated || !self.profile_session_confirmed {
            self.ui.widget(id!(subject_materials_status)).set_text(
                cx,
                "Conecte ao SUAP no Perfil para atualizar aulas e materiais.",
            );
            return;
        }
        let Some(subject) = self.selected_material_subject.as_ref() else {
            return;
        };
        let Some(url) = subject_classes_request_url(&subject.url) else {
            self.ui.widget(id!(subject_materials_status)).set_text(
                cx,
                "O link da disciplina não pertence a uma rota SUAP reconhecida.",
            );
            return;
        };
        let mut request = HttpRequest::new(url, HttpMethod::GET);
        request.set_header("X-SUAP-Request".to_owned(), "1".to_owned());
        request.set_header(
            "User-Agent".to_owned(),
            "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36".to_owned(),
        );
        self.subject_classes_request_pending = true;
        self.ui
            .widget(id!(subject_materials_status))
            .set_text(cx, "Atualizando aulas e materiais pelo SUAP…");
        self.subject_classes_request_serial = self.subject_classes_request_serial.wrapping_add(1);
        let request_id = scoped_request_id(
            SUAP_SUBJECT_CLASSES_REQUEST_ID,
            self.account_generation
                .wrapping_add(self.subject_classes_request_serial),
        );
        self.subject_classes_request_id = request_id.0;
        cx.http_request(request_id, request);
    }

    fn handle_subject_classes_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.subject_classes_request_pending = false;
        if !(200..300).contains(&response.status_code) {
            self.ui
                .widget(id!(subject_materials_status))
                .set_text(cx, "SUAP não carregou as aulas; o cache salvo foi mantido.");
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.profile_authenticated = false;
            self.profile_session_confirmed = false;
            self.refresh_profile(cx);
            self.ui
                .widget(id!(subject_materials_status))
                .set_text(cx, "Sua sessão SUAP expirou. Conecte novamente no Perfil.");
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        match suap_integrations::classes::parse_subject_classes(&html) {
            Ok(classes) => {
                self.subject_classes_network_loaded = true;
                self.subject_classes = classes;
                self.render_subject_materials(cx);
                self.ui.widget(id!(subject_materials_status)).set_text(
                    cx,
                    if self.subject_classes.is_empty() {
                        "O SUAP confirmou que não há aulas registradas."
                    } else {
                        "Aulas atualizadas; o histórico também foi salvo para consulta offline."
                    },
                );
                if let (Some(sender), Some(scope), Some(subject)) = (
                    &self.cache_sender,
                    &self.cache_scope,
                    &self.selected_material_subject,
                ) {
                    let _ = sender.send(CacheCommand::SaveSubjectClasses(
                        scope.clone(),
                        subject.id.clone(),
                        self.subject_classes.clone(),
                    ));
                }
            }
            Err(_) => self.ui.widget(id!(subject_materials_status)).set_text(
                cx,
                "A página de aulas mudou. O histórico salvo foi mantido.",
            ),
        }
    }

    fn save_teacher_contact(&mut self, cx: &mut Cx) {
        let name = self.teacher_contact_name.trim();
        let email = self.teacher_contact_email.trim();
        if name.is_empty() {
            self.ui
                .widget(id!(teacher_contact_status))
                .set_text(cx, "Informe o nome do docente.");
            return;
        }
        if !is_valid_teacher_email(email) {
            self.ui
                .widget(id!(teacher_contact_status))
                .set_text(cx, "Informe um e-mail válido.");
            return;
        }
        let Some(scope) = self
            .cache_scope
            .as_ref()
            .filter(|scope| **scope != demo_cache_scope())
            .cloned()
        else {
            self.ui
                .widget(id!(teacher_contact_status))
                .set_text(cx, "Conecte uma conta SUAP antes de salvar contatos.");
            return;
        };
        let contact = TeacherContact {
            name: name.to_owned(),
            email: email.to_owned(),
        };
        self.teacher_contacts
            .retain(|known| !known.name.eq_ignore_ascii_case(name));
        self.teacher_contacts.push(contact.clone());
        self.teacher_contacts
            .sort_by_key(|known| known.name.to_lowercase());
        self.render_teacher_contacts(cx);
        self.ui
            .text_input(id!(teacher_contact_name_input))
            .set_text(cx, "");
        self.ui
            .text_input(id!(teacher_contact_email_input))
            .set_text(cx, "");
        self.teacher_contact_name.clear();
        self.teacher_contact_email.clear();
        if let Some(sender) = &self.cache_sender {
            let _ = sender.send(CacheCommand::SaveTeacherContact(scope, contact));
        }
    }

    fn delete_teacher_contact(&mut self, cx: &mut Cx) {
        let name = self.teacher_contact_name.trim().to_owned();
        if name.is_empty() {
            self.ui
                .widget(id!(teacher_contact_status))
                .set_text(cx, "Informe o nome do contato que deseja remover.");
            return;
        }
        let Some(scope) = self
            .cache_scope
            .as_ref()
            .filter(|scope| **scope != demo_cache_scope())
            .cloned()
        else {
            self.ui
                .widget(id!(teacher_contact_status))
                .set_text(cx, "Conecte uma conta SUAP antes de remover contatos.");
            return;
        };
        let before = self.teacher_contacts.len();
        self.teacher_contacts
            .retain(|contact| !contact.name.eq_ignore_ascii_case(&name));
        if before == self.teacher_contacts.len() {
            self.ui
                .widget(id!(teacher_contact_status))
                .set_text(cx, "Nenhum contato com esse nome foi encontrado.");
            return;
        }
        self.render_teacher_contacts(cx);
        self.teacher_contact_name.clear();
        self.teacher_contact_email.clear();
        if let Some(sender) = &self.cache_sender {
            let _ = sender.send(CacheCommand::DeleteTeacherContact(scope, name));
        }
    }

    fn render_notices(&mut self, cx: &mut Cx) {
        let content = notices_content(&self.notices);
        self.ui
            .widget(id!(notices_live_content))
            .set_text(cx, &content);
        self.ui
            .widget(id!(notices_demo_content))
            .set_visible(cx, false);
        self.ui.widget(id!(notices_live_card)).set_visible(cx, true);
        let can_open_notice = !self.demo_mode
            && self
                .notices
                .iter()
                .any(|notice| notice.detail_url.starts_with("/admin/edu/mensagem/"));
        let has_multiple_details = self
            .notices
            .iter()
            .filter(|notice| notice.detail_url.starts_with("/admin/edu/mensagem/"))
            .count()
            > 1;
        self.ui
            .widget(id!(notices_open_first_button))
            .set_visible(cx, can_open_notice);
        self.ui
            .widget(id!(notice_previous_button))
            .set_visible(cx, can_open_notice && has_multiple_details);
        self.ui
            .widget(id!(notice_next_button))
            .set_visible(cx, can_open_notice && has_multiple_details);
        self.ui
            .widget(id!(notices_demo_badge))
            .set_visible(cx, self.demo_mode);
        self.ui
            .widget(id!(notices_demo_footer))
            .set_visible(cx, self.demo_mode);
    }

    fn render_notice_detail(&mut self, cx: &mut Cx) {
        let Some(detail) = &self.notice_detail else {
            return;
        };
        let content = notice_detail_content(detail);
        let heading = self
            .selected_notice_id
            .as_deref()
            .and_then(|id| self.notices.iter().find(|notice| notice.id == id))
            .map(|notice| format!("{} · {}", notice.subject, notice.date))
            .unwrap_or_else(|| "Detalhe do aviso".to_owned());
        self.ui
            .widget(id!(notices_detail_heading))
            .set_text(cx, &heading);
        self.ui
            .widget(id!(notices_detail_content))
            .set_text(cx, &content);
        let has_attachments = !detail.attachments.is_empty();
        let has_multiple_attachments = detail.attachments.len() > 1;
        self.ui
            .widget(id!(notice_attachment_selection))
            .set_visible(cx, has_attachments);
        self.ui.widget(id!(notice_attachment_selection)).set_text(
            cx,
            &notice_attachment_selection_content(detail, self.selected_notice_attachment_index),
        );
        self.ui
            .widget(id!(notice_attachment_previous_button))
            .set_visible(cx, has_multiple_attachments);
        self.ui
            .widget(id!(notice_attachment_next_button))
            .set_visible(cx, has_multiple_attachments);
        self.ui
            .widget(id!(notice_attachment_download_button))
            .set_visible(cx, has_attachments);
        self.ui.widget(id!(notice_attachment_status)).set_text(
            cx,
            if has_attachments {
                "Toque em Baixar anexo para salvar no dispositivo."
            } else {
                ""
            },
        );
        self.ui
            .widget(id!(notices_detail_card))
            .set_visible(cx, true);
    }

    fn open_latest_notice_detail(&mut self, cx: &mut Cx) {
        if !self.profile_authenticated || !self.profile_session_confirmed {
            self.set_profile_status(cx, "Conecte ao SUAP no Perfil para abrir o aviso.");
            return;
        }
        let Some(notice) = latest_openable_notice(&self.notices) else {
            self.set_profile_status(cx, "Este aviso não possui uma página de detalhes válida.");
            return;
        };
        self.load_notice_detail(cx, notice.id.clone());
    }

    fn step_notice_detail(&mut self, cx: &mut Cx, direction: i8) {
        if !self.profile_authenticated || !self.profile_session_confirmed {
            self.set_profile_status(cx, "Conecte ao SUAP no Perfil para abrir o aviso.");
            return;
        }
        if self.notice_detail_request_pending {
            return;
        }
        let Some(notice) =
            step_openable_notice(&self.notices, self.selected_notice_id.as_deref(), direction)
        else {
            return;
        };
        self.load_notice_detail(cx, notice.id.clone());
    }

    fn load_notice_detail(&mut self, cx: &mut Cx, notice_id: String) {
        if self.notice_detail_request_pending {
            return;
        }
        self.selected_notice_id = Some(notice_id.clone());
        self.notice_detail = None;
        self.selected_notice_attachment_index = 0;
        self.notice_detail_request_pending = true;
        self.ui
            .widget(id!(notices_detail_content))
            .set_text(cx, "Carregando aviso…");
        self.ui
            .widget(id!(notices_detail_card))
            .set_visible(cx, true);
        if let (Some(sender), Some(scope)) = (&self.cache_sender, &self.cache_scope) {
            let _ = sender.send(CacheCommand::LoadNoticeDetail(scope.clone(), notice_id));
        } else {
            self.fetch_notice_detail(cx, &notice_id);
        }
    }

    fn fetch_notice_detail(&mut self, cx: &mut Cx, notice_id: &str) {
        if !self.profile_authenticated || !self.profile_session_confirmed {
            self.notice_detail_request_pending = false;
            self.ui.widget(id!(notices_detail_content)).set_text(
                cx,
                "Conecte ao SUAP no Perfil para carregar o conteúdo completo.",
            );
            return;
        }
        let Some(notice) = self.notices.iter().find(|notice| notice.id == notice_id) else {
            self.notice_detail_request_pending = false;
            return;
        };
        if !notice.detail_url.starts_with("/admin/edu/mensagem/") {
            self.notice_detail_request_pending = false;
            self.ui.widget(id!(notices_detail_content)).set_text(
                cx,
                "O link deste aviso não pertence à rota oficial do SUAP.",
            );
            return;
        }
        let mut request = HttpRequest::new(
            format!("{SUAP_ORIGIN}{}", notice.detail_url),
            HttpMethod::GET,
        );
        request.set_header("X-SUAP-Request".to_owned(), "1".to_owned());
        request.set_header(
            "User-Agent".to_owned(),
            "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36".to_owned(),
        );
        cx.http_request(
            scoped_request_id(SUAP_NOTICE_DETAIL_REQUEST_ID, self.account_generation),
            request,
        );
    }

    fn save_notice_detail_to_cache(&self, notice_id: &str, detail: &NoticeDetail) {
        if let (Some(sender), Some(scope)) = (&self.cache_sender, &self.cache_scope) {
            let _ = sender.send(CacheCommand::SaveNoticeDetail(
                scope.clone(),
                notice_id.to_owned(),
                detail.clone(),
            ));
        }
    }

    fn handle_notice_detail_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.notice_detail_request_pending = false;
        if !(200..300).contains(&response.status_code) {
            self.ui.widget(id!(notices_detail_content)).set_text(
                cx,
                "Aviso indisponível. Verifique a conexão e tente novamente.",
            );
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.profile_authenticated = false;
            self.profile_session_confirmed = false;
            self.refresh_profile(cx);
            self.ui
                .widget(id!(notices_detail_content))
                .set_text(cx, "Sua sessão expirou. Conecte novamente no Perfil.");
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        match parse_notice_detail(&html) {
            Ok(detail) => {
                self.notice_detail = Some(detail);
                self.render_notice_detail(cx);
                if let Some(notice_id) = self.selected_notice_id.clone() {
                    if let Some(detail) = self.notice_detail.clone() {
                        self.save_notice_detail_to_cache(&notice_id, &detail);
                    }
                }
            }
            Err(_) => self
                .ui
                .widget(id!(notices_detail_content))
                .set_text(cx, "O SUAP não retornou um detalhe de aviso reconhecido."),
        }
    }

    fn render_evaluations(&mut self, cx: &mut Cx) {
        self.render_academic_agenda(cx);
    }

    fn render_academic_events(&mut self, cx: &mut Cx) {
        self.render_academic_agenda(cx);
    }

    fn render_academic_agenda(&mut self, cx: &mut Cx) {
        if self.calendar_display_year < 1 || !(1..=12).contains(&self.calendar_display_month) {
            self.calendar_display_year = current_utc_year();
            self.calendar_display_month = current_utc_month();
        }
        self.ui.widget(id!(calendar_month_title)).set_text(
            cx,
            &format!(
                "{} {}",
                calendar_month_name(self.calendar_display_month),
                self.calendar_display_year
            ),
        );
        let month = academic_calendar_month_content(
            self.calendar_display_year,
            self.calendar_display_month,
            &self.evaluations,
            &self.academic_events,
        );
        self.ui
            .widget(id!(calendar_month_content))
            .set_text(cx, &month);
        let content = calendar_agenda_content(&self.evaluations, &self.academic_events);
        self.ui
            .widget(id!(academic_agenda_live_content))
            .set_text(cx, &content);
    }

    fn step_calendar_month(&mut self, cx: &mut Cx, direction: i8) {
        if self.calendar_display_year < 1 || !(1..=12).contains(&self.calendar_display_month) {
            self.calendar_display_year = current_utc_year();
            self.calendar_display_month = current_utc_month();
        }
        (self.calendar_display_year, self.calendar_display_month) = step_calendar_month(
            self.calendar_display_year,
            self.calendar_display_month,
            direction,
        );
        self.render_academic_agenda(cx);
    }

    fn handle_cache_event(&mut self, cx: &mut Cx, event: CacheEvent) {
        match event {
            CacheEvent::Ready(false) => {}
            CacheEvent::Ready(true) => {
                if self.cache_scope.is_none() {
                    self.cache_scope = Some(demo_cache_scope());
                    self.demo_mode = true;
                }
                if let Some(scope) = self.cache_scope.clone() {
                    self.load_cache_scope(scope);
                }
            }
            CacheEvent::SubjectsLoaded {
                scope,
                subjects,
                has_cache,
            } if self.cache_scope.as_ref() == Some(&scope) => {
                if has_cache {
                    self.demo_mode = scope == demo_cache_scope();
                    self.apply_subjects(cx, &subjects);
                    self.ui
                        .widget(id!(home_demo_badge))
                        .set_visible(cx, self.demo_mode);
                    self.ui
                        .widget(id!(bulletin_demo_badge))
                        .set_visible(cx, self.demo_mode);
                } else if scope == demo_cache_scope() {
                    if let Ok(subjects) = suap_integrations::bulletin::parse_subjects(DEMO_BULLETIN)
                    {
                        if let Some(sender) = &self.cache_sender {
                            let _ = sender.send(CacheCommand::SaveSubjects(
                                scope,
                                subjects,
                                now_unix_ms(),
                            ));
                        }
                    }
                }
            }
            CacheEvent::BulletinMetricsLoaded { scope, metrics }
                if self.cache_scope.as_ref() == Some(&scope)
                    && !self.bulletin_metrics_network_loaded =>
            {
                if let Some(metrics) = metrics {
                    self.bulletin_metrics = metrics;
                }
                self.render_bulletin_statistics(cx);
            }
            CacheEvent::ScheduleLoaded {
                scope,
                lessons,
                diaries,
                has_cache,
            } if self.cache_scope.as_ref() == Some(&scope) => {
                if has_cache {
                    self.demo_mode = scope == demo_cache_scope();
                    self.schedule_entries = lessons;
                    self.schedule_diaries = diaries;
                    self.render_schedule(cx);
                } else if scope == demo_cache_scope() {
                    if let Ok(parsed) = parse_schedule(DEMO_SCHEDULE) {
                        if let Some(sender) = &self.cache_sender {
                            let _ = sender.send(CacheCommand::SaveSchedule(
                                scope,
                                parsed.lessons,
                                parsed.diaries,
                                now_unix_ms(),
                            ));
                        }
                    }
                } else {
                    self.render_schedule(cx);
                }
            }
            CacheEvent::TeacherContactsLoaded { scope, contacts }
                if self.cache_scope.as_ref() == Some(&scope) =>
            {
                self.teacher_contacts = contacts;
                self.render_teacher_contacts(cx);
            }
            CacheEvent::SubjectMaterialsLoaded {
                scope,
                subject_id,
                materials,
            } if self.cache_scope.as_ref() == Some(&scope)
                && self
                    .selected_material_subject
                    .as_ref()
                    .is_some_and(|subject| subject.id == subject_id)
                && !self.subject_materials_network_loaded =>
            {
                self.subject_materials = materials;
                self.render_subject_materials(cx);
                self.ui
                    .widget(id!(subject_materials_status))
                    .set_text(cx, "Materiais salvos neste dispositivo.");
            }
            CacheEvent::SubjectClassesLoaded {
                scope,
                subject_id,
                classes,
            } if self.cache_scope.as_ref() == Some(&scope)
                && self
                    .selected_material_subject
                    .as_ref()
                    .is_some_and(|subject| subject.id == subject_id)
                && !self.subject_classes_network_loaded =>
            {
                self.subject_classes = classes;
                self.render_subject_materials(cx);
                self.ui
                    .widget(id!(subject_materials_status))
                    .set_text(cx, "Aulas e materiais salvos neste dispositivo.");
            }
            CacheEvent::NoticesLoaded {
                scope,
                notices,
                has_cache,
            } if self.cache_scope.as_ref() == Some(&scope) => {
                if has_cache {
                    self.demo_mode = scope == demo_cache_scope();
                    self.notices = notices;
                    self.render_notices(cx);
                } else if scope == demo_cache_scope() {
                    if let Ok(notices) = parse_notices(DEMO_NOTICES) {
                        if let Some(sender) = &self.cache_sender {
                            let _ = sender.send(CacheCommand::SaveNotices(
                                scope,
                                notices,
                                now_unix_ms(),
                            ));
                        }
                    }
                } else {
                    self.render_notices(cx);
                }
            }
            CacheEvent::NoticeDetailLoaded {
                scope,
                notice_id,
                detail,
            } if self.cache_scope.as_ref() == Some(&scope)
                && self.selected_notice_id.as_deref() == Some(&notice_id) =>
            {
                if let Some(detail) = detail {
                    self.notice_detail_request_pending = false;
                    self.notice_detail = Some(detail);
                    self.render_notice_detail(cx);
                } else {
                    self.fetch_notice_detail(cx, &notice_id);
                }
            }
            CacheEvent::EvaluationsLoaded {
                scope,
                evaluations,
                has_cache,
            } if self.cache_scope.as_ref() == Some(&scope) => {
                if has_cache {
                    self.evaluations = evaluations;
                    self.render_evaluations(cx);
                } else if scope != demo_cache_scope() {
                    self.evaluations.clear();
                    self.render_evaluations(cx);
                }
            }
            CacheEvent::AcademicEventsLoaded {
                scope,
                events,
                has_cache,
            } if self.cache_scope.as_ref() == Some(&scope) => {
                self.academic_events = if has_cache { events } else { Vec::new() };
                self.render_academic_events(cx);
            }
            CacheEvent::Saved { module, success } if success && module == "bulletin" => {
                self.set_profile_status(cx, "Boletim salvo para consulta offline.");
            }
            CacheEvent::Saved {
                module: "teacher_contact",
                success,
            } => {
                self.ui.widget(id!(teacher_contact_status)).set_text(
                    cx,
                    if success {
                        "Contato docente salvo neste dispositivo."
                    } else {
                        "Não foi possível salvar o contato docente."
                    },
                );
            }
            CacheEvent::Saved {
                module: "subject_materials",
                success,
            } => self.ui.widget(id!(subject_materials_status)).set_text(
                cx,
                if success {
                    "Materiais salvos para consulta offline."
                } else {
                    "Não foi possível salvar os materiais offline."
                },
            ),
            CacheEvent::Saved {
                module: "subject_classes",
                success,
            } => self.ui.widget(id!(subject_materials_status)).set_text(
                cx,
                if success {
                    "Aulas salvas para consulta offline."
                } else {
                    "Não foi possível salvar as aulas offline."
                },
            ),
            CacheEvent::Saved { .. }
            | CacheEvent::SubjectsLoaded { .. }
            | CacheEvent::BulletinMetricsLoaded { .. }
            | CacheEvent::ScheduleLoaded { .. }
            | CacheEvent::TeacherContactsLoaded { .. }
            | CacheEvent::SubjectMaterialsLoaded { .. }
            | CacheEvent::SubjectClassesLoaded { .. }
            | CacheEvent::NoticesLoaded { .. }
            | CacheEvent::NoticeDetailLoaded { .. }
            | CacheEvent::EvaluationsLoaded { .. }
            | CacheEvent::AcademicEventsLoaded { .. } => {}
        }
    }

    fn drain_cache_events(&mut self, cx: &mut Cx) {
        while let Ok(event) = self.cache_events.try_recv() {
            self.handle_cache_event(cx, event);
        }
    }

    fn request_credential_status(&mut self, cx: &mut Cx) {
        self.credential_status_pending = true;
        self.record_suap_diagnostic(cx, "credential_status_requested");
        let request = HttpRequest::new(
            "suap-native://credentials/status".to_owned(),
            HttpMethod::GET,
        );
        cx.http_request(LiveId(SUAP_CREDENTIAL_STATUS_REQUEST_ID), request);
    }

    fn request_sigaa_credential_status(&mut self, cx: &mut Cx) {
        self.sigaa_credential_status_pending = true;
        let request = HttpRequest::new(
            "sigaa-native://credentials/status".to_owned(),
            HttpMethod::GET,
        );
        cx.http_request(LiveId(SIGAA_CREDENTIAL_STATUS_REQUEST_ID), request);
    }

    fn save_sigaa_credentials(&mut self, cx: &mut Cx) {
        let username = self.sigaa_username.trim().to_owned();
        if username.is_empty() || username.len() > 128 || username.chars().any(char::is_control) {
            self.ui
                .widget(id!(profile_sigaa_credentials_status))
                .set_text(cx, "Informe um usuário ou CPF válido.");
            return;
        }
        if self.sigaa_credential_status_pending {
            self.ui
                .widget(id!(profile_sigaa_credentials_status))
                .set_text(cx, "Aguarde a verificação do armazenamento protegido.");
            return;
        }
        if self.sigaa_credential_save_pending {
            self.ui
                .widget(id!(profile_sigaa_credentials_status))
                .set_text(cx, "Aguarde o salvamento das credenciais SIGAA.");
            return;
        }
        if self.sigaa_password.is_empty() || self.sigaa_password.contains('\0') {
            self.ui
                .widget(id!(profile_sigaa_credentials_status))
                .set_text(cx, "Informe uma senha válida do SIGAA.");
            return;
        }
        if username.len() + 1 + self.sigaa_password.len() > 4096 {
            self.ui
                .widget(id!(profile_sigaa_credentials_status))
                .set_text(cx, "As credenciais excedem o limite de armazenamento.");
            return;
        }
        let mut body = username.as_bytes().to_vec();
        body.push(0);
        body.extend_from_slice(self.sigaa_password.as_bytes());
        let mut request = HttpRequest::new(
            "sigaa-native://credentials/save".to_owned(),
            HttpMethod::POST,
        );
        request.set_body(body);
        self.sigaa_credential_save_pending = true;
        self.ui
            .widget(id!(profile_sigaa_credentials_status))
            .set_text(cx, "Salvando no armazenamento protegido do Android…");
        cx.http_request(LiveId(SIGAA_CREDENTIAL_SAVE_REQUEST_ID), request);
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
        self.record_suap_diagnostic(cx, "credential_save_requested");
        self.set_profile_status(cx, "Salvando com proteção do Android…");
        cx.http_request(LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID), request);
    }

    fn request_saved_credentials(&mut self, cx: &mut Cx) {
        if self.credential_load_pending {
            return;
        }
        self.credential_load_pending = true;
        self.record_suap_diagnostic(cx, "profile_login_triggered");
        self.record_suap_diagnostic(cx, "saved_credentials_read_started");
        self.set_profile_status(cx, "Lendo as credenciais protegidas…");
        let request =
            HttpRequest::new("suap-native://credentials/load".to_owned(), HttpMethod::GET);
        cx.http_request(LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID), request);
    }

    fn begin_saved_login(&mut self, cx: &mut Cx, username: String, password: String) {
        let username = username.trim().to_owned();
        if username.is_empty() || !username.chars().all(|character| character.is_ascii_digit()) {
            self.record_suap_diagnostic(cx, "login_failed_invalid_saved_username");
            self.set_profile_status(cx, "A matrícula salva é inválida. Atualize as credenciais.");
            return;
        }
        self.login_username = username;
        self.record_suap_diagnostic(cx, "saved_credentials_loaded");
        self.record_suap_diagnostic(cx, "saved_login_started");
        self.set_cache_scope_for_registration(cx, &self.login_username.clone());
        self.advance_session_generation();
        self.login_password.clear();
        self.profile_authenticated = false;
        self.profile_session_confirmed = false;
        self.profile_request_pending = false;
        self.demo_mode = false;
        match LoginFlow::begin(self.login_username.clone(), password) {
            Ok((flow, request)) => {
                self.login_flow = Some(flow);
                self.suap_webview_login_pending = false;
                self.set_profile_status(cx, "Conectando ao SUAP…");
                self.send_auth_request(cx, request);
            }
            Err(error) => {
                self.record_suap_diagnostic(cx, auth_error_diagnostic(error, false));
                self.set_profile_status(cx, error.user_message());
                self.ui
                    .widget(id!(profile_official_login_button))
                    .set_visible(cx, true);
            }
        }
    }

    fn request_profile_data(&mut self, cx: &mut Cx) {
        if !self.profile_authenticated
            || self.login_username.is_empty()
            || self.profile_request_pending
        {
            return;
        }
        self.profile_request_pending = true;
        self.record_suap_diagnostic(cx, "profile_request_started");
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
        cx.http_request(
            scoped_request_id(SUAP_PROFILE_REQUEST_ID, self.account_generation),
            request,
        );
    }

    fn handle_profile_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.profile_request_pending = false;
        if !(200..300).contains(&response.status_code) {
            self.record_suap_diagnostic(cx, "profile_http_failed");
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
            self.profile_session_confirmed = false;
            self.record_suap_diagnostic(cx, "profile_redirected_to_login");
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
                    self.record_suap_diagnostic(cx, "profile_registration_mismatch");
                    self.profile_authenticated = false;
                    self.profile_session_confirmed = false;
                    self.student_profile = None;
                    self.refresh_profile(cx);
                    self.set_profile_status(
                        cx,
                        "O perfil recebido não corresponde à matrícula conectada.",
                    );
                    return;
                }
                self.record_suap_diagnostic(cx, "profile_validated");
                self.student_profile = Some(profile);
                self.profile_authenticated = true;
                self.profile_session_confirmed = true;
                self.set_cache_scope_for_registration(cx, &self.login_username.clone());
                self.refresh_profile(cx);
                self.set_profile_status(cx, "Perfil carregado do SUAP.");
            }
            Err(_) => {
                self.record_suap_diagnostic(cx, "profile_parse_failed");
                self.record_suap_diagnostic(cx, "profile_parse_missing_fields");
                self.set_profile_status(
                    cx,
                    "O formato do perfil mudou. Os dados anteriores foram mantidos.",
                );
            }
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
                if self.credentials_saved {
                    self.set_cache_scope_for_registration(cx, &self.login_username.clone());
                }
            }
            self.record_suap_diagnostic(
                cx,
                if self.credentials_saved {
                    "credential_status_available"
                } else if response.status_code == 404 {
                    "credential_status_missing"
                } else {
                    "credential_status_failed"
                },
            );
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
            } else {
                self.demo_mode = true;
                self.cache_scope = Some(demo_cache_scope());
                if self.cache_sender.is_some() {
                    self.load_cache_scope(demo_cache_scope());
                }
                if self.profile_scroll_pending {
                    self.set_profile_status(cx, "Salve suas credenciais para conectar ao SUAP.");
                }
            }
            self.start_pending_profile_login(cx);
        } else if request_id == LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID) {
            self.credential_save_pending = false;
            self.profile_scroll_pending = false;
            // Release the active field before clearing it; an open Android IME
            // can consume the next Profile swipe instead of scrolling the page.
            cx.hide_text_ime();
            cx.set_key_focus(Area::Empty);
            if response.status_code == 200 {
                self.record_suap_diagnostic(cx, "credential_save_succeeded");
                self.credentials_saved = true;
                self.login_username = self.login_username.trim().to_owned();
                self.set_cache_scope_for_registration(cx, &self.login_username.clone());
                self.advance_session_generation();
                self.profile_authenticated = false;
                self.profile_session_confirmed = false;
                self.login_password.clear();
                self.ui
                    .text_input(id!(profile_password_input))
                    .restore_state(cx, Default::default());
                self.refresh_profile(cx);
                self.set_profile_status(
                    cx,
                    "Senha salva com proteção do Android; campo limpo por segurança. Deslize para cima para continuar abaixo e conectar ao SUAP.",
                );
            } else {
                self.record_suap_diagnostic(cx, "credential_save_failed");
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
            self.ui.widget(id!(profile_page)).redraw(cx);
            cx.redraw_all();
        } else if request_id == LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID) {
            self.credential_load_pending = false;
            if response.status_code != 200 {
                self.record_suap_diagnostic(cx, "saved_credentials_read_failed");
                self.set_profile_status(
                    cx,
                    "Não foi possível ler as credenciais salvas. Confira o armazenamento seguro.",
                );
                return;
            }
            let payload = response.get_string_body().unwrap_or_default();
            let Some((username, password)) = payload.split_once('\0') else {
                self.record_suap_diagnostic(cx, "saved_credentials_read_invalid");
                self.set_profile_status(
                    cx,
                    "As credenciais salvas estão inválidas. Salve-as novamente.",
                );
                return;
            };
            self.record_suap_diagnostic(cx, "saved_credentials_read_complete");
            self.begin_saved_login(cx, username.to_owned(), password.to_owned());
        }
    }

    fn handle_sigaa_credential_response(
        &mut self,
        cx: &mut Cx,
        request_id: LiveId,
        response: &HttpResponse,
    ) {
        if request_id == LiveId(SIGAA_CREDENTIAL_STATUS_REQUEST_ID) {
            self.sigaa_credential_status_pending = false;
            self.sigaa_credentials_saved = response.status_code == 200;
            if self.sigaa_credentials_saved {
                self.sigaa_username = response
                    .get_string_body()
                    .unwrap_or_default()
                    .trim()
                    .to_owned();
                if self.sigaa_username.is_empty()
                    || self.sigaa_username.len() > 128
                    || self.sigaa_username.chars().any(char::is_control)
                {
                    self.sigaa_credentials_saved = false;
                    self.sigaa_username.clear();
                }
                if self.sigaa_credentials_saved {
                    self.ui
                        .text_input(id!(profile_sigaa_username_input))
                        .set_text(cx, &self.sigaa_username);
                    self.ui
                        .widget(id!(profile_sigaa_credentials_status))
                        .set_text(cx, "Login só começa quando você tocar em Entrar no SIGAA.");
                }
            }
            self.ui.widget(id!(profile_sigaa_credentials)).set_text(
                cx,
                if self.sigaa_credentials_saved {
                    "Credenciais protegidas neste dispositivo"
                } else {
                    "Credenciais ainda não salvas"
                },
            );
            if !self.sigaa_credentials_saved && response.status_code != 404 {
                self.ui
                    .widget(id!(profile_sigaa_credentials_status))
                    .set_text(
                        cx,
                        "Não foi possível ler o armazenamento protegido do Android.",
                    );
            }
        } else if request_id == LiveId(SIGAA_CREDENTIAL_SAVE_REQUEST_ID) {
            self.sigaa_credential_save_pending = false;
            // Release the active text field before clearing it. On Android,
            // keeping the password input focused can cover sibling controls
            // after the IME closes, even though their layout areas are valid.
            cx.hide_text_ime();
            cx.set_key_focus(Area::Empty);
            if response.status_code == 200 {
                self.sigaa_credentials_saved = true;
                self.sigaa_session_authenticated = false;
                self.sigaa_meal_options_current = false;
                self.render_sigaa_meal_options(cx);
                self.sigaa_username = self.sigaa_username.trim().to_owned();
                self.sigaa_password.clear();
                self.ui
                    .text_input(id!(profile_sigaa_username_input))
                    .set_text(cx, &self.sigaa_username);
                self.ui
                    .text_input(id!(profile_sigaa_password_input))
                    .set_text(cx, "");
                self.ui
                    .widget(id!(profile_sigaa_credentials))
                    .set_text(cx, "Credenciais protegidas neste dispositivo");
                self.ui
                    .widget(id!(profile_sigaa_credentials_status))
                    .set_text(cx, "Login só começa quando você tocar em Entrar no SIGAA.");
            } else {
                self.sigaa_password.clear();
                self.ui
                    .text_input(id!(profile_sigaa_password_input))
                    .set_text(cx, "");
                self.ui
                    .widget(id!(profile_sigaa_credentials_status))
                    .set_text(cx, "Não foi possível salvar as credenciais com segurança.");
            }
            self.ui
                .button(id!(profile_sigaa_save_button))
                .set_enabled(cx, true);
            self.ui
                .button(id!(profile_sigaa_save_button))
                .set_text(cx, "Salvar credenciais SIGAA");
            self.ui
                .button(id!(profile_sigaa_save_button))
                .set_visible(cx, true);
            self.ui.widget(id!(profile_page)).redraw(cx);
            cx.redraw_all();
        } else if request_id == LiveId(SIGAA_CREDENTIAL_LOGIN_LOAD_REQUEST_ID) {
            self.sigaa_login_credential_load_pending = false;
            if response.status_code != 200 {
                self.sigaa_login_pending = false;
                self.ui
                    .widget(id!(profile_sigaa_status))
                    .set_text(cx, "Não foi possível ler as credenciais SIGAA protegidas.");
                return;
            }
            let payload = response.get_string_body().unwrap_or_default();
            let Some((username, password)) = payload.split_once('\0') else {
                self.sigaa_login_pending = false;
                self.ui.widget(id!(profile_sigaa_status)).set_text(
                    cx,
                    "As credenciais SIGAA salvas estão inválidas. Salve-as novamente.",
                );
                return;
            };
            if username.trim().is_empty() || password.is_empty() {
                self.sigaa_login_pending = false;
                self.ui.widget(id!(profile_sigaa_status)).set_text(
                    cx,
                    "As credenciais SIGAA salvas estão inválidas. Salve-as novamente.",
                );
                return;
            }
            self.start_official_sigaa_webview(cx, Some((username.to_owned(), password.to_owned())));
        } else if request_id == LiveId(SIGAA_MEAL_CREDENTIAL_LOAD_REQUEST_ID) {
            self.sigaa_meal_credential_load_pending = false;
            if response.status_code != 200 {
                self.sigaa_meal_confirm_pending = false;
                self.sigaa_meal_options_current = false;
                self.render_sigaa_meal_options(cx);
                self.ui.widget(id!(sigaa_meal_status)).set_text(
                    cx,
                    "Não foi possível ler as credenciais SIGAA protegidas. Revise-as no Perfil.",
                );
                return;
            }
            let credentials = response.get_string_body().unwrap_or_default();
            self.start_sigaa_meal_request(cx, credentials);
        }
    }

    fn request_sigaa_meal_credentials(&mut self, cx: &mut Cx, confirm: bool) {
        if self.sigaa_meal_request_pending || self.sigaa_meal_credential_load_pending {
            return;
        }
        if self.sigaa_credential_save_pending {
            self.ui
                .widget(id!(sigaa_meal_status))
                .set_text(cx, "Aguarde o salvamento das credenciais SIGAA no Perfil.");
            return;
        }
        if self.sigaa_credential_status_pending {
            self.ui.widget(id!(sigaa_meal_status)).set_text(
                cx,
                "Aguarde a verificação das credenciais SIGAA salvas no Perfil.",
            );
            return;
        }
        if !self.sigaa_credentials_saved {
            self.ui.widget(id!(sigaa_meal_status)).set_text(
                cx,
                "Salve as credenciais SIGAA no Perfil antes de carregar o refeitório.",
            );
            return;
        }
        if confirm && (self.sigaa_meal_options.is_empty() || !self.sigaa_meal_options_current) {
            self.ui
                .widget(id!(sigaa_meal_status))
                .set_text(cx, "Atualize as datas antes de confirmar.");
            return;
        }
        self.sigaa_meal_confirm_pending = confirm;
        self.sigaa_meal_credential_load_pending = true;
        self.ui.widget(id!(sigaa_meal_status)).set_text(
            cx,
            if confirm {
                "Preparando a confirmação protegida…"
            } else {
                "Conectando ao SIGAA para carregar as datas…"
            },
        );
        let request = HttpRequest::new(
            "sigaa-native://credentials/load".to_owned(),
            HttpMethod::GET,
        );
        cx.http_request(LiveId(SIGAA_MEAL_CREDENTIAL_LOAD_REQUEST_ID), request);
    }

    fn start_sigaa_meal_request(&mut self, cx: &mut Cx, credentials: String) {
        let Some((username, password)) = credentials.split_once('\0') else {
            self.sigaa_meal_confirm_pending = false;
            self.sigaa_meal_options_current = false;
            self.render_sigaa_meal_options(cx);
            self.ui.widget(id!(sigaa_meal_status)).set_text(
                cx,
                "As credenciais SIGAA salvas estão inválidas. Salve-as novamente no Perfil.",
            );
            return;
        };
        if username.trim().is_empty() || password.is_empty() || password.contains('\0') {
            self.sigaa_meal_confirm_pending = false;
            self.sigaa_meal_options_current = false;
            self.render_sigaa_meal_options(cx);
            self.ui.widget(id!(sigaa_meal_status)).set_text(
                cx,
                "As credenciais SIGAA salvas estão inválidas. Salve-as novamente no Perfil.",
            );
            return;
        }
        if self.sigaa_meal_confirm_pending
            && self.sigaa_meal_options.iter().any(|option| {
                !option
                    .id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_:-.".contains(&byte))
            })
        {
            self.sigaa_meal_confirm_pending = false;
            self.sigaa_meal_options_current = false;
            self.render_sigaa_meal_options(cx);
            self.ui.widget(id!(sigaa_meal_status)).set_text(
                cx,
                "O SIGAA retornou um identificador de data inválido. Atualize as opções.",
            );
            return;
        }

        let mut body = credentials.into_bytes();
        let url = if self.sigaa_meal_confirm_pending {
            body.push(0);
            for option in &self.sigaa_meal_options {
                body.extend_from_slice(option.id.as_bytes());
                body.push(b'\t');
                body.extend_from_slice(if option.checked {
                    b"true".as_slice()
                } else {
                    b"false".as_slice()
                });
                body.push(b'\n');
            }
            "sigaa-native://confirm-meals"
        } else {
            "sigaa-native://open-meals"
        };
        if body.len() > 12_000 {
            self.sigaa_meal_confirm_pending = false;
            self.sigaa_meal_options_current = false;
            self.render_sigaa_meal_options(cx);
            self.ui.widget(id!(sigaa_meal_status)).set_text(
                cx,
                "A resposta do SIGAA excede o limite seguro. Atualize as opções.",
            );
            return;
        }
        let mut request = HttpRequest::new(url.to_owned(), HttpMethod::GET);
        request.set_body(body);
        self.sigaa_meal_request_pending = true;
        self.ui.widget(id!(sigaa_meal_status)).set_text(
            cx,
            if self.sigaa_meal_confirm_pending {
                "Enviando as datas escolhidas ao SIGAA…"
            } else {
                "Lendo as opções oficiais do refeitório…"
            },
        );
        cx.http_request(LiveId(SIGAA_MEALS_REQUEST_ID), request);
    }

    fn render_sigaa_meal_options(&mut self, cx: &mut Cx) {
        let buttons = [
            id!(sigaa_meal_option_0),
            id!(sigaa_meal_option_1),
            id!(sigaa_meal_option_2),
            id!(sigaa_meal_option_3),
            id!(sigaa_meal_option_4),
            id!(sigaa_meal_option_5),
            id!(sigaa_meal_option_6),
            id!(sigaa_meal_option_7),
            id!(sigaa_meal_option_8),
            id!(sigaa_meal_option_9),
            id!(sigaa_meal_option_10),
            id!(sigaa_meal_option_11),
            id!(sigaa_meal_option_12),
            id!(sigaa_meal_option_13),
            id!(sigaa_meal_option_14),
            id!(sigaa_meal_option_15),
            id!(sigaa_meal_option_16),
            id!(sigaa_meal_option_17),
            id!(sigaa_meal_option_18),
            id!(sigaa_meal_option_19),
            id!(sigaa_meal_option_20),
            id!(sigaa_meal_option_21),
            id!(sigaa_meal_option_22),
            id!(sigaa_meal_option_23),
            id!(sigaa_meal_option_24),
            id!(sigaa_meal_option_25),
            id!(sigaa_meal_option_26),
            id!(sigaa_meal_option_27),
            id!(sigaa_meal_option_28),
            id!(sigaa_meal_option_29),
            id!(sigaa_meal_option_30),
        ];
        for (index, button_id) in buttons.into_iter().enumerate() {
            let button = self.ui.widget(button_id);
            if let Some(option) = self.sigaa_meal_options.get(index) {
                let state = if option.checked { "✓" } else { "○" };
                let availability = if option.disabled {
                    " · indisponível"
                } else {
                    ""
                };
                button.set_text(cx, &format!("{state}  {}{availability}", option.date));
                button.set_visible(cx, true);
            } else {
                button.set_visible(cx, false);
                button.set_text(cx, "");
            }
        }
        self.ui.widget(id!(sigaa_meals_confirm_button)).set_visible(
            cx,
            !self.sigaa_meal_options.is_empty() && self.sigaa_meal_options_current,
        );
    }

    fn handle_sigaa_meals_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.sigaa_meal_request_pending = false;
        let confirming = self.sigaa_meal_confirm_pending;
        self.sigaa_meal_confirm_pending = false;
        let html = response.get_string_body().unwrap_or_default();
        if confirming {
            if response.status_code == 200 && meal_confirmation_succeeded(&html) {
                self.sigaa_meal_options.clear();
                self.sigaa_meal_options_current = false;
                self.render_sigaa_meal_options(cx);
                self.ui.widget(id!(sigaa_meal_status)).set_text(
                    cx,
                    "O SIGAA confirmou as marcações. Você já pode atualizar as datas novamente.",
                );
            } else if response.status_code == 401 {
                self.sigaa_meal_options_current = false;
                self.render_sigaa_meal_options(cx);
                self.ui.widget(id!(sigaa_meal_status)).set_text(
                    cx,
                    "O SIGAA recusou as credenciais. Revise-as no Perfil antes de tentar de novo.",
                );
            } else if response.status_code == 499 {
                self.sigaa_meal_options_current = false;
                self.render_sigaa_meal_options(cx);
                self.ui.widget(id!(sigaa_meal_status)).set_text(
                    cx,
                    "A operação foi cancelada. Nenhuma confirmação foi registrada pelo app.",
                );
            } else {
                self.sigaa_meal_options_current = false;
                self.render_sigaa_meal_options(cx);
                self.ui.widget(id!(sigaa_meal_status)).set_text(
                    cx,
                    "O SIGAA não mostrou uma confirmação explícita. Confira o portal antes de reenviar.",
                );
            }
            return;
        }
        if response.status_code == 401 {
            self.sigaa_meal_options_current = false;
            self.render_sigaa_meal_options(cx);
            self.ui.widget(id!(sigaa_meal_status)).set_text(
                cx,
                "O SIGAA recusou as credenciais salvas. Revise-as no Perfil.",
            );
            return;
        }
        if response.status_code == 499 {
            self.sigaa_meal_options_current = false;
            self.render_sigaa_meal_options(cx);
            self.ui
                .widget(id!(sigaa_meal_status))
                .set_text(cx, "Conexão SIGAA cancelada.");
            return;
        }
        if response.status_code != 200 {
            self.sigaa_meal_options_current = false;
            self.render_sigaa_meal_options(cx);
            self.ui.widget(id!(sigaa_meal_status)).set_text(
                cx,
                "O SIGAA não retornou as datas. Atualize novamente antes de confirmar.",
            );
            return;
        }
        match parse_meal_options(&html) {
            Ok(options) if options.len() <= 31 => {
                self.sigaa_meal_options = options;
                self.sigaa_meal_options_current = true;
                self.render_sigaa_meal_options(cx);
                self.ui.widget(id!(sigaa_meal_status)).set_text(
                    cx,
                    if self.sigaa_meal_options.is_empty() {
                        "Não há datas disponíveis para marcar no momento."
                    } else {
                        "Toque nas datas para alterar a seleção. O envio só ocorre após confirmar."
                    },
                );
            }
            Ok(_) => {
                self.sigaa_meal_options_current = false;
                self.render_sigaa_meal_options(cx);
                self.ui.widget(id!(sigaa_meal_status)).set_text(
                    cx,
                    "O SIGAA retornou mais de 31 datas; atualize o app antes de confirmar opções incompletas.",
                );
            }
            Err(suap_integrations::sigaa::SigaaMealParseError::LoginRequired) => {
                self.sigaa_meal_options_current = false;
                self.render_sigaa_meal_options(cx);
                self.ui.widget(id!(sigaa_meal_status)).set_text(
                    cx,
                    "A sessão do SIGAA expirou ou o login foi recusado. Revise as credenciais.",
                );
            }
            Err(_) => {
                self.sigaa_meal_options_current = false;
                self.render_sigaa_meal_options(cx);
                self.ui.widget(id!(sigaa_meal_status)).set_text(
                    cx,
                    "Não reconheci a página do refeitório. As opções anteriores foram mantidas.",
                );
            }
        }
    }

    fn handle_credential_request_error(&mut self, cx: &mut Cx, request_id: LiveId) {
        if request_id == LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID) {
            self.record_suap_diagnostic(cx, "credential_save_failed");
            self.credential_save_pending = false;
            self.profile_scroll_pending = false;
            self.login_password.clear();
            self.ui
                .text_input(id!(profile_password_input))
                .restore_state(cx, Default::default());
            self.set_profile_status(cx, "Não foi possível salvar as credenciais com segurança.");
        } else if request_id == LiveId(SUAP_CREDENTIAL_STATUS_REQUEST_ID) {
            self.record_suap_diagnostic(cx, "credential_status_failed");
            self.credential_status_pending = false;
            self.profile_scroll_pending = false;
            self.set_profile_status(cx, "O armazenamento seguro do Android está indisponível.");
        } else if request_id == LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID) {
            self.record_suap_diagnostic(cx, "saved_credentials_read_failed");
            self.credential_load_pending = false;
            self.set_profile_status(cx, "Não foi possível ler as credenciais salvas.");
        }
    }

    fn trigger_profile_login_on_scroll(&mut self, cx: &mut Cx, delta_y: f64) {
        if !self.profile_scroll_diagnostic_logged {
            self.profile_scroll_diagnostic_logged = true;
            self.record_suap_diagnostic(cx, "profile_scroll_detected");
        }
        if self.credential_save_pending {
            if !self.profile_scroll_block_reason_logged {
                self.profile_scroll_block_reason_logged = true;
                self.record_suap_diagnostic(cx, "profile_scroll_blocked_credential_save");
            }
            return;
        }
        if !self.credentials_saved {
            if self.credential_status_pending || self.credential_save_pending {
                self.profile_scroll_pending = true;
                if !self.profile_scroll_block_reason_logged {
                    self.profile_scroll_block_reason_logged = true;
                    self.record_suap_diagnostic(cx, "profile_scroll_waiting_for_credentials");
                }
            } else if !self.profile_credential_hint_shown {
                self.profile_credential_hint_shown = true;
                self.profile_scroll_block_reason_logged = true;
                self.record_suap_diagnostic(cx, "profile_scroll_blocked_no_credentials");
                self.set_profile_status(cx, "Salve suas credenciais para conectar ao SUAP.");
            }
            return;
        }
        if self.profile_authenticated
            || self.credential_load_pending
            || self.login_flow.is_some()
            || self.suap_webview_login_pending
        {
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

    fn record_suap_diagnostic(&self, cx: &mut Cx, stage: &'static str) {
        let request =
            HttpRequest::new(format!("suap-native://diagnostic/{stage}"), HttpMethod::GET);
        cx.http_request(LiveId(SUAP_DIAGNOSTIC_REQUEST_ID), request);
    }

    fn send_auth_request(&mut self, cx: &mut Cx, auth: AuthRequest) {
        let method = match auth.method() {
            AuthMethod::Get => HttpMethod::GET,
            AuthMethod::Post => HttpMethod::POST,
        };
        self.login_post_submitted = auth.method() == AuthMethod::Post;
        self.record_suap_diagnostic(
            cx,
            if self.login_post_submitted {
                "login_http_post_started"
            } else {
                "login_http_get_started"
            },
        );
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
        cx.http_request(
            scoped_request_id(SUAP_AUTH_REQUEST_ID, self.account_generation),
            request,
        );
    }

    fn open_official_login(&mut self, cx: &mut Cx) {
        self.advance_session_generation();
        self.suap_webview_login_pending = true;
        self.profile_authenticated = false;
        self.profile_session_confirmed = false;
        let request = HttpRequest::new("suap-native://open-login".to_owned(), HttpMethod::GET);
        cx.http_request(
            scoped_request_id(SUAP_WEBVIEW_REQUEST_ID, self.account_generation),
            request,
        );
    }

    fn open_official_sigaa_login(&mut self, cx: &mut Cx) {
        if self.sigaa_login_pending {
            return;
        }
        if self.sigaa_credential_status_pending {
            self.ui
                .widget(id!(profile_sigaa_status))
                .set_text(cx, "Verificando se há credenciais SIGAA salvas…");
            return;
        }
        self.sigaa_login_pending = true;
        self.sigaa_session_authenticated = false;
        if self.sigaa_credentials_saved {
            self.sigaa_login_credential_load_pending = true;
            self.ui
                .widget(id!(profile_sigaa_status))
                .set_text(cx, "Preparando login com as credenciais salvas…");
            let request = HttpRequest::new(
                "sigaa-native://credentials/load".to_owned(),
                HttpMethod::GET,
            );
            cx.http_request(LiveId(SIGAA_CREDENTIAL_LOGIN_LOAD_REQUEST_ID), request);
            return;
        }
        self.start_official_sigaa_webview(cx, None);
    }

    fn start_official_sigaa_webview(&mut self, cx: &mut Cx, credentials: Option<(String, String)>) {
        self.ui
            .widget(id!(profile_sigaa_status))
            .set_text(cx, "Abrindo sessão segura do SIGAA…");
        let mut request = HttpRequest::new("sigaa-native://open-login".to_owned(), HttpMethod::GET);
        if let Some((username, password)) = credentials {
            let mut body = username.into_bytes();
            body.push(0);
            body.extend_from_slice(password.as_bytes());
            request.set_body(body);
        }
        cx.http_request(LiveId(SIGAA_WEBVIEW_REQUEST_ID), request);
    }

    fn request_bulletin(&mut self, cx: &mut Cx) {
        if !self.profile_session_confirmed
            || self.login_username.is_empty()
            || self.bulletin_request_pending
        {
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
        self.bulletin_request_pending = true;
        cx.http_request(
            scoped_request_id(SUAP_BULLETIN_REQUEST_ID, self.account_generation),
            request,
        );
    }

    fn request_schedule(&mut self, cx: &mut Cx) {
        if self.login_username.is_empty() || self.schedule_request_pending {
            return;
        }
        self.schedule_request_pending = true;
        let url = format!(
            "{SUAP_ORIGIN}/edu/aluno/{}/?tab=locais_aula_aluno",
            self.login_username
        );
        let mut request = HttpRequest::new(url, HttpMethod::GET);
        request.set_header("X-SUAP-Request".to_owned(), "1".to_owned());
        request.set_header(
            "User-Agent".to_owned(),
            "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36".to_owned(),
        );
        cx.http_request(
            scoped_request_id(SUAP_SCHEDULE_REQUEST_ID, self.account_generation),
            request,
        );
    }

    fn request_notices(&mut self, cx: &mut Cx) {
        if self.notices_request_pending {
            return;
        }
        self.notices_request_pending = true;
        let mut request = HttpRequest::new(
            format!("{SUAP_ORIGIN}/admin/edu/mensagementrada/?tab=tab_todas"),
            HttpMethod::GET,
        );
        request.set_header("X-SUAP-Request".to_owned(), "1".to_owned());
        request.set_header(
            "User-Agent".to_owned(),
            "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36".to_owned(),
        );
        cx.http_request(
            scoped_request_id(SUAP_NOTICES_REQUEST_ID, self.account_generation),
            request,
        );
    }

    fn request_evaluations(&mut self, cx: &mut Cx) {
        if !self.profile_authenticated
            || !self.profile_session_confirmed
            || self.evaluations_request_pending
        {
            return;
        }
        self.evaluations_request_pending = true;
        let mut request = HttpRequest::new(
            format!("{SUAP_ORIGIN}/edu/calendario_avaliacao/"),
            HttpMethod::GET,
        );
        request.set_header("X-SUAP-Request".to_owned(), "1".to_owned());
        request.set_header(
            "User-Agent".to_owned(),
            "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36".to_owned(),
        );
        cx.http_request(
            scoped_request_id(SUAP_EVALUATIONS_REQUEST_ID, self.account_generation),
            request,
        );
    }

    fn request_academic_calendar(&mut self, cx: &mut Cx) {
        if !self.profile_authenticated || !self.profile_session_confirmed {
            self.academic_sync_pending = false;
            return;
        }
        if self.calendar_request_pending {
            return;
        }
        self.calendar_request_pending = true;
        self.calendar_discovery_pending = true;
        self.request_academic_calendar_url(cx, "/");
    }

    fn request_academic_calendar_url(&mut self, cx: &mut Cx, path: &str) {
        let safe_path = if path.starts_with('/') && !path.starts_with("//") {
            path
        } else {
            "/edu/calendarioacademico/"
        };
        self.calendar_page_path = safe_path.to_owned();
        let mut request = HttpRequest::new(format!("{SUAP_ORIGIN}{safe_path}"), HttpMethod::GET);
        request.set_header("X-SUAP-Request".to_owned(), "1".to_owned());
        request.set_header(
            "User-Agent".to_owned(),
            "Mozilla/5.0 (Linux; Android 10; Mobile) AppleWebKit/537.36 Chrome/124.0 Mobile Safari/537.36".to_owned(),
        );
        cx.http_request(
            scoped_request_id(SUAP_ACADEMIC_CALENDAR_REQUEST_ID, self.account_generation),
            request,
        );
    }

    fn retry_academic_calendar_fallback(&mut self, cx: &mut Cx) -> bool {
        let fallback_path = "/edu/calendarioacademico/";
        if self.calendar_page_path == fallback_path {
            return false;
        }
        self.calendar_discovery_pending = false;
        self.request_academic_calendar_url(cx, fallback_path);
        true
    }

    fn advance_academic_sync(&mut self, cx: &mut Cx) {
        if !self.academic_sync_pending
            || self.schedule_request_pending
            || self.notices_request_pending
            || self.evaluations_request_pending
            || self.calendar_request_pending
        {
            return;
        }
        if self.profile_authenticated && self.profile_session_confirmed {
            self.request_evaluations(cx);
        } else {
            self.academic_sync_pending = false;
        }
    }

    fn request_academic_modules(&mut self, cx: &mut Cx) {
        if !self.profile_authenticated || !self.profile_session_confirmed {
            return;
        }
        self.academic_sync_pending = true;
        self.request_schedule(cx);
        self.request_notices(cx);
    }

    fn manual_refresh(&mut self, cx: &mut Cx, module: Option<SyncModule>) {
        if !self.profile_authenticated || !self.profile_session_confirmed {
            self.set_profile_status(cx, "Conecte ao SUAP no Perfil antes de atualizar.");
            return;
        }
        if !manual_refresh_is_allowed(self.last_manual_refresh, Instant::now()) {
            self.set_profile_status(cx, "Aguarde um minuto antes de atualizar novamente.");
            return;
        }
        self.last_manual_refresh = Some(Instant::now());
        match module {
            Some(SyncModule::Schedule) => self.request_schedule(cx),
            Some(SyncModule::Notices) => self.request_notices(cx),
            _ => self.request_bulletin(cx),
        }
        self.set_profile_status(cx, "Atualizando dados do SUAP…");
    }

    fn manual_refresh_evaluations(&mut self, cx: &mut Cx) {
        if !self.profile_authenticated || !self.profile_session_confirmed {
            self.set_profile_status(cx, "Conecte ao SUAP no Perfil antes de atualizar.");
            return;
        }
        if self.evaluations_request_pending {
            self.set_profile_status(cx, "O calendário já está sendo atualizado.");
            return;
        }
        if !manual_refresh_is_allowed(self.last_manual_refresh, Instant::now()) {
            self.set_profile_status(cx, "Aguarde um minuto antes de atualizar novamente.");
            return;
        }
        self.last_manual_refresh = Some(Instant::now());
        self.request_evaluations(cx);
        self.set_profile_status(cx, "Atualizando o calendário de avaliações…");
    }

    fn manual_refresh_academic_calendar(&mut self, cx: &mut Cx) {
        if !self.profile_authenticated || !self.profile_session_confirmed {
            self.set_profile_status(cx, "Conecte ao SUAP no Perfil antes de atualizar.");
            return;
        }
        if self.calendar_request_pending || self.academic_sync_pending {
            self.set_profile_status(cx, "O calendário já está sendo atualizado.");
            return;
        }
        if !manual_refresh_is_allowed(self.last_manual_refresh, Instant::now()) {
            self.set_profile_status(cx, "Aguarde um minuto antes de atualizar novamente.");
            return;
        }
        self.last_manual_refresh = Some(Instant::now());
        self.request_academic_calendar(cx);
        self.set_profile_status(cx, "Atualizando o calendário acadêmico…");
    }

    fn handle_schedule_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.schedule_request_pending = false;
        if !(200..300).contains(&response.status_code) {
            self.set_profile_status(cx, "Horários indisponíveis. O último cache foi mantido.");
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.profile_authenticated = false;
            self.profile_session_confirmed = false;
            self.set_profile_status(
                cx,
                "Sua sessão expirou. Os horários salvos continuam disponíveis.",
            );
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        match parse_schedule(&html) {
            Ok(parsed) => {
                self.demo_mode = false;
                self.schedule_entries = parsed.lessons;
                self.schedule_diaries = parsed.diaries;
                self.render_schedule(cx);
                self.save_schedule_to_cache();
                self.set_profile_status(cx, "Horários atualizados do SUAP.");
            }
            Err(_) => {
                self.set_profile_status(cx, "O formato dos horários mudou. O cache foi mantido.")
            }
        }
    }

    fn handle_notices_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.notices_request_pending = false;
        if !(200..300).contains(&response.status_code) {
            self.set_profile_status(cx, "Avisos indisponíveis. O último cache foi mantido.");
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.profile_authenticated = false;
            self.profile_session_confirmed = false;
            self.set_profile_status(
                cx,
                "Sua sessão expirou. Os avisos salvos continuam disponíveis.",
            );
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        match parse_notices(&html) {
            Ok(notices) => {
                self.demo_mode = false;
                self.notices = notices;
                self.render_notices(cx);
                self.save_notices_to_cache();
                self.set_profile_status(cx, "Avisos atualizados do SUAP.");
            }
            Err(_) => {
                self.set_profile_status(cx, "O formato dos avisos mudou. O cache foi mantido.")
            }
        }
    }

    fn handle_evaluations_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.evaluations_request_pending = false;
        if !(200..300).contains(&response.status_code) {
            self.set_profile_status(
                cx,
                "Calendário de avaliações indisponível. O último cache foi mantido.",
            );
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.profile_authenticated = false;
            self.profile_session_confirmed = false;
            self.set_profile_status(
                cx,
                "Sua sessão expirou. As avaliações salvas continuam disponíveis.",
            );
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        match parse_evaluations(&html) {
            Ok(evaluations) => {
                self.evaluations = evaluations;
                self.render_evaluations(cx);
                self.save_evaluations_to_cache();
                self.set_profile_status(cx, "Calendário de avaliações atualizado do SUAP.");
            }
            Err(_) => self.set_profile_status(
                cx,
                "O formato do calendário mudou. O último cache foi mantido.",
            ),
        }
    }

    fn handle_academic_calendar_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        if !(200..300).contains(&response.status_code) {
            if !self.calendar_discovery_pending && self.retry_academic_calendar_fallback(cx) {
                return;
            }
            self.calendar_request_pending = false;
            self.calendar_discovery_pending = false;
            self.academic_sync_pending = false;
            self.set_profile_status(
                cx,
                "Calendário acadêmico indisponível. O cache foi mantido.",
            );
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.profile_authenticated = false;
            self.profile_session_confirmed = false;
            self.calendar_request_pending = false;
            self.calendar_discovery_pending = false;
            self.academic_sync_pending = false;
            self.set_profile_status(
                cx,
                "Sua sessão expirou. O calendário acadêmico salvo continua disponível.",
            );
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        if self.calendar_discovery_pending {
            self.calendar_discovery_pending = false;
            let path = academic_calendar_path(&html)
                .unwrap_or_else(|| "/edu/calendarioacademico/".to_owned());
            self.request_academic_calendar_url(cx, &path);
            return;
        }
        self.calendar_request_pending = false;
        match parse_academic_calendar(&html, current_utc_year()) {
            Ok(events) => {
                self.academic_events = events;
                self.render_academic_events(cx);
                self.save_academic_events_to_cache();
                self.academic_sync_pending = false;
                self.set_profile_status(cx, "Calendário acadêmico atualizado do SUAP.");
            }
            Err(_) => {
                if self.retry_academic_calendar_fallback(cx) {
                    return;
                }
                self.academic_sync_pending = false;
                self.set_profile_status(
                    cx,
                    "O formato do calendário mudou. O último cache foi mantido.",
                );
            }
        }
    }

    fn handle_network_response(&mut self, cx: &mut Cx, item: &NetworkResponseItem) {
        let request_id = item.request_id;
        match &item.response {
            NetworkResponse::HttpResponse(response) => {
                if request_id == LiveId(SUAP_STORAGE_PATH_REQUEST_ID) {
                    let path = response.get_string_body().unwrap_or_default();
                    self.start_cache_worker(path);
                } else if self.is_current_suap_request(request_id, SUAP_AUTH_REQUEST_ID) {
                    self.handle_auth_response(cx, response);
                } else if self.is_current_suap_request(request_id, SUAP_BULLETIN_REQUEST_ID) {
                    self.handle_bulletin_response(cx, response);
                } else if self.is_current_suap_request(request_id, SUAP_SCHEDULE_REQUEST_ID) {
                    self.handle_schedule_response(cx, response);
                } else if self.is_current_suap_request(request_id, SUAP_NOTICES_REQUEST_ID) {
                    self.handle_notices_response(cx, response);
                } else if self.is_current_suap_request(request_id, SUAP_NOTICE_DETAIL_REQUEST_ID) {
                    self.handle_notice_detail_response(cx, response);
                } else if request_id == LiveId(self.bulletin_export_request_id) {
                    self.handle_bulletin_export_response(cx, response);
                } else if request_id == LiveId(self.subject_download_request_id) {
                    self.handle_subject_download_response(cx, response);
                } else if request_id == LiveId(self.subject_materials_request_id) {
                    self.handle_subject_materials_response(cx, response);
                } else if request_id == LiveId(self.subject_classes_request_id) {
                    self.handle_subject_classes_response(cx, response);
                } else if self.is_current_suap_request(request_id, SUAP_EVALUATIONS_REQUEST_ID) {
                    self.handle_evaluations_response(cx, response);
                } else if self
                    .is_current_suap_request(request_id, SUAP_ACADEMIC_CALENDAR_REQUEST_ID)
                {
                    self.handle_academic_calendar_response(cx, response);
                } else if self.is_current_suap_request(request_id, SUAP_PROFILE_REQUEST_ID) {
                    self.handle_profile_response(cx, response);
                } else if request_id == LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID)
                    || request_id == LiveId(SUAP_CREDENTIAL_STATUS_REQUEST_ID)
                    || request_id == LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID)
                {
                    self.handle_credential_response(cx, request_id, response);
                } else if request_id == LiveId(SIGAA_CREDENTIAL_SAVE_REQUEST_ID)
                    || request_id == LiveId(SIGAA_CREDENTIAL_STATUS_REQUEST_ID)
                    || request_id == LiveId(SIGAA_CREDENTIAL_LOGIN_LOAD_REQUEST_ID)
                    || request_id == LiveId(SIGAA_MEAL_CREDENTIAL_LOAD_REQUEST_ID)
                {
                    self.handle_sigaa_credential_response(cx, request_id, response);
                } else if request_id == LiveId(SIGAA_MEALS_REQUEST_ID) {
                    self.handle_sigaa_meals_response(cx, response);
                } else if self.is_current_suap_request(request_id, SUAP_WEBVIEW_REQUEST_ID) {
                    self.suap_webview_login_pending = false;
                    if response.status_code == 200 {
                        self.record_suap_diagnostic(cx, "webview_login_confirmed");
                        if self.login_username.is_empty() {
                            self.set_profile_status(
                                cx,
                                "Informe sua matrícula no Perfil para carregar os dados.",
                            );
                        } else {
                            self.set_cache_scope_for_registration(cx, &self.login_username.clone());
                            self.profile_authenticated = true;
                            self.profile_session_confirmed = false;
                            self.demo_mode = false;
                            self.refresh_profile(cx);
                            self.request_profile_data(cx);
                        }
                    } else if response.status_code == 401 {
                        self.record_suap_diagnostic(cx, "webview_credentials_rejected");
                        self.set_profile_status(
                            cx,
                            "O SUAP recusou as credenciais. Revise matrícula e senha no Perfil.",
                        );
                    } else if response.status_code == 499 {
                        self.record_suap_diagnostic(cx, "webview_login_cancelled");
                        self.set_profile_status(cx, "A autenticação oficial foi cancelada.");
                    } else {
                        self.record_suap_diagnostic(cx, "webview_login_unconfirmed");
                        self.set_profile_status(
                            cx,
                            "O SUAP não confirmou a autenticação. Consulte o diagnóstico do app.",
                        );
                    }
                } else if request_id == LiveId(SIGAA_WEBVIEW_REQUEST_ID) {
                    self.sigaa_login_pending = false;
                    self.sigaa_session_authenticated = response.status_code == 200;
                    self.ui.widget(id!(profile_sigaa_status)).set_text(
                        cx,
                        if self.sigaa_session_authenticated {
                            "Sessão SIGAA reconhecida neste dispositivo."
                        } else if response.status_code == 401 {
                            "O SIGAA recusou as credenciais salvas. Revise-as no Perfil."
                        } else {
                            "Conexão cancelada; nenhuma sessão foi confirmada."
                        },
                    );
                    self.ui.widget(id!(profile_sigaa_login_button)).set_text(
                        cx,
                        if self.sigaa_session_authenticated {
                            "Abrir sessão do SIGAA"
                        } else {
                            "Entrar no SIGAA oficial"
                        },
                    );
                }
                if self.is_current_suap_request(request_id, SUAP_BULLETIN_REQUEST_ID) {
                    self.request_academic_modules(cx);
                } else if self.is_current_suap_request(request_id, SUAP_PROFILE_REQUEST_ID) {
                    if self.profile_authenticated && self.student_profile.is_some() {
                        self.request_bulletin(cx);
                    }
                } else if self.is_current_suap_request(request_id, SUAP_SCHEDULE_REQUEST_ID)
                    || self.is_current_suap_request(request_id, SUAP_NOTICES_REQUEST_ID)
                {
                    self.advance_academic_sync(cx);
                } else if self.is_current_suap_request(request_id, SUAP_EVALUATIONS_REQUEST_ID) {
                    self.evaluations_request_pending = false;
                    if self.academic_sync_pending {
                        self.request_academic_calendar(cx);
                    }
                }
            }
            NetworkResponse::HttpRequestError(_) => {
                if self.is_current_suap_request(request_id, SUAP_AUTH_REQUEST_ID) {
                    self.record_suap_diagnostic(
                        cx,
                        if self.login_post_submitted {
                            "login_http_post_failed"
                        } else {
                            "login_http_get_failed"
                        },
                    );
                    self.login_flow = None;
                    self.login_post_submitted = false;
                    self.set_profile_status(
                        cx,
                        "Não foi possível conectar ao SUAP. Verifique a internet.",
                    );
                    self.ui
                        .widget(id!(profile_official_login_button))
                        .set_visible(cx, true);
                } else if self.is_current_suap_request(request_id, SUAP_WEBVIEW_REQUEST_ID) {
                    self.suap_webview_login_pending = false;
                    self.login_flow = None;
                    self.record_suap_diagnostic(cx, "webview_open_failed");
                    self.set_profile_status(
                        cx,
                        "Não foi possível abrir o login seguro do SUAP. Consulte o diagnóstico do app.",
                    );
                } else if self.is_current_suap_request(request_id, SUAP_PROFILE_REQUEST_ID) {
                    self.profile_request_pending = false;
                    self.record_suap_diagnostic(cx, "profile_request_failed");
                    self.set_profile_status(
                        cx,
                        "Perfil indisponível. Os dados anteriores foram mantidos.",
                    );
                } else if self.is_current_suap_request(request_id, SUAP_BULLETIN_REQUEST_ID) {
                    self.bulletin_request_pending = false;
                    self.record_suap_diagnostic(cx, "bulletin_request_failed");
                    self.set_profile_status(
                        cx,
                        "Boletim indisponível. O perfil carregado permanece na tela.",
                    );
                } else if self.is_current_suap_request(request_id, SUAP_SCHEDULE_REQUEST_ID) {
                    self.schedule_request_pending = false;
                    self.set_profile_status(
                        cx,
                        "Não foi possível atualizar os horários. O cache foi mantido.",
                    );
                } else if self.is_current_suap_request(request_id, SUAP_NOTICES_REQUEST_ID) {
                    self.notices_request_pending = false;
                    self.set_profile_status(
                        cx,
                        "Não foi possível atualizar os avisos. O cache foi mantido.",
                    );
                } else if self.is_current_suap_request(request_id, SUAP_NOTICE_DETAIL_REQUEST_ID) {
                    self.notice_detail_request_pending = false;
                    self.ui.widget(id!(notices_detail_content)).set_text(
                        cx,
                        "Não foi possível carregar o aviso. O resumo permanece disponível.",
                    );
                } else if request_id == LiveId(self.bulletin_export_request_id) {
                    self.bulletin_export_pending = false;
                    self.ui
                        .widget(id!(bulletin_export_status))
                        .set_text(cx, "Falha de conexão. Tente exportar o PDF novamente.");
                } else if request_id == LiveId(self.subject_download_request_id) {
                    self.subject_download_request_pending = false;
                    self.ui
                        .widget(if self.document_download_is_notice_attachment {
                            id!(notice_attachment_status)
                        } else {
                            id!(subject_materials_status)
                        })
                        .set_text(cx, "Falha de conexão. Tente baixar novamente.");
                    self.document_download_is_notice_attachment = false;
                } else if request_id == LiveId(self.subject_materials_request_id) {
                    self.subject_materials_request_pending = false;
                    self.ui
                        .widget(id!(subject_materials_status))
                        .set_text(cx, "Falha de conexão. Os materiais salvos foram mantidos.");
                } else if request_id == LiveId(self.subject_classes_request_id) {
                    self.subject_classes_request_pending = false;
                    self.ui.widget(id!(subject_materials_status)).set_text(
                        cx,
                        "Falha de conexão. O histórico de aulas salvo foi mantido.",
                    );
                } else if self.is_current_suap_request(request_id, SUAP_EVALUATIONS_REQUEST_ID) {
                    self.evaluations_request_pending = false;
                    self.set_profile_status(
                        cx,
                        "Não foi possível atualizar as avaliações. O cache foi mantido.",
                    );
                } else if self
                    .is_current_suap_request(request_id, SUAP_ACADEMIC_CALENDAR_REQUEST_ID)
                {
                    if self.retry_academic_calendar_fallback(cx) {
                        return;
                    }
                    self.calendar_request_pending = false;
                    self.calendar_discovery_pending = false;
                    self.academic_sync_pending = false;
                    self.set_profile_status(
                        cx,
                        "Não foi possível atualizar o calendário acadêmico. O cache foi mantido.",
                    );
                } else if request_id == LiveId(SUAP_STORAGE_PATH_REQUEST_ID) {
                    // The app remains usable with its in-memory demonstration if local storage is unavailable.
                } else if self.is_current_suap_request(request_id, SUAP_WEBVIEW_REQUEST_ID) {
                    self.set_profile_status(cx, "Não foi possível abrir a autenticação oficial.");
                } else if request_id == LiveId(SIGAA_MEALS_REQUEST_ID) {
                    self.sigaa_meal_request_pending = false;
                    self.sigaa_meal_confirm_pending = false;
                    self.sigaa_meal_options_current = false;
                    self.render_sigaa_meal_options(cx);
                    self.ui.widget(id!(sigaa_meal_status)).set_text(
                        cx,
                        "Falha de conexão com o SIGAA. As opções anteriores foram mantidas.",
                    );
                } else if request_id == LiveId(SIGAA_MEAL_CREDENTIAL_LOAD_REQUEST_ID) {
                    self.sigaa_meal_credential_load_pending = false;
                    self.sigaa_meal_confirm_pending = false;
                    self.sigaa_meal_options_current = false;
                    self.render_sigaa_meal_options(cx);
                    self.ui
                        .widget(id!(sigaa_meal_status))
                        .set_text(cx, "Não foi possível ler as credenciais SIGAA protegidas.");
                } else if request_id == LiveId(SIGAA_WEBVIEW_REQUEST_ID) {
                    self.sigaa_login_pending = false;
                    self.sigaa_session_authenticated = false;
                    self.ui
                        .widget(id!(profile_sigaa_status))
                        .set_text(cx, "Não foi possível abrir o SIGAA. Tente novamente.");
                } else if request_id == LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID)
                    || request_id == LiveId(SUAP_CREDENTIAL_STATUS_REQUEST_ID)
                    || request_id == LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID)
                {
                    self.handle_credential_request_error(cx, request_id);
                } else if request_id == LiveId(SIGAA_CREDENTIAL_SAVE_REQUEST_ID) {
                    self.sigaa_credential_save_pending = false;
                    self.sigaa_password.clear();
                    self.ui
                        .text_input(id!(profile_sigaa_password_input))
                        .set_text(cx, "");
                    self.ui
                        .widget(id!(profile_sigaa_credentials_status))
                        .set_text(cx, "Não foi possível salvar as credenciais com segurança.");
                } else if request_id == LiveId(SIGAA_CREDENTIAL_STATUS_REQUEST_ID) {
                    self.sigaa_credential_status_pending = false;
                    self.sigaa_credentials_saved = false;
                    self.ui
                        .widget(id!(profile_sigaa_credentials_status))
                        .set_text(
                            cx,
                            "O armazenamento protegido do Android está indisponível.",
                        );
                } else if request_id == LiveId(SIGAA_CREDENTIAL_LOGIN_LOAD_REQUEST_ID) {
                    self.sigaa_login_credential_load_pending = false;
                    self.sigaa_login_pending = false;
                    self.ui
                        .widget(id!(profile_sigaa_status))
                        .set_text(cx, "Não foi possível ler as credenciais SIGAA protegidas.");
                }
                if self.is_current_suap_request(request_id, SUAP_BULLETIN_REQUEST_ID) {
                    self.request_academic_modules(cx);
                } else if self.is_current_suap_request(request_id, SUAP_PROFILE_REQUEST_ID) {
                    if self.profile_authenticated && self.student_profile.is_some() {
                        self.request_bulletin(cx);
                    }
                } else if self.is_current_suap_request(request_id, SUAP_SCHEDULE_REQUEST_ID)
                    || self.is_current_suap_request(request_id, SUAP_NOTICES_REQUEST_ID)
                {
                    self.advance_academic_sync(cx);
                } else if self.is_current_suap_request(request_id, SUAP_EVALUATIONS_REQUEST_ID)
                    && self.academic_sync_pending
                {
                    self.request_academic_calendar(cx);
                }
            }
            _ => {}
        }
    }

    fn handle_auth_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        let final_url = suap_response_url(response, "/accounts/login/");
        let body = response.get_string_body().unwrap_or_default();
        self.record_suap_diagnostic(
            cx,
            if self.login_post_submitted {
                "login_http_post_response"
            } else {
                "login_http_get_response"
            },
        );
        let page = AuthPage::new(response.status_code, final_url, body);
        let Some(flow) = self.login_flow.as_mut() else {
            self.record_suap_diagnostic(cx, "login_response_ignored");
            return;
        };
        let flow_result = flow.accept_response(page);
        match flow_result {
            Ok(Some(request)) => {
                if request.method() == AuthMethod::Post {
                    self.record_suap_diagnostic(cx, "login_csrf_accepted");
                }
                self.send_auth_request(cx, request);
            }
            Ok(None) => {
                self.login_flow = None;
                self.login_post_submitted = false;
                self.record_suap_diagnostic(cx, "login_http_authenticated");
                self.profile_authenticated = true;
                self.profile_session_confirmed = false;
                self.demo_mode = false;
                self.refresh_profile(cx);
                self.request_profile_data(cx);
            }
            Err(error) => {
                let post_submitted = self.login_post_submitted;
                self.login_flow = None;
                self.login_post_submitted = false;
                self.record_suap_diagnostic(cx, auth_error_diagnostic(error, post_submitted));
                self.set_profile_status(cx, error.user_message());
                self.ui
                    .widget(id!(profile_official_login_button))
                    .set_visible(cx, true);
            }
        }
    }

    fn handle_bulletin_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.bulletin_request_pending = false;
        if !(200..300).contains(&response.status_code) {
            self.record_suap_diagnostic(cx, "bulletin_http_failed");
            self.set_profile_status(cx, "O SUAP não conseguiu carregar o boletim.");
            return;
        }
        let final_url = suap_response_url(response, "/");
        if !suap_integrations::auth::is_official_suap_url(&final_url)
            || final_url.contains("/accounts/login")
        {
            self.profile_authenticated = false;
            self.profile_session_confirmed = false;
            self.record_suap_diagnostic(cx, "bulletin_redirected_to_login");
            self.set_profile_status(
                cx,
                "Sua sessão expirou. Salve as credenciais e role para conectar novamente.",
            );
            return;
        }
        let html = response.get_string_body().unwrap_or_default();
        match suap_integrations::bulletin::parse_subjects(&html) {
            Ok(subjects) => {
                self.record_suap_diagnostic(cx, "bulletin_parsed");
                self.bulletin_metrics = suap_integrations::bulletin::parse_bulletin_metrics(&html);
                self.bulletin_metrics_network_loaded = true;
                if let (Some(sender), Some(scope)) = (&self.cache_sender, &self.cache_scope) {
                    let _ = sender.send(CacheCommand::SaveBulletinMetrics(
                        scope.clone(),
                        self.bulletin_metrics.clone(),
                    ));
                }
                self.apply_subjects(cx, &subjects);
                self.demo_mode = false;
                self.ui.widget(id!(home_demo_badge)).set_visible(cx, false);
                self.ui
                    .widget(id!(bulletin_demo_badge))
                    .set_visible(cx, false);
                self.save_subjects_to_cache(&subjects);
                self.set_profile_status(cx, "Dados acadêmicos atualizados do SUAP.");
            }
            Err(error) => {
                self.record_suap_diagnostic(cx, "bulletin_parse_failed");
                let reason = match error {
                    suap_integrations::bulletin::BulletinParseError::TableNotFoundOrEmpty => {
                        "bulletin_parse_table_missing"
                    }
                    suap_integrations::bulletin::BulletinParseError::NoValidSubjects => {
                        "bulletin_parse_no_valid_subjects"
                    }
                    suap_integrations::bulletin::BulletinParseError::IncompleteSubjectRow {
                        ..
                    } => "bulletin_parse_incomplete_row",
                    suap_integrations::bulletin::BulletinParseError::MissingSubjectName {
                        ..
                    } => "bulletin_parse_subject_name_missing",
                };
                self.record_suap_diagnostic(cx, reason);
                self.set_profile_status(
                    cx,
                    "O formato do boletim mudou. Os dados exibidos foram mantidos.",
                );
            }
        }
    }

    fn apply_subjects(&mut self, cx: &mut Cx, incoming: &[suap_domain::Subject]) {
        let subjects = if incoming.is_empty() {
            Vec::new()
        } else {
            suap_domain::merge_subjects(&self.subject_entries, incoming)
        };
        self.subject_entries = subjects.clone();
        if subjects.is_empty() {
            self.selected_subject_index = 0;
        } else if self.selected_subject_index >= subjects.len() {
            self.selected_subject_index = subjects.len() - 1;
        }
        self.render_subject_content_selection(cx);
        self.render_bulletin_statistics(cx);
        let statistics = suap_domain::calculate_statistics(
            &subjects,
            self.bulletin_metrics.global_frequency.as_deref(),
            self.bulletin_metrics.global_absences.as_deref(),
            self.bulletin_metrics.total_classes.as_deref(),
            self.bulletin_metrics.passed_classes.as_deref(),
        );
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

        for index in 0..3 {
            let is_favorite = subjects
                .get(index)
                .is_some_and(|subject| subject.is_favorite);
            self.ui
                .widget(match index {
                    0 => id!(subject_1_favorite_button),
                    1 => id!(subject_2_favorite_button),
                    _ => id!(subject_3_favorite_button),
                })
                .set_text(
                    cx,
                    if is_favorite {
                        "Favoritada"
                    } else {
                        "Favoritar"
                    },
                );
            if let Some(subject) = subjects.get(index) {
                name_widgets[index].set_text(cx, &subject.name);
                let average = statistics.subjects[index]
                    .average
                    .map(|value| suap_domain::format_grade(Some(value)))
                    .unwrap_or_else(|| "—".to_owned())
                    .replace('.', ",");
                let absences = subject.absences.as_deref().unwrap_or("—");
                let summary = format!("Média {average}  ·  {absences} faltas");
                summary_widgets[index].set_text(cx, &summary);
            } else {
                name_widgets[index].set_text(cx, "");
                summary_widgets[index].set_text(cx, "");
            }
        }
        let remaining_subjects = remaining_subjects_content(&subjects);
        self.ui
            .widget(id!(bulletin_remaining_subjects))
            .set_text(cx, &remaining_subjects);
    }

    fn render_bulletin_statistics(&mut self, cx: &mut Cx) {
        let statistics = suap_domain::calculate_statistics(
            &self.subject_entries,
            self.bulletin_metrics.global_frequency.as_deref(),
            self.bulletin_metrics.global_absences.as_deref(),
            self.bulletin_metrics.total_classes.as_deref(),
            self.bulletin_metrics.passed_classes.as_deref(),
        );
        self.ui
            .widget(id!(bulletin_statistics_summary))
            .set_text(cx, &bulletin_statistics_content(&statistics));
        self.ui.widget(id!(bulletin_statistics_details)).set_text(
            cx,
            &bulletin_statistics_details_content(&statistics, &self.bulletin_metrics),
        );
    }

    fn export_bulletin_pdf(&mut self, cx: &mut Cx) {
        if self.demo_mode || self.subject_entries.is_empty() {
            self.ui
                .widget(id!(bulletin_export_status))
                .set_text(cx, "Carregue um boletim real antes de exportar.");
            return;
        }
        if self.bulletin_export_pending {
            return;
        }
        let content = bulletin_export_content(&self.subject_entries, &self.bulletin_metrics);
        if content.len() > 60_000 {
            self.ui
                .widget(id!(bulletin_export_status))
                .set_text(cx, "O boletim é grande demais para exportar.");
            return;
        }
        let mut request = HttpRequest::new(
            "suap-native://documents/export-bulletin".to_owned(),
            HttpMethod::GET,
        );
        request.set_body(content.into_bytes());
        self.bulletin_export_pending = true;
        self.bulletin_export_serial = self.bulletin_export_serial.wrapping_add(1);
        let request_id = scoped_request_id(
            SUAP_BULLETIN_EXPORT_REQUEST_ID,
            self.account_generation
                .wrapping_add(self.bulletin_export_serial),
        );
        self.bulletin_export_request_id = request_id.0;
        self.ui
            .widget(id!(bulletin_export_status))
            .set_text(cx, "Preparando o PDF…");
        cx.http_request(request_id, request);
    }

    fn handle_bulletin_export_response(&mut self, cx: &mut Cx, response: &HttpResponse) {
        self.bulletin_export_pending = false;
        let status = if response.status_code == 200 {
            response
                .get_string_body()
                .unwrap_or_else(|| "PDF salvo em Downloads/SUAP.".to_owned())
        } else {
            "Não foi possível criar o PDF. Tente novamente.".to_owned()
        };
        self.ui
            .widget(id!(bulletin_export_status))
            .set_text(cx, &status);
    }

    fn toggle_favorite(&mut self, cx: &mut Cx, index: usize) {
        let Some((subject_id, is_favorite)) =
            toggle_subject_favorite(&mut self.subject_entries, index)
        else {
            return;
        };
        let button = match index {
            0 => id!(subject_1_favorite_button),
            1 => id!(subject_2_favorite_button),
            _ => id!(subject_3_favorite_button),
        };
        self.ui.widget(button).set_text(
            cx,
            if is_favorite {
                "Favoritada"
            } else {
                "Favoritar"
            },
        );
        if let (Some(sender), Some(scope)) = (&self.cache_sender, &self.cache_scope) {
            let _ = sender.send(CacheCommand::SetFavorite(
                scope.clone(),
                subject_id,
                is_favorite,
            ));
        }
        self.set_profile_status(
            cx,
            if is_favorite {
                "Disciplina adicionada aos favoritos."
            } else {
                "Disciplina removida dos favoritos."
            },
        );
    }

    fn handle_touch_scroll(&mut self, cx: &mut Cx, event: &Event) {
        let Event::TouchUpdate(update) = event else {
            return;
        };

        for touch in &update.touches {
            match touch.state {
                TouchState::Start if self.scroll_touch.is_none() => {
                    let page = if self.subject_materials_page_open {
                        self.ui.widget(id!(subject_materials_page))
                    } else {
                        match self.active_page {
                            1 => self.ui.widget(id!(grades_page)),
                            2 => self.ui.widget(id!(schedule_page)),
                            3 => self.ui.widget(id!(notices_page)),
                            4 => self.ui.widget(id!(profile_page)),
                            _ => self.ui.widget(id!(home_page)),
                        }
                    };
                    let touches_bottom_navigation = [
                        id!(tab_home),
                        id!(tab_grades),
                        id!(tab_schedule),
                        id!(tab_notices),
                        id!(tab_profile),
                    ]
                    .into_iter()
                    .any(|tab| self.ui.widget(tab).area().rect(cx).contains(touch.abs));
                    // On Android the ScrollYView's hit rectangle can lag a frame
                    // after changing tabs. Capture the gesture on any visible page
                    // outside the fixed navigation so the app-level touch-to-scroll
                    // bridge still moves long Profile content on real devices.
                    if page.visible() && !touches_bottom_navigation {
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
        if let Ok(subjects) = suap_integrations::bulletin::parse_subjects(DEMO_BULLETIN) {
            self.apply_subjects(cx, &subjects);
        }
        self.demo_mode = true;
        self.ui
            .text_input(id!(profile_password_input))
            .set_is_password(cx, true);
        self.ui
            .text_input(id!(profile_sigaa_password_input))
            .set_is_password(cx, true);
        self.ui
            .widget(id!(profile_official_login_button))
            .set_visible(cx, true);
        self.profile_censored = true;
        self.refresh_profile(cx);
        self.render_academic_agenda(cx);
        self.request_credential_status(cx);
        self.request_sigaa_credential_status(cx);
        self.request_cache_directory(cx);
        cx.redraw_all();
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let connect_account_clicked = self.ui.button(id!(connect_account_button)).clicked(actions);
        let refresh_schedule_clicked = self
            .ui
            .button(id!(schedule_refresh_button))
            .clicked(actions);
        let refresh_notices_clicked = self.ui.button(id!(notices_refresh_button)).clicked(actions);
        let open_latest_notice_clicked = self
            .ui
            .button(id!(notices_open_first_button))
            .clicked(actions);
        let previous_notice_clicked = self.ui.button(id!(notice_previous_button)).clicked(actions);
        let next_notice_clicked = self.ui.button(id!(notice_next_button)).clicked(actions);
        let previous_notice_attachment_clicked = self
            .ui
            .button(id!(notice_attachment_previous_button))
            .clicked(actions);
        let next_notice_attachment_clicked = self
            .ui
            .button(id!(notice_attachment_next_button))
            .clicked(actions);
        let download_notice_attachment_clicked = self
            .ui
            .button(id!(notice_attachment_download_button))
            .clicked(actions);
        let save_teacher_contact_clicked = self
            .ui
            .button(id!(teacher_contact_save_button))
            .clicked(actions);
        let delete_teacher_contact_clicked = self
            .ui
            .button(id!(teacher_contact_delete_button))
            .clicked(actions);
        let previous_subject_clicked = self
            .ui
            .button(id!(subject_previous_button))
            .clicked(actions);
        let next_subject_clicked = self.ui.button(id!(subject_next_button)).clicked(actions);
        let open_subject_content_clicked = self
            .ui
            .button(id!(subject_open_content_button))
            .clicked(actions);
        let back_from_subject_materials_clicked = self
            .ui
            .button(id!(subject_materials_back_button))
            .clicked(actions);
        let refresh_subject_materials_clicked = self
            .ui
            .button(id!(subject_materials_refresh_button))
            .clicked(actions);
        let previous_material_clicked = self
            .ui
            .button(id!(subject_material_previous_button))
            .clicked(actions);
        let next_material_clicked = self
            .ui
            .button(id!(subject_material_next_button))
            .clicked(actions);
        let download_material_clicked = self
            .ui
            .button(id!(subject_material_download_button))
            .clicked(actions);
        let refresh_evaluations_clicked = self
            .ui
            .button(id!(evaluations_refresh_button))
            .clicked(actions);
        let refresh_academic_calendar_clicked = self
            .ui
            .button(id!(academic_calendar_refresh_button))
            .clicked(actions);
        let previous_calendar_month_clicked = self
            .ui
            .button(id!(calendar_month_previous_button))
            .clicked(actions);
        let next_calendar_month_clicked = self
            .ui
            .button(id!(calendar_month_next_button))
            .clicked(actions);
        let favorite_first_clicked = self
            .ui
            .button(id!(subject_1_favorite_button))
            .clicked(actions);
        let favorite_second_clicked = self
            .ui
            .button(id!(subject_2_favorite_button))
            .clicked(actions);
        let favorite_third_clicked = self
            .ui
            .button(id!(subject_3_favorite_button))
            .clicked(actions);
        let export_bulletin_clicked = self.ui.button(id!(bulletin_export_button)).clicked(actions);
        if refresh_schedule_clicked {
            self.manual_refresh(cx, Some(SyncModule::Schedule));
        }
        if refresh_notices_clicked {
            self.manual_refresh(cx, Some(SyncModule::Notices));
        }
        if open_latest_notice_clicked {
            self.open_latest_notice_detail(cx);
        }
        if previous_notice_clicked {
            self.step_notice_detail(cx, -1);
        }
        if next_notice_clicked {
            self.step_notice_detail(cx, 1);
        }
        if previous_notice_attachment_clicked {
            self.step_notice_attachment(cx, -1);
        }
        if next_notice_attachment_clicked {
            self.step_notice_attachment(cx, 1);
        }
        if download_notice_attachment_clicked {
            self.download_selected_notice_attachment(cx);
        }
        if save_teacher_contact_clicked {
            self.save_teacher_contact(cx);
        }
        if delete_teacher_contact_clicked {
            self.delete_teacher_contact(cx);
        }
        if previous_subject_clicked {
            self.step_subject_selection(cx, -1);
        }
        if next_subject_clicked {
            self.step_subject_selection(cx, 1);
        }
        if open_subject_content_clicked {
            self.open_subject_materials(cx);
        }
        if back_from_subject_materials_clicked {
            self.close_subject_materials(cx);
        }
        if refresh_subject_materials_clicked {
            self.fetch_subject_materials(cx);
            self.fetch_subject_classes(cx);
        }
        if previous_material_clicked {
            self.step_material_selection(cx, -1);
        }
        if next_material_clicked {
            self.step_material_selection(cx, 1);
        }
        if download_material_clicked {
            self.download_selected_material(cx);
        }
        if refresh_evaluations_clicked {
            self.manual_refresh_evaluations(cx);
        }
        if refresh_academic_calendar_clicked {
            self.manual_refresh_academic_calendar(cx);
        }
        if previous_calendar_month_clicked {
            self.step_calendar_month(cx, -1);
        }
        if next_calendar_month_clicked {
            self.step_calendar_month(cx, 1);
        }
        if favorite_first_clicked {
            self.toggle_favorite(cx, 0);
        }
        if favorite_second_clicked {
            self.toggle_favorite(cx, 1);
        }
        if favorite_third_clicked {
            self.toggle_favorite(cx, 2);
        }
        if export_bulletin_clicked {
            self.export_bulletin_pdf(cx);
        }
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
        if let Some(username) = self
            .ui
            .text_input(id!(profile_sigaa_username_input))
            .changed(actions)
        {
            self.sigaa_username = username;
        }
        if let Some(password) = self
            .ui
            .text_input(id!(profile_sigaa_password_input))
            .changed(actions)
        {
            self.sigaa_password = password;
        }
        let paste_suap_username_clicked = self
            .ui
            .button(id!(profile_username_paste_button))
            .clicked(actions);
        let paste_suap_password_clicked = self
            .ui
            .button(id!(profile_password_paste_button))
            .clicked(actions);
        let paste_sigaa_username_clicked = self
            .ui
            .button(id!(profile_sigaa_username_paste_button))
            .clicked(actions);
        let paste_sigaa_password_clicked = self
            .ui
            .button(id!(profile_sigaa_password_paste_button))
            .clicked(actions);
        if paste_suap_username_clicked {
            #[cfg(target_os = "android")]
            {
                self.record_suap_diagnostic(cx, "clipboard_paste_requested_suap_username");
                self.ui
                    .text_input(id!(profile_username_input))
                    .set_key_focus(cx);
                cx.paste_from_clipboard();
            }
        }
        if paste_suap_password_clicked {
            #[cfg(target_os = "android")]
            {
                self.record_suap_diagnostic(cx, "clipboard_paste_requested_suap_password");
                self.ui
                    .text_input(id!(profile_password_input))
                    .set_key_focus(cx);
                cx.paste_from_clipboard();
            }
        }
        if paste_sigaa_username_clicked {
            #[cfg(target_os = "android")]
            {
                self.record_suap_diagnostic(cx, "clipboard_paste_requested_sigaa_username");
                self.ui
                    .text_input(id!(profile_sigaa_username_input))
                    .set_key_focus(cx);
                cx.paste_from_clipboard();
            }
        }
        if paste_sigaa_password_clicked {
            #[cfg(target_os = "android")]
            {
                self.record_suap_diagnostic(cx, "clipboard_paste_requested_sigaa_password");
                self.ui
                    .text_input(id!(profile_sigaa_password_input))
                    .set_key_focus(cx);
                cx.paste_from_clipboard();
            }
        }
        if let Some(name) = self
            .ui
            .text_input(id!(teacher_contact_name_input))
            .changed(actions)
        {
            self.teacher_contact_name = name;
        }
        if let Some(email) = self
            .ui
            .text_input(id!(teacher_contact_email_input))
            .changed(actions)
        {
            self.teacher_contact_email = email;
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
        if self
            .ui
            .button(id!(profile_sigaa_login_button))
            .clicked(actions)
        {
            self.open_official_sigaa_login(cx);
        }
        if self
            .ui
            .button(id!(profile_sigaa_save_button))
            .clicked(actions)
        {
            self.save_sigaa_credentials(cx);
        }
        let meal_option_buttons = [
            id!(sigaa_meal_option_0),
            id!(sigaa_meal_option_1),
            id!(sigaa_meal_option_2),
            id!(sigaa_meal_option_3),
            id!(sigaa_meal_option_4),
            id!(sigaa_meal_option_5),
            id!(sigaa_meal_option_6),
            id!(sigaa_meal_option_7),
            id!(sigaa_meal_option_8),
            id!(sigaa_meal_option_9),
            id!(sigaa_meal_option_10),
            id!(sigaa_meal_option_11),
            id!(sigaa_meal_option_12),
            id!(sigaa_meal_option_13),
            id!(sigaa_meal_option_14),
            id!(sigaa_meal_option_15),
            id!(sigaa_meal_option_16),
            id!(sigaa_meal_option_17),
            id!(sigaa_meal_option_18),
            id!(sigaa_meal_option_19),
            id!(sigaa_meal_option_20),
            id!(sigaa_meal_option_21),
            id!(sigaa_meal_option_22),
            id!(sigaa_meal_option_23),
            id!(sigaa_meal_option_24),
            id!(sigaa_meal_option_25),
            id!(sigaa_meal_option_26),
            id!(sigaa_meal_option_27),
            id!(sigaa_meal_option_28),
            id!(sigaa_meal_option_29),
            id!(sigaa_meal_option_30),
        ];
        if let Some(index) = meal_option_buttons
            .into_iter()
            .position(|button_id| self.ui.button(button_id).clicked(actions))
        {
            if let Some(option) = self.sigaa_meal_options.get_mut(index) {
                if !option.disabled {
                    option.checked = !option.checked;
                    self.render_sigaa_meal_options(cx);
                }
            }
        }
        if self
            .ui
            .button(id!(sigaa_meals_load_button))
            .clicked(actions)
        {
            self.request_sigaa_meal_credentials(cx, false);
        }
        if self
            .ui
            .button(id!(sigaa_meals_confirm_button))
            .clicked(actions)
        {
            self.request_sigaa_meal_credentials(cx, true);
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
            self.subject_materials_page_open = false;
            self.scroll_touch = None;
            if selected == 4 {
                self.profile_login_trigger.begin_profile_visit();
                self.profile_credential_hint_shown = false;
                self.profile_scroll_diagnostic_logged = false;
                self.profile_scroll_block_reason_logged = false;
                self.record_suap_diagnostic(cx, "profile_opened");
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
            self.ui
                .widget(id!(subject_materials_page))
                .set_visible(cx, false);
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
        if matches!(event, Event::Signal) {
            self.drain_cache_events(cx);
        }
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
        assert!(!trigger.on_scroll(true, 23.0, true));
        assert!(trigger.on_scroll(true, 1.0, true));
        assert!(!trigger.on_scroll(true, 40.0, true));
        trigger.begin_profile_visit();
        assert!(trigger.on_scroll(true, 24.0, true));
    }

    #[test]
    fn does_not_trigger_when_profile_is_not_active() {
        let mut trigger = ProfileLoginTrigger::default();
        assert!(!trigger.on_scroll(false, 1.0, true));
    }
}
