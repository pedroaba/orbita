use gpui_kit::Global;

use super::item::ClipItem;

/// Estado da interface, atualizado somente depois da leitura ou gravação no banco.
pub(crate) struct ClipboardHistory {
    items: Vec<ClipItem>,
    pub(crate) loading: bool,
    pub(crate) error: Option<String>,
    pub(crate) shortcut_error: Option<String>,
    pub(crate) deleted: Option<ClipItem>,
}

impl Global for ClipboardHistory {}

impl Default for ClipboardHistory {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            loading: true,
            error: None,
            shortcut_error: None,
            deleted: None,
        }
    }
}

impl ClipboardHistory {
    pub(crate) fn items(&self) -> &[ClipItem] {
        &self.items
    }

    pub(super) fn replace(&mut self, items: Vec<ClipItem>) {
        self.items = items;
        self.loading = false;
        self.error = None;
    }
}
