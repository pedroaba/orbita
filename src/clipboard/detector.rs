use std::sync::LazyLock;

use regex::Regex;

pub(super) struct Detection {
    pub kind: &'static str,
    pub language: Option<&'static str>,
}

static COLOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r"(?i)^(?:#(?:[0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})|rgba?\(\s*\d+\s*,\s*\d+\s*,\s*\d+\s*(?:,\s*[\d.]+\s*)?\)|hsla?\(\s*\d+\s*,\s*[\d.]+%?\s*,\s*[\d.]+%?\s*(?:,\s*[\d.]+\s*)?\))$",
).expect("valid color pattern")
});

static URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:https?|ftp|file)://[^\s/$.?#][^\s]*$").expect("valid URL pattern")
});

static CODE: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
        (r"\b(def|class|import|from|elif|lambda)\b", "python"),
        (
            r"\b(const|let|var|function|console\.log)\b|=>",
            "javascript",
        ),
        (
            r"(?i)\b(SELECT|INSERT|UPDATE|DELETE|FROM|WHERE|JOIN)\b",
            "sql",
        ),
        (r"^(#include|int main\(|void\s+\w+\()", "c"),
        (
            r"\b(fn\s+main|pub\s+fn|impl|struct|enum|match\s+)\b",
            "rust",
        ),
        (r"^(package\s+main|func\s+\w+\(|import\s*\()", "go"),
        (r"^(<!DOCTYPE\s+html|<html|<div|<span|<body)", "html"),
        (r"^(#!/bin/(bash|sh|zsh)|curl\s+|chmod\s+|sudo\s+)", "bash"),
    ]
    .into_iter()
    .map(|(pattern, language)| (Regex::new(pattern).expect("valid code pattern"), language))
    .collect()
});

/// Heurísticas do ClipX; a inferência opcional do Pygments não é necessária no Rust.
pub(super) fn detect(content: &str) -> Detection {
    let stripped = content.trim();

    if COLOR.is_match(stripped) {
        return Detection {
            kind: "color",
            language: None,
        };
    }

    if URL.is_match(stripped) {
        return Detection {
            kind: "url",
            language: None,
        };
    }

    if (stripped.starts_with('{') || stripped.starts_with('['))
        && serde_json::from_str::<serde_json::Value>(stripped).is_ok()
    {
        return Detection {
            kind: "code",
            language: Some("json"),
        };
    }

    for (pattern, language) in CODE.iter() {
        if pattern.is_match(content) {
            return Detection {
                kind: "code",
                language: Some(language),
            };
        }
    }

    let symbols = [";", "{", "}", "(", ")", "=>", "==", "!=", "::", "->"];

    if symbols
        .iter()
        .filter(|symbol| content.contains(**symbol))
        .count()
        >= 3
    {
        return Detection {
            kind: "code",
            language: Some("code"),
        };
    }

    Detection {
        kind: "text",
        language: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_clipx_content_types_without_changing_the_input() {
        for (content, kind, language) in [
            ("Olá 🪐", "text", None),
            ("  https://example.com/path?q=1\n", "url", None),
            ("#515bc0", "color", None),
            ("rgba(10, 20, 30, 0.5)", "color", None),
            ("{\"answer\": 42}", "code", Some("json")),
            ("pub fn main() {}", "code", Some("rust")),
            ("SELECT * FROM clips", "code", Some("sql")),
        ] {
            let detection = detect(content);

            assert_eq!(
                (detection.kind, detection.language),
                (kind, language),
                "{content}"
            );
        }
    }
}
