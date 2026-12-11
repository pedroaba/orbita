//! Current preferences, immediate persistence and side effects for settings.
use super::{
    actions::{PreferenceToggle, SettingsAction},
    apps::{APPLICATIONS, CAPTURES_INDEX},
    navigation::{ClipXSection, SettingsSection},
};
use crate::clipx_shortcuts::{ClipXShortcuts, ShortcutAction};
use crate::{
    login_startup::{self, LoginStatus},
    preferences::Preferences,
    state::{ThemePreference, ThemeState},
};
use gpui_kit::App;

pub(super) struct ApplicationState {
    pub(super) enabled: bool,
}

pub(crate) struct SettingsState {
    pub(super) applications: [ApplicationState; APPLICATIONS.len()],
    pub(super) application_error: Option<String>,
    pub(crate) section: SettingsSection,
    pub(super) clipx_section: ClipXSection,
    pub(super) spix_pending: [Option<String>; 2],
    pub(super) recording_spix: Option<usize>,
    pub(super) recording_shortcut: Option<ShortcutAction>,
    pub(crate) preferences: Preferences,
    pub(crate) theme_preference: ThemePreference,
    pub(crate) message: Option<String>,
    pub(crate) message_error: bool,
    pub(super) login_startup_status: Option<LoginStatus>,
    pub(super) login_startup_error: bool,
}

impl SettingsState {
    pub(crate) fn new(cx: &App) -> Self {
        Self {
            applications: std::array::from_fn(|index| ApplicationState {
                enabled: match index {
                    CAPTURES_INDEX => crate::captures::enabled(cx),
                    2 => crate::drives::enabled(cx),
                    _ => true,
                },
            }),
            application_error: None,
            section: SettingsSection::General,
            clipx_section: ClipXSection::default(),
            recording_shortcut: None,
            recording_spix: None,
            spix_pending: [None, None],
            preferences: cx.global::<Preferences>().clone(),
            theme_preference: ThemeState::preference(),
            message: None,
            message_error: false,
            login_startup_status: None,
            login_startup_error: false,
        }
    }

    pub(crate) fn captures_enabled(&self) -> bool {
        self.applications[CAPTURES_INDEX].enabled
    }

    pub(crate) fn set_application_enabled(&mut self, index: usize, enabled: bool, cx: &mut App) {
        if index == CAPTURES_INDEX {
            self.application_error = crate::captures::set_enabled(enabled, cx).err();
            if self.application_error.is_some() {
                return;
            }
        }
        if index == 2 {
            crate::drives::set_enabled(enabled, cx);
        }
        self.applications[index].enabled = enabled;
    }

    pub(crate) fn sync_theme(&mut self) {
        self.theme_preference = ThemeState::preference();
    }

    pub(crate) fn enter(&mut self) {
        self.sync_theme();
        self.refresh_login_startup();
    }

    fn set_theme(&mut self, preference: ThemePreference, cx: &mut App) {
        if let Err(error) = ThemeState::apply(preference, cx) {
            self.message = Some(format!("Não foi possível salvar o tema: {error}"));
            self.message_error = true;
        }
        self.sync_theme();
    }

    // Publish only persisted values: a failed write must leave the live UI unchanged.
    fn persist_preferences(
        &mut self,
        next: Preferences,
        persist: impl FnOnce(&Preferences) -> Result<(), String>,
    ) -> bool {
        if let Err(error) = persist(&next) {
            self.message = Some(error);
            self.message_error = true;
            return false;
        }
        self.preferences = next;
        self.message = None;
        self.message_error = false;
        true
    }

    fn update_preferences(&mut self, change: impl FnOnce(&mut Preferences), cx: &mut App) {
        let mut next = self.preferences.clone();
        change(&mut next);
        if self.persist_preferences(next, Preferences::save) {
            cx.set_global(self.preferences.clone());
            cx.refresh_windows();
        }
    }

    pub(crate) fn refresh_login_startup(&mut self) {
        self.login_startup_status = match login_startup::status() {
            Ok(status) => Some(status),
            Err(error) => {
                eprintln!("Não foi possível ler a configuração de início de sessão: {error}");
                None
            }
        };
        self.login_startup_error = false;
    }

    pub(crate) fn set_login_startup(&mut self, enabled: bool) {
        match login_startup::set_enabled(enabled) {
            Ok(status) => {
                self.login_startup_status = Some(status);
                self.login_startup_error = false;
            }
            Err(error) => {
                eprintln!("Não foi possível alterar o início de sessão: {error}");
                if let Ok(status) = login_startup::status() {
                    self.login_startup_status = Some(status);
                }
                self.login_startup_error = true;
            }
        }
    }
}

