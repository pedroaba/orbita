//! Settings shell: current section, scroll area and automatic-save feedback.
use super::{
    SettingsState,
    actions::{OnAction, SettingsAction},
    clipx,
    components::action_button,
    general,
    navigation::{ClipXSection, SettingsSection},
    spix, updates,
};
use crate::{
    components::{TextRole, column, divider, row, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};
use gpui_kit::{
    App, Div, Window,
    component::{Disableable, button::ButtonVariants},
    prelude::*,
    px,
};
use std::rc::Rc;

pub(crate) fn settings_screen(
    settings: &SettingsState,
    on_action: impl Fn(SettingsAction, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let theme = use_theme();
    let on_action: OnAction = Rc::new(on_action);
    let content = match settings.section {
        SettingsSection::General => general::render(settings, &on_action, cx),
        SettingsSection::ClipX => clipx::render(settings, &on_action, cx),
        SettingsSection::Spix => spix::render(settings, &on_action, cx),
        SettingsSection::Updates => updates::render(&on_action),
    };
    column()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .child(
            column()
                .px(spacing::S10)
                .pt(spacing::S9)
                .pb(spacing::S6)
                .gap(spacing::S2_5)
                .child(text(TextRole::PageTitle, settings.section.label()))
                .child(text(TextRole::PageSubtitle, settings.section.description())),
        )
        .when(settings.section == SettingsSection::ClipX, |content| {
            content.child(
                column()
                    .px(spacing::S10)
                    .pb(spacing::S4)
                    .child(clipx::tabs(settings, &on_action)),
            )
        })
        .child(
            column()
                .id(("settings-content", settings.section as usize))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(spacing::S10)
                .pb(spacing::S6)
                .gap(spacing::S5)
                .child(content),
        )
        .child(divider())
        .child(
            row()
                .min_h(px(64.))
                .flex_none()
                .items_center()
                .gap(spacing::S3)
                .px(spacing::S10)
                .py(spacing::S3)
                .bg(theme.background.rgb())
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(text(
                            TextRole::Metadata,
                            "As alterações são salvas automaticamente.",
                        ))
                        .children(settings.message.as_ref().map(|message| {
                            text(TextRole::SmallLabel, message.clone()).text_color(
                                if settings.message_error {
                                    theme.error
                                } else {
                                    theme.muted_foreground
                                }
                                .rgb(),
                            )
                        })),
                )
                .child(
                    action_button(
                        "restore-settings",
                        "Restaurar seção",
                        SettingsAction::Restore,
                        &on_action,
                    )
                    .secondary()
                    .disabled(
                        !(settings.section == SettingsSection::General
                            || (settings.section == SettingsSection::ClipX
                                && matches!(
                                    settings.clipx_section,
                                    ClipXSection::List
                                        | ClipXSection::Window
                                        | ClipXSection::Shortcuts
                                ))),
                    ),
                ),
        )
}
