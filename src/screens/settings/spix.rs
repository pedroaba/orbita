//! Capture shortcuts edited inline with the shared settings controls.
use super::{
    SettingsState,
    actions::{OnAction, SettingsAction},
    components::{action_button, panel},
};
use crate::{
    components::{TextRole, column, row, small_button, text},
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
    #[cfg(target_os = "macos")]
    let labels = std::array::from_fn::<_, 2, _>(|index| {
        settings.spix_pending[index]
            .as_deref()
            .map(crate::shortcuts::settings::pending_label)
            .unwrap_or_else(|| crate::shortcuts::settings::labels(cx)[index].clone())
    });
    #[cfg(target_os = "macos")]
    let error = crate::shortcuts::settings::error(cx);
    #[cfg(not(target_os = "macos"))]
    let error: Option<String> = None;
    #[cfg(not(target_os = "macos"))]
    let labels: [String; 2] = {
        let _ = cx;
        ["Indisponível".into(), "Indisponível".into()]
    };
    let show_keyboard_settings = cfg!(target_os = "macos")
        && error
            .as_deref()
            .into_iter()
            .chain(
                settings
                    .message
                    .as_deref()
                    .filter(|_| settings.message_error),
            )
            .any(|message| {
                message.contains("Combinação ativa no macOS")
                    || message.contains("está ativo nos Ajustes do Sistema")
            });
    column().gap(spacing::S4)
        .child(column().gap_1()
            .child(text(TextRole::CardTitle, "Atalhos de captura"))
            .child(text(TextRole::Body, "Capture a tela principal ou selecione uma região ou janela, mesmo em outro aplicativo.").text_size(px(12.))))
        .child(panel().children(["Tela principal", "Selecionar região ou janela"].into_iter().enumerate().map(|(index, label)| {
            let handler_record = Rc::clone(handler);
            let recording = settings.recording_spix == Some(index);
            column().id(("spix-shortcut-row", index))
                .when(index > 0, |content| content.border_t_1().border_color(use_theme().border.rgb()))
                .when(recording, |content| content.bg(use_theme().selection.rgb()))
                .child(row().min_h(px(54.)).items_center().gap(spacing::S3).px(spacing::S4).py(spacing::S2)
                    .child(text(TextRole::SmallLabel, label).flex_1().min_w_0())
                    .child(small_button(("record-spix", index)).secondary().selected(recording).min_w(px(140.))
                        .disabled(!cfg!(target_os = "macos"))
                        .label(if recording { "Pressione as teclas…".into() } else { labels[index].clone() })
                        .accessibility_label(format!("Alterar atalho: {label}"))
                        .on_click(move |_, window, cx| handler_record(SettingsAction::RecordSpix(index), window, cx))))
                .when(recording, |content| content.child(row().items_center().gap_3().px(spacing::S4).pb(spacing::S3)
                    .child(text(TextRole::Body, "Use Command com Shift, Option ou Control e uma letra ou número. Esc cancela.").text_size(px(12.)).flex_1())
                    .child(action_button("cancel-spix-recording", "Cancelar", SettingsAction::CancelRecording, handler).secondary()))
                    .children(settings.message.as_ref().filter(|_| settings.message_error).map(|error| text(TextRole::SmallLabel, error.clone()).px(spacing::S4).pb(spacing::S3).text_color(use_theme().error.rgb()))))
        })))
        .children(error.map(|message| text(TextRole::SmallLabel, message).text_color(use_theme().error.rgb())))
        .child(text(TextRole::Metadata, if settings.spix_pending.iter().any(Option::is_some) { "Defina os dois atalhos para ativar as capturas." } else { "Clique em uma combinação para alterá-la. As alterações válidas são salvas automaticamente." }))
        .when(show_keyboard_settings, |content| content.child(
            row().child(action_button("spix-keyboard-settings", "Ajustes de Teclado", SettingsAction::KeyboardSettings, handler).secondary())
        ))
        .when(!cfg!(target_os = "macos"), |content| content.child(text(TextRole::Metadata, "Os atalhos globais de captura estão disponíveis no macOS.")))
}
