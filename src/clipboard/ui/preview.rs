use std::{ops::Range, sync::LazyLock};

use gpui::{Context, Div, HighlightStyle, SharedString, StyledText, TextAlign, prelude::*, px};
use gpui::{
    base::FocusableExt,
    component::{
        Icon, Sizable,
        button::{Button, ButtonVariants},
    },
};
use regex::Regex;

use crate::{
    components::{TextRole, column, row, text},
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
    lines: Vec<PreviewLine>,
}

struct PreviewLine {
    content: SharedString,
    highlights: Vec<(Range<usize>, HighlightStyle)>,
}

impl PreviewContent {
    fn matches(&self, item: &ClipItem, formatted: bool, foreground: u32) -> bool {
        self.id == item.id
            && self.source == item.content
            && self.language == item.language
            && self.formatted == formatted
            && self.foreground == foreground
    }

    fn new(item: &ClipItem, formatted: bool, foreground: u32) -> Self {
        let content = if formatted && item.language.as_deref() == Some("json") {
            serde_json::from_str::<serde_json::Value>(&item.content)
                .ok()
                .and_then(|value| serde_json::to_string_pretty(&value).ok())
                .unwrap_or_else(|| item.content.clone())
        } else {
            item.content.clone()
        };
        let highlights = if formatted && item.kind == "code" {
            syntax_highlights(
                &content,
                item.language.as_deref(),
                foreground == DARK.foreground,
            )
        } else {
            Vec::new()
        };

        let mut offset = 0;
        let mut highlight_index = 0;
        let lines = content
            .split('\n')
            .map(|line| {
                let start = offset;
                offset += line.len() + 1;
                let end = start + line.len();
                while highlight_index < highlights.len()
                    && highlights[highlight_index].0.end <= start
                {
                    highlight_index += 1;
                }
                let line_highlights = highlights[highlight_index..]
                    .iter()
                    .take_while(|(range, _)| range.start < end)
                    .filter_map(|(range, style)| {
                        let clipped = range.start.max(start)..range.end.min(end);
                        (clipped.start < clipped.end)
                            .then(|| ((clipped.start - start)..(clipped.end - start), *style))
                    })
                    .collect();
                PreviewLine {
                    content: line.to_owned().into(),
                    highlights: line_highlights,
                }
            })
            .collect();
        Self {
            id: item.id,
            source: item.content.clone(),
            language: item.language.clone(),
            formatted,
            foreground,
            lines,
        }
    }
}

