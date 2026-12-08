//! Versions and updates for the application.
use super::{
    actions::{OnAction, SettingsAction},
    components::{action_button, panel, preference},
};
use crate::{
    components::{badge, column, divider, row},
    theme::spacing,
};
use gpui_kit::{Div, prelude::*};

pub(super) fn render(handler: &OnAction) -> Div {
    column()
        .gap(spacing::S5)
        .child(
            panel()
                .child(preference(
                    "Órbita",
                    "Consulte as versões publicadas e suas notas no GitHub.",
                    badge(concat!("Versão ", env!("CARGO_PKG_VERSION"))),
                ))
                .child(divider())
                .child(row().p(spacing::S4).child(action_button(
                    "published-releases",
                    "Abrir versões publicadas",
                    SettingsAction::Releases,
                    handler,
                ))),
        )
        .child(panel().child(preference(
            "Verificação automática",
            "A verificação e a instalação de atualizações ainda não estão disponíveis.",
            badge("Em implementação"),
        )))
}
