//! Editable ClipX keyboard shortcuts, separated by scope.
use super::super::{
    SettingsState,
    actions::{OnAction, SettingsAction},
    components::{action_button, panel},
};
use crate::{
    clipx_shortcuts::{ClipXShortcuts, ShortcutAction},
    components::{TextRole, column, icon_button, row, small_button, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};
use gpui_kit::{
    App, Div,
    component::{Disableable, Selectable, button::ButtonVariants},
    prelude::*,
    px,
};
use std::rc::Rc;

pub(super) fn render(settings: &SettingsState, handler: &OnAction, cx: &App) -> Div {
    let config = cx.global::<ClipXShortcuts>();
    column().gap(spacing::S6)
        .child(group("Global", "Funciona mesmo quando o ClipX está em segundo plano.", [ShortcutAction::OpenSearch], settings, config, handler))
        .child(group("Na pesquisa", "Disponíveis enquanto a janela do ClipX está aberta.", ShortcutAction::ALL.into_iter().filter(|action| *action != ShortcutAction::OpenSearch), settings, config, handler))
        .child(text(TextRole::Metadata, "Clique em uma combinação para alterá-la. As alterações válidas são salvas imediatamente."))
}
fn group(
    title: &'static str,
    description: &'static str,
    actions: impl IntoIterator<Item = ShortcutAction>,
    settings: &SettingsState,
    config: &ClipXShortcuts,
    handler: &OnAction,
) -> Div {
    column().gap(spacing::S3)
        .child(column().id(title).gap_1()
            .child(text(TextRole::Label, title))
            .child(text(TextRole::Body, description).text_size(px(12.))))
        .child(panel().children(actions.into_iter().enumerate().map(|(index, action)| {
            let record = Rc::clone(handler);
            let reset = Rc::clone(handler);
            let recording = settings.recording_shortcut == Some(action);
            column().id(("clipx-shortcut-row", action as usize))
                .when(index > 0, |row| row.border_t_1().border_color(use_theme().border.rgb()))
                .when(recording, |row| row.bg(use_theme().selection.rgb()))
                .child(row().min_h(px(54.)).items_center().gap(spacing::S3).px(spacing::S4).py(spacing::S2)
                    .child(text(TextRole::SmallLabel, action.label()).flex_1().min_w_0())
                    .child(small_button(("record-clipx", action as usize))
                        .secondary().selected(recording).min_w(px(140.))
                        .label(if recording { "Pressione as teclas…".into() } else { config.label(action) })
                        .accessibility_label(format!("Alterar atalho: {}", action.label()))
                        .on_click(move |_, window, cx| record(SettingsAction::RecordClipX(action), window, cx)))
                    .child(icon_button(("reset-clipx", action as usize), "arrow_reset.svg")
                        .tooltip("Restaurar atalho padrão")
                        .accessibility_label(format!("Restaurar atalho: {}", action.label()))
                        .disabled(settings.recording_shortcut.is_some())
                        .on_click(move |_, window, cx| reset(SettingsAction::ResetClipX(action), window, cx))))
                .when(recording, |content| content
                    .child(row().items_center().gap_3().px(spacing::S4).pb(spacing::S3)
                        .child(text(TextRole::Body, "Pressione a combinação. Esc cancela; Backspace remove.").text_size(px(12.)).flex_1())
                        .child(action_button("cancel-clipx-recording", "Cancelar", SettingsAction::CancelRecording, handler).secondary()))
                    .children(settings.message.as_ref().filter(|_| settings.message_error).map(|error|
                        text(TextRole::SmallLabel, error.clone()).px(spacing::S4).pb(spacing::S3).text_color(use_theme().error.rgb()))))
        })))
}
