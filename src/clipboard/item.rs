#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ClipItem {
    pub id: i64,
    pub content: String,
    pub kind: String,
    pub language: Option<String>,
    pub is_pinned: bool,
    pub char_count: usize,
    pub line_count: usize,
    pub created_at: String,
    pub updated_at: String,
}

impl ClipItem {
    pub(crate) fn kind_label(&self) -> &str {
        match self.kind.as_str() {
            "code" => "Código",
            "url" => "Link",
            "color" => "Cor",
            _ => "Texto",
        }
    }

    pub(crate) fn summary(&self) -> String {
        self.content
            .split_whitespace()
            .flat_map(|word| word.chars().chain(std::iter::once(' ')))
            .take(160)
            .collect::<String>()
            .trim_end()
            .to_owned()
    }
}
