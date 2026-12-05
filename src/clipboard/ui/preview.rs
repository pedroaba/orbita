use gpui::{Div, prelude::*, px};

use crate::{
    components::{TextRole, column, row, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};

use super::ClipboardView;

impl ClipboardView {
    pub(super) fn render_preview(&self) -> Div {
        let theme = use_theme();
        let panel = column()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .bg(theme.preview.rgb());

        let Some(item) = self.selected_item() else {
            return panel
                .justify_center()
                .items_center()
                .p(spacing::S6)
                .child(text(
                    TextRole::Body,
                    "Selecione um item para ver o conteúdo.",
                ));
        };

        panel
            .child(
                row()
                    .flex_none()
                    .h(px(48.))
                    .items_center()
                    .justify_between()
                    .px(spacing::S5)
                    .border_b_1()
                    .border_color(theme.border.rgb())
                    .child(text(TextRole::Label, "Prévia"))
                    .child(text(
                        TextRole::Metadata,
                        item.language
                            .clone()
                            .unwrap_or_else(|| item.kind_label().to_owned()),
                    )),
            )
            .child(
                column()
                    .id("clipx-preview")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(spacing::S5)
                    .child(
                        text(TextRole::Monospace, item.content.clone())
                            .text_color(theme.foreground.rgb())
                            .whitespace_normal(),
                    ),
            )
            .child(
                column()
                    .flex_none()
                    .p(spacing::S4)
                    .gap(spacing::S1)
                    .border_t_1()
                    .border_color(theme.border.rgb())
                    .child(text(
                        TextRole::Metadata,
                        format!(
                            "{} caracteres · {} {}",
                            item.char_count,
                            item.line_count,
                            if item.line_count == 1 {
                                "linha"
                            } else {
                                "linhas"
                            }
                        ),
                    ))
                    .child(text(
                        TextRole::Metadata,
                        format!("Atualizado em {}", local_time(&item.updated_at)),
                    )),
            )
    }
}

fn local_time(value: &str) -> String {
    let timestamp = format!("{}Z", value.replace(' ', "T"));

    timestamp
        .parse::<jiff::Timestamp>()
        .map(|time| {
            time.to_zoned_datetime(jiff::tz::TimeZone::system())
                .strftime("%d/%m/%Y às %H:%M")
                .to_string()
        })
        .unwrap_or_else(|_| value.to_owned())
}
