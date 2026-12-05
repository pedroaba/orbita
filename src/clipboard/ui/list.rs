use gpui::{Context, Div, prelude::*, px, uniform_list};

use crate::{
    components::{IconName, TextRole, column, icon, row, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};

use super::super::ClipboardHistory;
use super::{ClipboardView, Filter};

impl ClipboardView {
    pub(super) fn render_list(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let history = cx.global::<ClipboardHistory>();
        let loading = history.loading;
        let filtered = !self.query.trim().is_empty() || self.filter != Filter::All;

        let mut panel = column().size_full().min_h_0().overflow_hidden();

        if self.items.is_empty() {
            panel = panel.child(
                column()
                    .flex_1()
                    .justify_center()
                    .items_center()
                    .p(spacing::S6)
                    .gap(spacing::S2)
                    .child(
                        icon(IconName::Clipboard)
                            .size(px(28.))
                            .text_color(theme.muted_foreground.rgb()),
                    )
                    .child(text(
                        TextRole::Label,
                        if loading {
                            "Carregando histórico…"
                        } else if filtered {
                            "Nenhum resultado"
                        } else {
                            "Seu histórico está vazio"
                        },
                    ))
                    .child(
                        text(
                            TextRole::Body,
                            if loading {
                                "Seus itens aparecerão aqui."
                            } else if filtered {
                                "Tente outro texto ou filtro."
                            } else {
                                "Copie um texto para começar."
                            },
                        )
                        .text_center(),
                    ),
            );
        } else {
            let view = cx.entity().downgrade();

            panel = panel.child(
                uniform_list("clipx-history", self.items.len(), move |range, _, cx| {
                    let Some(view) = view.upgrade() else {
                        return Vec::new();
                    };

                    view.update(cx, |view, cx| {
                        range.map(|index| view.render_item(index, cx)).collect()
                    })
                })
                .track_scroll(&self.scroll)
                .size_full(),
            );
        }

        panel
    }

    fn render_item(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = use_theme();
        let item = &self.items[index];
        let id = item.id;
        let selected = self.selected == Some(id);

        column()
            .id(("clipx-item", id as u64))
            .w_full()
            .h(px(76.))
            .px(spacing::S4)
            .py(spacing::S3)
            .gap(spacing::S1)
            .border_b_1()
            .border_color(theme.border.rgb())
            .cursor_pointer()
            .hover(|style| style.bg(theme.hover.rgb()))
            .when(selected, |row| {
                row.bg(theme.selection.rgb())
                    .border_l_2()
                    .border_color(theme.focus.rgb())
            })
            .on_click(
                cx.listener(move |view, event: &gpui::ClickEvent, window, cx| {
                    view.select(id, cx);

                    if event.click_count() == 2 {
                        view.copy(true, window, cx);
                    }
                }),
            )
            .child(text(TextRole::Label, item.summary()).truncate())
            .child(
                row()
                    .items_center()
                    .gap(spacing::S2)
                    .child(text(TextRole::Metadata, item.kind_label()))
                    .child(text(
                        TextRole::Metadata,
                        format!("{} caracteres", item.char_count),
                    ))
                    .when(item.is_pinned, |row| {
                        row.child(text(TextRole::Metadata, "Fixado").text_color(theme.accent.rgb()))
                    }),
            )
    }
}
