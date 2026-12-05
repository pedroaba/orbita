use super::item::ClipItem;

pub(super) enum ClipboardEvent {
    TextCaptured(String),
    TogglePin(i64),
    Delete(ClipItem),
    Restore(ClipItem),
    Touch(i64),
    Reload,
}
