use crate::shortcuts;
use gpui_kit::{App, Context, Window, component::button::ButtonVariants, prelude::*};

use super::{preferences, workflow};
use crate::{
    components::{
        TextRole, button, column, prepare_window, row, text, window_frame, window_options,
    },
    state::use_theme,
    theme::{RgbExt, spacing},
};

const COMPLETE: &str = "rsx-onboarding-complete";

pub(super) fn show_once(cx: &mut App) {
    if preferences::read(COMPLETE).is_ok_and(|contents| contents == "1") {
        return;
    }
    let options = window_options("Bem-vindo ao RSX", 560., 373., cx);
    match gpui_kit::open_window(options, cx, |window, cx| {
        prepare_window("Bem-vindo ao RSX", window);
        window.on_window_should_close(cx, |_, _| {
            complete();
            true
        });
        cx.new(|_| Welcome)
    }) {
        Ok(_) => cx.activate(true),
        Err(error) => workflow::alert(
            "Não foi possível abrir as boas-vindas do RSX",
            &error.to_string(),
            cx,
        ),
    }
}

fn complete() {
    if let Err(error) = preferences::write(COMPLETE, "1") {
        tracing::warn!(%error, "onboarding.preference_failed");
    }
}

struct Welcome;

impl Render for Welcome {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        window_frame(
            column().size_full().p(spacing::S5).gap_3().bg(use_theme().background.rgb())
            .child(text(TextRole::SectionTitle, "Bem-vindo ao RSX"))
            .child(text(TextRole::Body, "O RSX fica na barra de menus. Capture a tela principal, uma região ou uma janela do macOS para abrir o editor de anotações."))
            .child(text(TextRole::Body, "Para usar Command+Shift+3 ou Command+Shift+4, libere essas combinações nos Ajustes de Teclado e mantenha Command+Shift+5 para o macOS. Você também pode escolher outras combinações."))
            .child(row().mt_auto().justify_end().gap_2()
                .child(button("use-menu").secondary().label("Usar pelo menu")
                    .on_click(|_, window, _| { complete(); window.remove_window(); }))
                .child(button("setup-shortcuts").primary().label("Configurar atalhos…")
                    .on_click(|_, window, cx| {
                        complete();
                        window.remove_window();
                        if let Err(error) = shortcuts::open_settings(cx) {
                            workflow::alert("Não foi possível abrir os atalhos", &error.to_string(), cx);
                        }
                    })))
        )
    }
}
