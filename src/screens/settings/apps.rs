//! Integrated application list used by the Apps screen.
use super::SettingsState;
use crate::{
    components::{IconName, TextRole, column, icon, row, switch, text},
    state::use_theme,
    theme::{CARD_RADIUS, RgbExt, control_tokens, spacing},
};
use gpui_kit::{App, Div, Window, prelude::*, px};
use std::rc::Rc;

pub(super) const CAPTURES_INDEX: usize = 0;

pub(super) const APPLICATIONS: [(&str, IconName, &str); 3] = [
    ("captures-enabled", IconName::Screenshot, "Capturas"),
    (
        "clipboard-enabled",
        IconName::Clipboard,
        "Área de transferência",
    ),
    ("drives-enabled", IconName::Cloud, "Drives"),
];

pub(crate) fn apps_screen(
    settings: &SettingsState,
    on_application_change: impl Fn(usize, bool, &mut Window, &mut App) + 'static,
) -> Div {
    let theme = use_theme();
    column()
        .flex_1()
        .px(spacing::S10)
        .pt(spacing::S9)
        .gap(spacing::S8)
        .child(
            column()
                .gap(spacing::S2_5)
                .child(text(TextRole::PageTitle, "Apps"))
                .child(text(
                    TextRole::PageSubtitle,
                    "Ative ou desative os apps integrados ao Órbita.",
                )),
        )
        .child(
            column()
                .gap(spacing::S4)
                .child(text(TextRole::SectionTitle, "Aplicativos"))
                .child(application_list(settings, on_application_change))
                .children(
                    settings.application_error.clone().map(|error| {
                        text(TextRole::SmallLabel, error).text_color(theme.error.rgb())
                    }),
                ),
        )
}

fn application_list(
    settings: &SettingsState,
    on_change: impl Fn(usize, bool, &mut Window, &mut App) + 'static,
) -> Div {
    let theme = use_theme();
    let on_change = Rc::new(on_change);
    let version_column_width = px(154.0);
    let enabled_column_width = px(84.0);

    column()
        .rounded(CARD_RADIUS)
        .border_1()
        .border_color(theme.border.rgb())
        .overflow_hidden()
        .bg(theme.background.rgb())
        .child(
            row()
                .h(control_tokens::BUTTON_SM)
                .items_center()
                .pl(px(15.0))
                .bg(theme.sidebar.rgb())
                .child(text(TextRole::Monospace, "APLICATIVO").flex_1())
                .child(
                    text(TextRole::Monospace, "VERSÃO INSTALADA")
                        .w(version_column_width)
                        .flex_none(),
                )
                .child(
                    row()
                        .w(enabled_column_width)
                        .flex_none()
                        .justify_center()
                        .child(text(TextRole::Monospace, "ATIVADO")),
                ),
        )
        .children(
            APPLICATIONS
                .into_iter()
                .enumerate()
                .map(|(index, (id, app_icon, name))| {
                    let app = &settings.applications[index];
                    let on_change = Rc::clone(&on_change);
                    row()
                        .id(id)
                        .h(spacing::S10)
                        .items_center()
                        .pl(px(15.0))
                        .border_t_1()
                        .border_color(theme.border.rgb())
                        .child(
                            row()
                                .flex_1()
                                .items_center()
                                .gap(spacing::S2_5)
                                .child(icon(app_icon).text_color(theme.muted_foreground.rgb()))
                                .child(text(TextRole::Label, name)),
                        )
                        .child(
                            text(
                                TextRole::Monospace,
                                if index == CAPTURES_INDEX && crate::captures::AVAILABLE {
                                    crate::captures::VERSION
                                } else {
                                    "—"
                                },
                            )
                            .w(version_column_width)
                            .flex_none(),
                        )
                        .child(
                            row()
                                .w(enabled_column_width)
                                .flex_none()
                                .justify_center()
                                .child(switch(
                                    id,
                                    name,
                                    app.enabled,
                                    index != CAPTURES_INDEX || crate::captures::AVAILABLE,
                                    move |enabled, window, cx| {
                                        on_change(index, enabled, window, cx)
                                    },
                                )),
                        )
                }),
        )
}