impl ClipboardView {
    pub(super) fn render_preview(&mut self, cx: &mut Context<Self>) -> Div {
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

        if !self
            .preview_cache
            .as_ref()
            .is_some_and(|cache| cache.matches(item, self.preview_formatted, theme.foreground))
        {
            self.preview_cache = Some(PreviewContent::new(
                item,
                self.preview_formatted,
                theme.foreground,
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
        let gutter_width = px((cache.lines.len().max(1).ilog10() + 1) as f32 * 8. + 24.);
        let lines = cache
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                row()
                    .w_full()
                    .flex_none()
                    .items_start()
                    .when(is_code, |row| {
                        row.child(
                            text(TextRole::Monospace, (index + 1).to_string())
                                .w(gutter_width)
                                .flex_none()
                                .pr(spacing::S3)
                                .text_align(TextAlign::Right)
                                .line_height(px(20.)),
                        )
                    })
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .min_h(px(20.))
                            .pl(spacing::S0)
                            .when(is_code, |column| {
                                column.border_l_1().border_color(theme.border.rgb())
                            })
                            .child(
                                gpui::div()
                                    .font_family(if cfg!(target_os = "macos") {
                                        "Menlo"
                                    } else if cfg!(target_os = "windows") {
                                        "Consolas"
                                    } else {
                                        "monospace"
                                    })
                                    .font_weight(gpui::FontWeight::NORMAL)
                                    .text_size(px(13.))
                                    .line_height(px(20.))
                                    .text_color(theme.foreground.rgb())
                                    .when(self.preview_wrap, |text| text.whitespace_normal())
                                    .when(!self.preview_wrap, |text| text.whitespace_nowrap())
                                    .child(
                                        StyledText::new(line.content.clone())
                                            .with_highlights(line.highlights.clone()),
                                    ),
                            ),
                    )
            })
            .collect::<Vec<_>>();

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
                                text(TextRole::Metadata, language)
                                    .px(spacing::S2)
                                    .py(spacing::S0_5)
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
                                Button::new("clipx-preview-copy")
                                    .ghost()
                                    .small()
                                    .icon(Icon::default().path("copy.svg"))
                                    .tooltip("Copiar conteúdo original")
                                    .tab_index(0)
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
                                Button::new("clipx-preview-expand")
                                    .ghost()
                                    .small()
                                    .icon(Icon::default().path(if self.preview_expanded {
                                        "arrow_minimize.svg"
                                    } else {
                                        "arrow_expand.svg"
                                    }))
                                    .tooltip(if self.preview_expanded {
                                        "Restaurar painéis · Esc"
                                    } else {
                                        "Expandir prévia"
                                    })
                                    .tab_index(0)
                                    .on_click(cx.listener(|view, _, _, cx| {
                                        view.preview_expanded = !view.preview_expanded;
                                        cx.notify();
                                    })),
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
                                    Button::new("clipx-preview-formatted")
                                        .ghost()
                                        .small()
                                        .label("Formatado")
                                        .when(self.preview_formatted, |button| {
                                            button.bg(theme.selection.rgb())
                                        })
                                        .tooltip("Realçar código e formatar JSON")
                                        .tab_index(0)
                                        .on_click(cx.listener(|view, _, _, cx| {
                                            view.preview_formatted = true;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("clipx-preview-original")
                                        .ghost()
                                        .small()
                                        .label("Original")
                                        .when(!self.preview_formatted, |button| {
                                            button.bg(theme.selection.rgb())
                                        })
                                        .tooltip("Exibir o texto original sem realce")
                                        .tab_index(0)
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
                        Button::new("clipx-preview-wrap")
                            .ghost()
                            .small()
                            .icon(Icon::default().path("text_wrap.svg"))
                            .when(self.preview_wrap, |button| button.bg(theme.selection.rgb()))
                            .tooltip(if self.preview_wrap {
                                "Desativar quebra de linhas"
                            } else {
                                "Ativar quebra de linhas"
                            })
                            .tab_index(0)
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

/// Lightweight lexical highlighting; byte ranges always refer to untouched UTF-8.
fn syntax_highlights(
    content: &str,
    language: Option<&str>,
    dark: bool,
) -> Vec<(Range<usize>, HighlightStyle)> {
    static TOKENS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r#"(?P<comment>/\*[\s\S]*?\*/|//[^\n\r]*|\#[^\n\r]*)"#,
            r#"|(?P<string>"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`)"#,
            r"|(?P<number>\b(?:0[xX][\da-fA-F_]+|\d[\d_]*(?:\.\d[\d_]*)?)\b)",
            r"|(?P<word>[\p{L}_][\p{L}\p{N}_]*!?)(?P<call>[\t ]*\()?"
        ))
        .expect("valid preview token pattern")
    });
    let (keyword, string, number, function, comment) = if dark {
        (0xc4a7e7, 0xb4c9a4, 0xe8bd91, 0x91bbee, 0x8a8f98)
    } else {
        (0x7045a0, 0x42652d, 0x93521d, 0x245d98, 0x5f6572)
    };
    TOKENS
        .captures_iter(content)
        .filter_map(|capture| {
            let (range, color) = if let Some(token) = capture.name("comment") {
                if token.as_str().starts_with('#') && !matches!(language, Some("python" | "bash")) {
                    return None;
                }
                if token.as_str().starts_with("//")
                    && matches!(language, Some("python" | "bash" | "sql"))
                {
                    return None;
                }
                (token.range(), comment)
            } else if let Some(token) = capture.name("string") {
                (token.range(), string)
            } else if let Some(token) = capture.name("number") {
                (token.range(), number)
            } else if let Some(token) = capture.name("word") {
                let word = token.as_str().to_ascii_lowercase();
                let color = if matches!(
                    word.as_str(),
                    "fn" | "pub"
                        | "impl"
                        | "struct"
                        | "enum"
                        | "match"
                        | "let"
                        | "mut"
                        | "use"
                        | "mod"
                        | "self"
                        | "super"
                        | "crate"
                        | "const"
                        | "static"
                        | "async"
                        | "await"
                        | "move"
                        | "return"
                        | "if"
                        | "else"
                        | "for"
                        | "while"
                        | "loop"
                        | "in"
                        | "as"
                        | "true"
                        | "false"
                        | "null"
                        | "none"
                        | "some"
                        | "def"
                        | "class"
                        | "import"
                        | "from"
                        | "elif"
                        | "lambda"
                        | "try"
                        | "except"
                        | "with"
                        | "yield"
                        | "function"
                        | "var"
                        | "new"
                        | "export"
                        | "default"
                        | "select"
                        | "insert"
                        | "update"
                        | "delete"
                        | "where"
                        | "join"
                        | "into"
                        | "values"
                        | "create"
                        | "table"
                        | "and"
                        | "or"
                        | "not"
                        | "package"
                        | "func"
                        | "type"
                        | "interface"
                ) {
                    keyword
                } else if capture.name("call").is_some() {
                    function
                } else {
                    return None;
                };
                (token.range(), color)
            } else {
                return None;
            };
            Some((
                range,
                HighlightStyle {
                    color: Some(color.rgb().into()),
                    ..Default::default()
                },
            ))
        })
        .collect()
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
