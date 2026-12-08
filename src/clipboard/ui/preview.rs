use gpui_kit::component::button::ButtonVariants;
use gpui_kit::{Context, Div, prelude::*, px};

use crate::{
    components::{
        CodePreviewContent, TextRole, badge, column, icon_button, row, small_button, text,
    },
    state::use_theme,
    theme::{DARK, RgbExt, spacing},
};

use super::{super::item::ClipItem, ClipboardView};

/// Cache tokenization and JSON formatting while navigating the preview controls.
pub(super) struct PreviewContent {
    id: i64,
    source: String,
    language: Option<String>,
    formatted: bool,
    foreground: u32,
    highlighting: bool,
    content: CodePreviewContent,
}

impl PreviewContent {
    fn matches(
        &self,
        item: &ClipItem,
        formatted: bool,
        foreground: u32,
        highlighting: bool,
    ) -> bool {
        self.id == item.id
            && self.source == item.content
            && self.language == item.language
            && self.formatted == formatted
            && self.foreground == foreground
            && self.highlighting == highlighting
    }

    fn new(item: &ClipItem, formatted: bool, foreground: u32, highlighting: bool) -> Self {
        let content = if formatted && item.language.as_deref() == Some("json") {
            serde_json::from_str::<serde_json::Value>(&item.content)
                .ok()
                .and_then(|value| serde_json::to_string_pretty(&value).ok())
                .unwrap_or_else(|| item.content.clone())
        } else {
            item.content.clone()
        };

        let content = CodePreviewContent::new(
            &content,
            item.language.as_deref(),
            highlighting && formatted && item.kind == "code",
            foreground == DARK.foreground,
        );

        Self {
            id: item.id,
            source: item.content.clone(),
            language: item.language.clone(),
            formatted,
            foreground,
            highlighting,
            content,
        }
    }
}

impl ClipboardView {
    pub(super) fn render_preview(&mut self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let preferences = cx.global::<crate::preferences::Preferences>().clone();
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

        if !self.preview_cache.as_ref().is_some_and(|cache| {
            cache.matches(
                item,
                self.preview_formatted,
                theme.foreground,
                preferences.syntax_highlighting,
            )
        }) {
            self.preview_cache = Some(PreviewContent::new(
                item,
                self.preview_formatted,
                theme.foreground,
                preferences.syntax_highlighting,
            ));
        }

        let item = self.selected_item().expect("selected preview item");
        let is_code = item.kind == "code";
        let language = match item.language.as_deref() {
            Some("rust") => "Rust",
            Some("javascript") => "JavaScript",
            Some("python") => "Python",
            Some("json") => "JSON",
            Some("sql") => "SQL",
            Some("html") => "HTML",
            Some("bash") => "Shell",
            Some("go") => "Go",
            Some("c") => "C",
            Some("code") | None => item.kind_label(),
            Some(language) => language,
        }
        .to_owned();

        let cache = self.preview_cache.as_ref().expect("preview cache");
        let lines =
            cache
                .content
                .render_lines(self.preview_wrap, is_code, preferences.preview_font_size);

        panel
            .child(
                row()
                    .flex_none()
                    .h(px(48.))
                    .items_center()
                    .justify_between()
                    .px(spacing::S4)
                    .gap(spacing::S3)
                    .border_b_1()
                    .border_color(theme.border.rgb())
                    .child(
                        row()
                            .min_w_0()
                            .items_center()
                            .gap(spacing::S3)
                            .child(text(TextRole::Label, "Prévia"))
                            .child(
                                badge(language)
                                    .rounded(px(5.))
                                    .bg(theme.selection.rgb())
                                    .text_color(theme.accent.rgb()),
                            ),
                    )
                    .child(
                        row()
                            .items_center()
                            .gap(spacing::S1)
                            .child(
                                icon_button("clipx-preview-copy", "copy.svg")
                                    .tooltip("Copiar conteúdo original")
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        if let Some(item) = view.selected_item() {
                                            match super::super::paste::copy_text(&item.content) {
                                                Ok(()) => view.preview_copied = Some(item.id),
                                                Err(error) => view.feedback = Some(error),
                                            }
                                            cx.notify();
                                        }
                                    })),
                            )
                            .child(
                                icon_button(
                                    "clipx-preview-expand",
                                    if self.preview_expanded {
                                        "arrow_minimize.svg"
                                    } else {
                                        "arrow_expand.svg"
                                    },
                                )
                                .tooltip(if self.preview_expanded {
                                    "Restaurar painéis · Esc"
                                } else {
                                    "Expandir prévia"
                                })
                                .on_click(cx.listener(
                                    |view, _, _, cx| {
                                        view.preview_expanded = !view.preview_expanded;
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            )
            .child(
                row()
                    .flex_none()
                    .h(px(42.))
                    .items_center()
                    .justify_between()
                    .px(spacing::S4)
                    .border_b_1()
                    .border_color(theme.border.rgb())
                    .child(
                        row()
                            .items_center()
                            .gap(spacing::S1)
                            .when(is_code, |row| {
                                row.child(
                                    small_button("clipx-preview-formatted")
                                        .ghost()
                                        .label("Formatado")
                                        .when(self.preview_formatted, |button| {
                                            button.bg(theme.selection.rgb())
                                        })
                                        .tooltip("Realçar código e formatar JSON")
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.preview_formatted = true;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    small_button("clipx-preview-original")
                                        .ghost()
                                        .label("Original")
                                        .when(!self.preview_formatted, |button| {
                                            button.bg(theme.selection.rgb())
                                        })
                                        .tooltip("Exibir o texto original sem realce")
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.preview_formatted = false;
                                            cx.notify();
                                        })),
                                )
                            })
                            .when(self.preview_copied == Some(item.id), |row| {
                                row.child(text(TextRole::Metadata, "Copiado"))
                            }),
                    )
                    .child(
                        icon_button("clipx-preview-wrap", "text_wrap.svg")
                            .when(self.preview_wrap, |button| button.bg(theme.selection.rgb()))
                            .tooltip(if self.preview_wrap {
                                "Desativar quebra de linhas"
                            } else {
                                "Ativar quebra de linhas"
                            })
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.preview_wrap = !view.preview_wrap;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                column()
                    .id(("clipx-preview", item.id as u64))
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_y_scroll()
                    .overflow_x_scroll()
                    .when(!is_code, |preview_container| {
                        preview_container.pl(spacing::S3).pt(spacing::S2)
                    })
                    .pr(spacing::S4)
                    .children(lines),
            )
            .child(
                row()
                    .flex_none()
                    .min_h(px(40.))
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .px(spacing::S4)
                    .py(spacing::S2)
                    .gap(spacing::S2)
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
                    .child(text(TextRole::Metadata, local_time(&item.updated_at))),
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
