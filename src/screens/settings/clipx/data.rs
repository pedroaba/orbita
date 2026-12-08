//! ClipX history information and local storage access.
use super::super::{
    actions::{OnAction, SettingsAction},
    components::{action_button, panel, preference},
};
use crate::{
    components::{badge, column, divider, row},
    theme::spacing,
};
use gpui_kit::{App, Div, prelude::*};

pub(super) fn render(handler: &OnAction, cx: &App) -> Div {
    #[cfg(target_os = "macos")]
    let count = cx
        .try_global::<crate::clipboard::ClipboardHistory>()
        .map(|history| {
            if history.error.is_some() {
                "Histórico indisponível".to_owned()
            } else if history.loading {
                "Carregando histórico…".to_owned()
            } else {
                format!("{} itens no histórico", history.items().len())
            }
        })
        .unwrap_or_else(|| "Histórico indisponível".into());
    #[cfg(not(target_os = "macos"))]
    let count = {
        let _ = cx;
        "Disponível no macOS".to_owned()
    };
    column()
        .gap(spacing::S5)
        .child(
            panel()
                .child(preference(
                    "Histórico do ClipX",
                    "Textos copiados e itens fixados são armazenados localmente.",
                    badge(count),
                ))
                .child(divider())
                .child(row().p(spacing::S4).gap(spacing::S2).child(action_button(
                    "clipx-data-folder",
                    "Abrir pasta do ClipX",
                    SettingsAction::ClipXFolder,
                    handler,
                ))),
        )
        .child(panel().child(preference(
            "Limpeza de dados",
            "Análise e limpeza com revisão do impacto serão adicionadas em uma próxima etapa.",
            badge("Em implementação"),
        )))
}
