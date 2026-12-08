use gpui_kit::{
    AnyWindowHandle, App, Context, Global, Window,
    component::{Selectable, button::ButtonVariants},
    prelude::*,
};

use crate::{
    components::{
        TextRole, button, column, prepare_window, row, text, window_frame, window_options,
    },
    state::{ThemePreference, ThemeState, use_theme},
    theme::{RgbExt, spacing},
};

struct AppearanceWindow(AnyWindowHandle);
impl Global for AppearanceWindow {}

pub(super) fn open(cx: &mut App) -> gpui_kit::Result<()> {
    if let Some(handle) = cx.try_global::<AppearanceWindow>().map(|window| window.0)
        && handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        cx.activate(true);
        return Ok(());
    }
    let options = window_options("Aparência do Órbita", 470., 318., cx);
    let (handle, _) = gpui_kit::open_window(options, cx, |window, cx| {
        prepare_window("Aparência do Órbita", window);
        cx.new(|_| Appearance { error: None })
    })?;
    cx.set_global(AppearanceWindow(handle));
    Ok(())
}
struct Appearance {
    error: Option<String>,
}

impl Render for Appearance {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();
        window_frame(
            column()
                .size_full()
                .p(spacing::S5)
                .gap_3()
                .bg(theme.background.rgb())
                .child(text(TextRole::SectionTitle, "Aparência"))
                .child(text(
                    TextRole::Body,
                    "Escolha o tema usado no Órbita e no editor do RSX.",
                ))
                .child(
                    row().gap_2().children(
                        [
                            (ThemePreference::Light, "Claro"),
                            (ThemePreference::Dark, "Escuro"),
                            (ThemePreference::System, "Sistema"),
                        ]
                        .into_iter()
                        .map(|(preference, label)| {
                            button(label)
                                .label(label)
                                .secondary()
                                .selected(ThemeState::preference() == preference)
                                .on_click(cx.listener(move |view, _, _, cx| {
                                    view.error =
                                        ThemeState::apply(preference, cx).err().map(|error| {
                                            format!("Não foi possível guardar a aparência: {error}")
                                        });
                                    cx.notify();
                                }))
                        }),
                    ),
                )
                .children(
                    self.error.clone().map(|error| {
                        text(TextRole::SmallLabel, error).text_color(theme.error.rgb())
                    }),
                )
                .child(
                    row().mt_auto().justify_end().gap_2().child(
                        button("close-appearance")
                            .label("Fechar")
                            .on_click(|_, window, _| window.remove_window()),
                    ),
                ),
        )
    }
}
