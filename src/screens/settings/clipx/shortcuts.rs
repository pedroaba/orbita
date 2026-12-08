//! ClipX keyboard shortcut catalog.
use super::super::components::panel;
use crate::{
    components::{TextRole, badge, column, row, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};
use gpui_kit::{Div, prelude::*, px};

pub(super) fn render() -> Div {
    let rows = [
        ("ClipX · Abrir pesquisa", "Global", "⌘ ⇧ V"),
        ("Copiar e colar", "Na pesquisa", "↵"),
        ("Copiar sem colar", "Na pesquisa", "⌘ ↵"),
        ("Fixar / desafixar", "Na pesquisa", "⌘ P"),
        ("Excluir item", "Na pesquisa", "⌘ D"),
        ("Próximo filtro", "Na pesquisa", "Ctrl Tab"),
        ("Fechar pesquisa", "Na pesquisa", "Esc"),
        ("Item anterior / próximo", "Na pesquisa", "↑ / ↓"),
    ];
    column().gap(spacing::S5)
        .child(panel().children(rows.into_iter().enumerate().map(|(index, (label, scope, shortcut))| {
            row().id(("shortcut-catalog", index)).items_center().min_h(px(42.)).px(spacing::S4).gap(spacing::S3)
                .when(index > 0, |row| row.border_t_1().border_color(use_theme().border.rgb()))
                .child(text(TextRole::SmallLabel, label).flex_1())
                .child(text(TextRole::Metadata, scope))
                .child(badge(shortcut).min_w(px(76.)).justify_center())
        })))
        .child(text(TextRole::Metadata, "Os atalhos do ClipX são fixos nesta versão. A gravação personalizada será adicionada posteriormente."))
}
