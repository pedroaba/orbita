//! Settings entry points; each section owns its presentation module.
mod actions;
mod apps;
mod clipx;
mod components;
mod general;
mod navigation;
mod shortcut_editor;
mod spix;
mod state;
mod updates;
mod view;

pub(crate) use actions::SettingsAction;
pub(crate) use apps::apps_screen;
pub(crate) use navigation::SettingsSection;
pub(crate) use state::SettingsState;
pub(crate) use view::settings_screen;
