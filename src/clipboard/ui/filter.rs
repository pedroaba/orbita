use super::super::item::ClipItem;

pub(super) fn reconcile_selection(
    items: &[ClipItem],
    selected: Option<i64>,
    previous_index: usize,
) -> Option<i64> {
    if items.iter().any(|item| Some(item.id) == selected) {
        selected
    } else {
        items
            .get(previous_index.min(items.len().saturating_sub(1)))
            .map(|item| item.id)
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Filter {
    #[default]
    All,
    Text,
    Code,
    Url,
    Color,
    Pinned,
}

impl Filter {
    pub const ALL: [Self; 6] = [
        Self::All,
        Self::Text,
        Self::Code,
        Self::Url,
        Self::Color,
        Self::Pinned,
    ];

    #[deprecated = "Unuse filters"]
    pub fn _label(self) -> &'static str {
        match self {
            Self::All => "Todos",
            Self::Text => "Texto",
            Self::Code => "Código",
            Self::Url => "Links",
            Self::Color => "Cores",
            Self::Pinned => "Fixados",
        }
    }

    pub fn matches(self, item: &ClipItem, query: &str) -> bool {
        let matches_type = match self {
            Self::All => true,
            Self::Pinned => item.is_pinned,
            Self::Text => item.kind == "text",
            Self::Code => item.kind == "code",
            Self::Url => item.kind == "url",
            Self::Color => item.kind == "color",
        };

        matches_type && item.content.to_lowercase().contains(query)
    }

    pub fn next(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|filter| *filter == self)
            .unwrap_or(0);

        Self::ALL[(index + 1) % Self::ALL.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: i64, content: &str, kind: &str, pinned: bool) -> ClipItem {
        ClipItem {
            id,
            content: content.to_owned(),
            kind: kind.to_owned(),
            language: None,
            is_pinned: pinned,
            char_count: content.chars().count(),
            line_count: 1,
            created_at: "2026-12-04 12:00:00".into(),
            updated_at: "2026-12-04 12:00:00".into(),
        }
    }

    #[test]
    fn combines_unicode_search_with_type_and_pin_filters() {
        let text = item(1, "Olá, Órbita 🪐", "text", false);
        let link = item(2, "https://orbita.example", "url", true);

        assert!(Filter::All.matches(&text, "olá"));
        assert!(!Filter::Url.matches(&text, "olá"));
        assert!(Filter::Url.matches(&link, "orbita"));
        assert!(Filter::Pinned.matches(&link, "orbita"));
        assert!(!Filter::Pinned.matches(&text, ""));
        assert!(!Filter::All.matches(&text, "não existe"));
    }

    #[test]
    fn keeps_the_selected_identity_when_new_items_arrive_or_the_order_changes() {
        let items = [
            item(3, "novo", "text", false),
            item(2, "mesmo", "text", true),
            item(1, "mesmo", "text", false),
        ];

        assert_eq!(reconcile_selection(&items, Some(1), 0), Some(1));
    }

    #[test]
    fn selects_the_nearest_remaining_item_after_deletion() {
        let items = [
            item(1, "primeiro", "text", false),
            item(2, "segundo", "text", false),
        ];

        assert_eq!(reconcile_selection(&items, Some(3), 2), Some(2));
        assert_eq!(reconcile_selection(&[], Some(3), 0), None);
    }

    #[test]
    fn summary_is_bounded_and_preserves_unicode_boundaries() {
        let text = item(1, &"🪐".repeat(500), "text", false);

        assert_eq!(text.summary().chars().count(), 160);
        assert_eq!(item(2, "a\r\n b\t c", "text", false).summary(), "a b c");
    }
}
