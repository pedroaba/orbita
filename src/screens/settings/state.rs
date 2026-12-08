//! Shared draft, persistence and side effects for all settings sections.
use super::{
    actions::{PreferenceToggle, SettingsAction},
    apps::{APPLICATIONS, CAPTURES_INDEX},
    navigation::{ClipXSection, SettingsSection},
};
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
    pub(crate) draft: Preferences,
    saved: Preferences,
    pub(crate) draft_theme: ThemePreference,
    saved_theme: ThemePreference,
    pub(crate) message: Option<String>,
    pub(crate) message_error: bool,
    pub(super) login_startup_status: Option<LoginStatus>,
    pub(super) login_startup_error: bool,
}

impl SettingsState {
    pub(crate) fn new(cx: &App) -> Self {
        Self {
            applications: std::array::from_fn(|index| ApplicationState {
                enabled: index != CAPTURES_INDEX || crate::captures::enabled(cx),
            }),
            application_error: None,
            section: SettingsSection::General,
            clipx_section: ClipXSection::default(),
            draft: cx.global::<Preferences>().clone(),
            saved: cx.global::<Preferences>().clone(),
            draft_theme: ThemeState::preference(),
            saved_theme: ThemeState::preference(),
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
        self.applications[index].enabled = enabled;
    }

    pub(crate) fn dirty(&self) -> bool {
        self.draft != self.saved || self.draft_theme != self.saved_theme
    }

    pub(crate) fn sync_theme(&mut self) {
        if self.draft_theme == self.saved_theme {
            self.saved_theme = ThemeState::preference();
            self.draft_theme = self.saved_theme;
        }
    }

    pub(crate) fn enter(&mut self) {
        self.sync_theme();
        self.refresh_login_startup();
    }

    pub(crate) fn discard(&mut self) {
        self.draft = self.saved.clone();
        self.draft_theme = self.saved_theme;
        self.message = None;
    }

    pub(crate) fn apply(&mut self, cx: &mut App) -> bool {
        let previous_theme = ThemeState::preference();
        let result = ThemeState::apply(self.draft_theme, cx)
            .map_err(|error| format!("Não foi possível salvar o tema: {error}"))
            .and_then(|()| self.draft.save());
        if let Err(error) = result {
            let rollback = ThemeState::apply(previous_theme, cx);
            self.message = Some(match rollback {
                Ok(()) => error,
                Err(rollback) => {
                    format!("{error} Não foi possível restaurar o tema anterior: {rollback}")
                }
            });
            self.message_error = true;
            return false;
        }
        self.saved = self.draft.clone();
        self.saved_theme = self.draft_theme;
        cx.set_global(self.saved.clone());
        cx.refresh_windows();
        self.message = Some("Preferências aplicadas.".into());
        self.message_error = false;
        true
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
            SettingsAction::Section(section) => self.section = section,
            SettingsAction::ClipXSection(section) => self.clipx_section = section,
            SettingsAction::Theme(theme) => self.draft_theme = theme,
            SettingsAction::Lines(lines) => self.draft.content_lines = lines,
            SettingsAction::FontSize(size) => self.draft.preview_font_size = size,
            SettingsAction::Toggle(setting, value) => match setting {
                PreferenceToggle::Compact => self.draft.compact_list = value,
                PreferenceToggle::Preview => self.draft.show_preview = value,
                PreferenceToggle::Metadata => self.draft.show_metadata = value,
                PreferenceToggle::Syntax => self.draft.syntax_highlighting = value,
                PreferenceToggle::HideOnBlur => self.draft.hide_on_blur = value,
                PreferenceToggle::KeepSearch => self.draft.keep_search = value,
            },
            SettingsAction::LoginStartup(value) => self.set_login_startup(value),
            SettingsAction::Apply => {
                self.apply(cx);
            }
            SettingsAction::Discard => self.discard(),
            SettingsAction::Restore => {
                let defaults = Preferences::default();
                match self.section {
                    SettingsSection::General => self.draft_theme = ThemePreference::System,
                    SettingsSection::ClipX if self.clipx_section == ClipXSection::List => {
                        self.draft.compact_list = defaults.compact_list;
                        self.draft.show_preview = defaults.show_preview;
                        self.draft.content_lines = defaults.content_lines;
                        self.draft.show_metadata = defaults.show_metadata;
                        self.draft.preview_font_size = defaults.preview_font_size;
                        self.draft.syntax_highlighting = defaults.syntax_highlighting;
                    }
                    SettingsSection::ClipX if self.clipx_section == ClipXSection::Window => {
                        self.draft.hide_on_blur = defaults.hide_on_blur;
                        self.draft.keep_search = defaults.keep_search;
                    }
                    _ => {}
                }
            }
            SettingsAction::CaptureShortcuts => {
                #[cfg(target_os = "macos")]
                if let Err(error) = crate::shortcuts::open_settings(cx) {
                    self.message = Some(format!("Não foi possível abrir os atalhos: {error}"));
                    self.message_error = true;
                }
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
