use makepad_widgets::*;

live_design! {
    import makepad_widgets::base::*;
    import makepad_widgets::theme::*;

    App = {{App}} {
        ui: <Root> {
            main_window = <Window> {
                window: {
                    title: "SUAP IFAL"
                    inner_size: (400, 800)
                }
                body = <View> {
                    width: Fill
                    height: Fill
                    flow: Down
                    spacing: 16
                    padding: 24
                    show_bg: true
                    draw_bg: { color: #f4f7f6 }

                    <Label> {
                        text: "SUAP IFAL"
                        draw_text: { color: #123d36 }
                        text_style: { font_size: 28 }
                    }
                    <Label> {
                        text: "Assistente acadêmico"
                        draw_text: { color: #53645f }
                        text_style: { font_size: 16 }
                    }
                    <View> {
                        width: Fill
                        height: Fit
                        flow: Down
                        spacing: 8
                        padding: 18
                        show_bg: true
                        draw_bg: { color: #ffffff }

                        <Label> {
                            text: "Boletim"
                            draw_text: { color: #123d36 }
                            text_style: { font_size: 20 }
                        }
                        <Label> {
                            text: "Entre para carregar suas notas e frequência."
                            draw_text: { color: #53645f }
                            text_style: { font_size: 14 }
                        }
                    }
                    <Label> {
                        text: "Versão inicial em desenvolvimento"
                        draw_text: { color: #53645f }
                        text_style: { font_size: 13 }
                    }
                }
            }
        }
    }
}

impl LiveRegister for App {
    fn live_register(cx: &mut Cx) {
        makepad_widgets::live_design(cx);
        live_design(cx);
    }
}

app_main!(App);

#[derive(Live, LiveHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
}

impl AppMain for App {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}

#[cfg(not(target_os = "android"))]
fn main() {
    app_main();
}
