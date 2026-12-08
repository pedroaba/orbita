//! ClipX search window behavior.
use super::super::{
    SettingsState,
    actions::{OnAction, PreferenceToggle, SettingsAction},
    components::{options, panel, preference, toggle},
};
use crate::{
    components::{TextRole, column, divider, text},
    theme::spacing,
};
use gpui_kit::{Div, prelude::*};

pub(super) fn render(settings: &SettingsState, handler: &OnAction) -> Div {
    column()
        .gap(spacing::S5)
        .child(
            panel()
                .child(preference(
                    "Ocultar ao perder foco",
                    "Fecha a pesquisa quando outra janela recebe o foco.",
                    toggle(
                        "settings-blur",
                        "Ocultar ao perder foco",
                        settings.preferences.hide_on_blur,
                        PreferenceToggle::HideOnBlur,
                        handler,
                    ),
                ))
                .child(divider())
                .child(preference(
                    "Busca ao reabrir",
                    "Limpar também retorna ao filtro Todos.",
                    options(
                        "keep-search",
                        [
                            (
                                "Manter",
                                settings.preferences.keep_search,
                                SettingsAction::Toggle(PreferenceToggle::KeepSearch, true),
                            ),
                            (
                                "Limpar",
                                !settings.preferences.keep_search,
                                SettingsAction::Toggle(PreferenceToggle::KeepSearch, false),
                            ),
                        ],
                        handler,
                    ),
                )),
        )
        .child(text(
            TextRole::Body,
            "Material da pesquisa, posição e restauração do tamanho da janela do ClipX serão adicionados em uma próxima etapa.",
        ))
}