impl SettingsState {
    pub(crate) fn handle(&mut self, action: SettingsAction, cx: &mut App) {
        self.message = None;
        self.message_error = false;
        match action {
            SettingsAction::Section(section) => {
                self.cancel_shortcut_recording(cx);
                self.section = section;
            }
            SettingsAction::ClipXSection(section) => {
                self.cancel_shortcut_recording(cx);
                self.clipx_section = section;
            }
            SettingsAction::RecordClipX(action) => self.start_shortcut_recording(action, cx),
            SettingsAction::ResetClipX(action) => self.restore_shortcut(action, cx),
            SettingsAction::CancelRecording => self.cancel_shortcut_recording(cx),
            SettingsAction::Theme(theme) => self.set_theme(theme, cx),
            SettingsAction::Lines(lines) => {
                self.update_preferences(|prefs| prefs.content_lines = lines, cx)
            }
            SettingsAction::FontSize(size) => {
                self.update_preferences(|prefs| prefs.preview_font_size = size, cx)
            }
            SettingsAction::Toggle(setting, value) => self.update_preferences(
                |prefs| match setting {
                    PreferenceToggle::Compact => prefs.compact_list = value,
                    PreferenceToggle::Preview => prefs.show_preview = value,
                    PreferenceToggle::Metadata => prefs.show_metadata = value,
                    PreferenceToggle::Syntax => prefs.syntax_highlighting = value,
                    PreferenceToggle::HideOnBlur => prefs.hide_on_blur = value,
                    PreferenceToggle::KeepSearch => prefs.keep_search = value,
                },
                cx,
            ),
            SettingsAction::LoginStartup(value) => self.set_login_startup(value),
            SettingsAction::Restore => {
                let defaults = Preferences::default();
                match self.section {
                    SettingsSection::General => self.set_theme(ThemePreference::System, cx),
                    SettingsSection::ClipX if self.clipx_section == ClipXSection::List => self
                        .update_preferences(
                            |prefs| {
                                prefs.compact_list = defaults.compact_list;
                                prefs.show_preview = defaults.show_preview;
                                prefs.content_lines = defaults.content_lines;
                                prefs.show_metadata = defaults.show_metadata;
                                prefs.preview_font_size = defaults.preview_font_size;
                                prefs.syntax_highlighting = defaults.syntax_highlighting;
                            },
                            cx,
                        ),
                    SettingsSection::ClipX if self.clipx_section == ClipXSection::Window => self
                        .update_preferences(
                            |prefs| {
                                prefs.hide_on_blur = defaults.hide_on_blur;
                                prefs.keep_search = defaults.keep_search;
                            },
                            cx,
                        ),
                    SettingsSection::ClipX if self.clipx_section == ClipXSection::Shortcuts => {
                        self.cancel_shortcut_recording(cx);
                        if let Err(error) = ClipXShortcuts::default().save(cx) {
                            self.message = Some(error);
                            self.message_error = true;
                        }
                    }
                    _ => {}
                }
            }
            SettingsAction::RecordSpix(index) => {
                self.cancel_shortcut_recording(cx);
                self.recording_spix = Some(index);
                #[cfg(target_os = "macos")]
                {
                    crate::clipboard::set_shortcut_recording(true, cx);
                    crate::shortcuts::set_recording(true, cx);
                }
            }
            SettingsAction::KeyboardSettings => {
                self.cancel_shortcut_recording(cx);
                cx.open_url("x-apple.systempreferences:com.apple.Keyboard-Settings.extension");
            }
            SettingsAction::Releases => cx.open_url("https://github.com/pedroaba/orbita/releases"),
            SettingsAction::DataFolder => {
                if let Some(path) = dirs::data_dir().map(|path| path.join("Orbita")) {
                    cx.reveal_path(&path);
                } else {
                    self.message = Some("Diretório de dados indisponível.".into());
                    self.message_error = true;
                }
            }
            SettingsAction::ClipXFolder => {
                let path = std::env::var_os("ORBITA_CLIPBOARD_DB")
                    .map(std::path::PathBuf::from)
                    .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
                    .or_else(|| dirs::data_dir().map(|path| path.join("Orbita").join("clipx")));
                if let Some(path) = path {
                    cx.reveal_path(&path);
                } else {
                    self.message = Some("Diretório do ClipX indisponível.".into());
                    self.message_error = true;
                }
            }
            SettingsAction::Logs => {
                #[cfg(target_os = "macos")]
                crate::telemetry::open(cx);
            }
        }
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
