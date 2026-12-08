//! Global capture shortcuts.
use super::{
    actions::{OnAction, SettingsAction},
    components::{action_button, panel, preference},
};
use gpui_kit::{Div, component::Disableable, prelude::*};

pub(super) fn render(handler: &OnAction) -> Div {
    panel().child(preference(
        "Capturas · Atalhos globais",
        "Configure a captura da tela principal e a seleção de região ou janela.",
        action_button(
            "capture-shortcuts",
            "Configurar…",
            SettingsAction::CaptureShortcuts,
            handler,
        )
        .disabled(!cfg!(target_os = "macos")),
    ))
}
