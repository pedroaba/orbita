//! Clipboard history density and preview presentation.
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
    let prefs = &settings.preferences;
    column().gap(spacing::S6)
        .child(column().gap(spacing::S3)
            .child(text(TextRole::Label, "Resultados do histórico"))
            .child(panel()
.child(preference(
            "Densidade da lista",
            "Espaçamento entre os itens do histórico.",
            options(
                "list-density",
                [
                    (
                        "Confortável",
                        !prefs.compact_list,
                        SettingsAction::Toggle(PreferenceToggle::Compact, false),
                    ),
                    (
                        "Compacta",
                        prefs.compact_list,
                        SettingsAction::Toggle(PreferenceToggle::Compact, true),
                    ),
                ],
                handler,
            ),
        ))
        .child(divider())
.child(preference(
            "Linhas de conteúdo por item",
            "Quantidade de linhas exibidas em cada resultado.",
            options(
                "content-lines",
                [
                    (
                        "1 linha",
                        prefs.content_lines == 1,
                        SettingsAction::Lines(1),
                    ),
                    (
                        "2 linhas",
                        prefs.content_lines == 2,
                        SettingsAction::Lines(2),
                    ),
                    (
                        "3 linhas",
                        prefs.content_lines == 3,
                        SettingsAction::Lines(3),
                    ),
                ],
                handler,
            ),
        ))
        .child(divider())
.child(preference(
            "Metadados na lista",
            "Mostra o tipo e a quantidade de caracteres. A fixação permanece visível.",
            toggle(
                "settings-metadata",
                "Metadados na lista",
                prefs.show_metadata,
                PreferenceToggle::Metadata,
                handler,
            ),
        ))))
        .child(column().gap(spacing::S3)
            .child(text(TextRole::Label, "Painel de prévia"))
            .child(panel()
.child(preference(
            "Painel de prévia",
            "Mostra o conteúdo do item selecionado.",
            toggle(
                "settings-preview",
                "Painel de prévia",
                prefs.show_preview,
                PreferenceToggle::Preview,
                handler,
            ),
        ))
        .child(divider())
.child(preference(
            "Tamanho do texto da prévia",
            "Tamanho base do conteúdo no painel de prévia.",
            options(
                "preview-font",
                [
                    (
                        "12",
                        prefs.preview_font_size == 12,
                        SettingsAction::FontSize(12),
                    ),
                    (
                        "14",
                        prefs.preview_font_size == 14,
                        SettingsAction::FontSize(14),
                    ),
                    (
                        "16",
                        prefs.preview_font_size == 16,
                        SettingsAction::FontSize(16),
                    ),
                    (
                        "18",
                        prefs.preview_font_size == 18,
                        SettingsAction::FontSize(18),
                    ),
                ],
                handler,
            ),
        ))
        .child(divider())
.child(preference(
            "Destaque de sintaxe",
            "Realça código e JSON no painel de prévia.",
            toggle(
                "settings-syntax",
                "Destaque de sintaxe",
                prefs.syntax_highlighting,
                PreferenceToggle::Syntax,
                handler,
            ),
        ))))
}
