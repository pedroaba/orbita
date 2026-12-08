use std::{ops::Range, sync::LazyLock};

use gpui_kit::{Div, HighlightStyle, SharedString, StyledText, TextAlign, prelude::*, px};
use regex::Regex;

use super::text::monospace_font;

use crate::{
    components::{TextRole, column, row, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};

/// Prepared text and highlighting, independent of clipboard items and view state.
pub(crate) struct CodePreviewContent {
    pub lines: Vec<CodeLine>,
}

pub(crate) struct CodeLine {
    pub content: SharedString,
    pub highlights: Vec<(Range<usize>, HighlightStyle)>,
}

impl CodePreviewContent {
    pub(crate) fn new(content: &str, language: Option<&str>, highlight: bool, dark: bool) -> Self {
        let highlights = if highlight {
            syntax_highlights(content, language, dark)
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

                CodeLine {
                    content: line.to_owned().into(),
                    highlights: line_highlights,
                }
            })
            .collect();

        Self { lines }
    }

    /// Build line elements; the caller owns scrolling and surrounding controls.
    pub(crate) fn render_lines(&self, wrap: bool, line_numbers: bool, font_size: u8) -> Vec<Div> {
        let gutter_width =
            px((self.lines.len().max(1).ilog10() + 1) as f32 * font_size as f32 * 0.62 + 24.);
        self.lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                Self::render_line(index, line, line_numbers, gutter_width, wrap, font_size)
            })
            .collect()
    }

    fn render_line(
        line_index: usize,
        line: &CodeLine,
        line_numbers: bool,
        gutter_width: gpui_kit::Pixels,
        wrap: bool,
        font_size: u8,
    ) -> Div {
        let theme = use_theme();
        let text_size = px(font_size as f32);
        let line_height = px(font_size as f32 + 7.);
        row()
            .w_full()
            .flex_none()
            .items_start()
            .when(line_numbers, |row| {
                row.child(
                    text(TextRole::Monospace, (line_index + 1).to_string())
                        .id(("code-line-number", line_index))
                        .text_size(text_size)
                        .w(gutter_width)
                        .flex_none()
                        .pr(spacing::S3)
                        .text_align(TextAlign::Right)
                        .line_height(line_height),
                )
            })
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .min_h(line_height)
                    .pl(spacing::S0)
                    .when(line_numbers, |column| {
                        column
                            .border_l_1()
                            .border_color(theme.border.rgb())
                            .pl(spacing::S2)
                    })
                    .child(
                        gpui_kit::div()
                            .font_family(monospace_font())
                            .font_weight(gpui_kit::FontWeight::NORMAL)
                            .text_size(text_size)
                            .line_height(line_height)
                            .text_color(theme.foreground.rgb())
                            .when(wrap, |text| text.whitespace_normal())
                            .when(!wrap, |text| text.whitespace_nowrap())
                            .child(
                                StyledText::new(line.content.clone())
                                    .with_highlights(line.highlights.clone()),
                            ),
                    ),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_empty_and_trailing_lines() {
        let empty = CodePreviewContent::new("", None, false, true);
        assert_eq!(empty.lines.len(), 1);
        assert_eq!(empty.lines[0].content.as_ref(), "");

        let content = CodePreviewContent::new("olá 🪐\n\n", None, false, true);
        assert_eq!(content.lines.len(), 3);
        assert_eq!(content.lines[0].content.as_ref(), "olá 🪐");
        assert!(content.lines.iter().all(|line| line.highlights.is_empty()));
    }

    #[test]
    fn clips_multiline_highlights_at_utf8_boundaries() {
        let content =
            CodePreviewContent::new("/* olá\n🪐 */\nlet café = 42;", Some("rust"), true, true);
        assert_eq!(content.lines[0].highlights[0].0, 0..7);
        assert_eq!(content.lines[1].highlights[0].0, 0..7);
        for line in &content.lines {
            for (range, _) in &line.highlights {
                assert!(line.content.get(range.clone()).is_some());
            }
        }
    }

    #[test]
    fn highlights_only_the_comment_syntax_supported_by_the_language() {
        assert!(!syntax_highlights("# comentário", Some("python"), true).is_empty());
        assert!(syntax_highlights("# comentário", Some("rust"), true).is_empty());
        assert!(!syntax_highlights("// comentário", Some("rust"), true).is_empty());
        assert!(syntax_highlights("// comentário", Some("python"), true).is_empty());
    }

    #[test]
    fn uses_the_requested_theme_and_can_disable_highlighting() {
        let dark = CodePreviewContent::new("let a = 42;", Some("rust"), true, true);
        let light = CodePreviewContent::new("let a = 42;", Some("rust"), true, false);
        assert_eq!(
            dark.lines[0].highlights[0].0,
            light.lines[0].highlights[0].0
        );
        assert_ne!(
            dark.lines[0].highlights[0].1.color,
            light.lines[0].highlights[0].1.color
        );
        let original = CodePreviewContent::new("let a = 42;", Some("rust"), false, true);
        assert!(original.lines[0].highlights.is_empty());
        assert_eq!(original.lines[0].content.as_ref(), "let a = 42;");
    }
}
