//! Events emitted by the settings controls; callbacks are shared across sections.
use super::navigation::{ClipXSection, SettingsSection};
use crate::state::ThemePreference;
use gpui_kit::{App, Window};
use std::rc::Rc;

#[derive(Clone, Copy)]
pub(crate) enum PreferenceToggle {
    Compact,
    Preview,
    Metadata,
    Syntax,
    HideOnBlur,
    KeepSearch,
}
#[derive(Clone, Copy)]
pub(crate) enum SettingsAction {
    Section(SettingsSection),
    ClipXSection(ClipXSection),
    Theme(ThemePreference),
    Toggle(PreferenceToggle, bool),
    Lines(u8),
    FontSize(u8),
    LoginStartup(bool),
    Apply,
    Restore,
    Discard,
    CaptureShortcuts,
    Releases,
    DataFolder,
    ClipXFolder,
    Logs,
}
pub(super) type OnAction = Rc<dyn Fn(SettingsAction, &mut Window, &mut App)>;
