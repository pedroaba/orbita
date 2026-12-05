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

        let type_icon = match item.kind.as_str() {
            "code" => IconName::Code,
            _ => IconName::Document,
        };

        let icon_box = column()
            .size(px(36.0))
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(spacing::S2)
            .bg(theme.hover.rgb())
            .child(
                icon(type_icon).size(px(20.0)).text_color(
                    if selected {
                        theme.accent
                    } else {
                        theme.muted_foreground
                    }
                    .rgb(),
                ),
            );

        let preview_role = if item.kind == "code" {
            TextRole::Monospace
        } else {
            TextRole::Label
        };

        let preview = text(preview_role, item.summary())
            .w_full()
            .text_size(px(13.0))
            .line_height(px(18.0))
            .text_color(theme.foreground.rgb())
            .whitespace_normal()
            .line_clamp(2);

        let type_badge = text(TextRole::Metadata, item.kind_label())
            .flex_none()
            .px(spacing::S2)
            .py(spacing::S0_5)
            .rounded(spacing::S1)
            .bg(theme.hover.rgb())
            .text_color(
                if selected {
                    theme.accent
                } else {
                    theme.muted_foreground
                }
                .rgb(),
            );

        let character_count = text(
            TextRole::Metadata,
            format!("{} caracteres", item.char_count),
        )
        .min_w_0()
        .flex_1()
        .truncate();

        let metadata = row()
            .w_full()
            .min_w_0()
            .items_center()
            .gap(spacing::S2)
            .child(type_badge)
            .child(character_count);

        let content = column()
            .min_w_0()
            .gap(spacing::S1_5)
            .child(preview)
            .child(metadata);

        let hover_background = if selected {
            theme.selection
        } else {
            theme.hover
        };

        let card = row()
            .id(("clipx-item", id as u64))
            .relative()
            .size_full()
            .items_center()
            .gap(spacing::S3)
            .px(spacing::S3)
            .py(spacing::S2)
            .rounded(spacing::S2)
            .border_1()
            .border_color(theme.border.rgb())
            .hover(move |style| style.bg(hover_background.rgb()))
            .when(selected, |card| {
                card.bg(theme.selection.rgb())
                    .border_color(theme.input_border.rgb())
            })
            .on_click(
                cx.listener(move |view, event: &gpui::ClickEvent, window, cx| {
                    view.select(id, cx);

                    if event.click_count() == 2 {
                        view.copy(true, window, cx);
                    }
                }),
            )
            .child(icon_box)
            .child(content)
            .when(item.is_pinned, |card| {
                card.child(
                    icon(IconName::Pin)
                        .size(px(16.0))
                        .text_color(theme.accent.rgb()),
                )
            });

        column()
            .w_full()
            .h(px(96.0))
            .px(spacing::S2)
            .py(spacing::S1)
            .child(card)
            .when(selected, |container| {
                container.child(
                    gpui::div()
                        .absolute()
                        .left(px(6.5))
                        .top(spacing::S3)
                        .bottom(spacing::S3)
                        .w(px(3.0))
                        .rounded_full()
                        .bg(theme.focus.rgb()),
                )
            })
    }
}
