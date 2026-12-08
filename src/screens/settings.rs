pub(super) mod pages;
pub(crate) use pages::{SettingsAction, SettingsSection};

use std::rc::Rc;

use gpui_kit::{App, Div, Window, prelude::*, px};

use crate::{
    components::{IconName, TextRole, column, icon, row, switch, text},
    login_startup::{self, LoginStatus},
    preferences::Preferences,
    state::{ThemePreference, ThemeState, use_theme},
    theme::{CARD_RADIUS, RgbExt, control_tokens, spacing},
};

const CAPTURES_INDEX: usize = 0;

const APPLICATIONS: [(&str, IconName, &str); 3] = [
    ("captures-enabled", IconName::Screenshot, "Capturas"),
    (
        "clipboard-enabled",
        IconName::Clipboard,
        "Área de transferência",
    ),
    ("drives-enabled", IconName::Cloud, "Drives"),
];

struct ApplicationState {
    enabled: bool,
}

pub(crate) struct SettingsState {
    applications: [ApplicationState; APPLICATIONS.len()],
    application_error: Option<String>,
    pub(crate) section: SettingsSection,
    clipx_section: pages::ClipXSection,
    pub(crate) draft: Preferences,
    saved: Preferences,
    pub(crate) draft_theme: ThemePreference,
    saved_theme: ThemePreference,
    pub(crate) message: Option<String>,
    pub(crate) message_error: bool,
    login_startup_status: Option<LoginStatus>,
    login_startup_error: bool,
}

impl SettingsState {
    pub(crate) fn new(cx: &App) -> Self {
        Self {
            applications: std::array::from_fn(|index| ApplicationState {
                enabled: index != CAPTURES_INDEX || crate::captures::enabled(cx),
            }),
            application_error: None,
            section: SettingsSection::General,
            clipx_section: pages::ClipXSection::default(),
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

pub(crate) fn apps_screen(
    settings: &SettingsState,
    on_application_change: impl Fn(usize, bool, &mut Window, &mut App) + 'static,
) -> Div {
    let theme = use_theme();
    column()
        .flex_1()
        .px(spacing::S10)
        .pt(spacing::S9)
        .gap(spacing::S8)
        .child(
            column()
                .gap(spacing::S2_5)
                .child(text(TextRole::PageTitle, "Apps"))
                .child(text(
                    TextRole::PageSubtitle,
                    "Ative ou desative os apps integrados ao Órbita.",
                )),
        )
        .child(
            column()
                .gap(spacing::S4)
                .child(text(TextRole::SectionTitle, "Aplicativos"))
                .child(application_list(settings, on_application_change))
                .children(
                    settings.application_error.clone().map(|error| {
                        text(TextRole::SmallLabel, error).text_color(theme.error.rgb())
                    }),
                ),
        )
}

fn application_list(
    settings: &SettingsState,
    on_change: impl Fn(usize, bool, &mut Window, &mut App) + 'static,
) -> Div {
    let theme = use_theme();
    let on_change = Rc::new(on_change);
    let version_column_width = px(154.0);
    let enabled_column_width = px(84.0);

    column()
        .rounded(CARD_RADIUS)
        .border_1()
        .border_color(theme.border.rgb())
        .overflow_hidden()
        .bg(theme.background.rgb())
        .child(
            row()
                .h(control_tokens::BUTTON_SM)
                .items_center()
                .pl(px(15.0))
                .bg(theme.sidebar.rgb())
                .child(text(TextRole::Monospace, "APLICATIVO").flex_1())
                .child(
                    text(TextRole::Monospace, "VERSÃO INSTALADA")
                        .w(version_column_width)
                        .flex_none(),
                )
                .child(
                    row()
                        .w(enabled_column_width)
                        .flex_none()
                        .justify_center()
                        .child(text(TextRole::Monospace, "ATIVADO")),
                ),
        )
        .children(
            APPLICATIONS
                .into_iter()
                .enumerate()
                .map(|(index, (id, app_icon, name))| {
                    let app = &settings.applications[index];
                    let on_change = Rc::clone(&on_change);
                    row()
                        .id(id)
                        .h(spacing::S10)
                        .items_center()
                        .pl(px(15.0))
                        .border_t_1()
                        .border_color(theme.border.rgb())
                        .child(
                            row()
                                .flex_1()
                                .items_center()
                                .gap(spacing::S2_5)
                                .child(icon(app_icon).text_color(theme.muted_foreground.rgb()))
                                .child(text(TextRole::Label, name)),
                        )
                        .child(
                            text(
                                TextRole::Monospace,
                                if index == CAPTURES_INDEX && crate::captures::AVAILABLE {
                                    crate::captures::VERSION
                                } else {
                                    "—"
                                },
                            )
                            .w(version_column_width)
                            .flex_none(),
                        )
                        .child(
                            row()
                                .w(enabled_column_width)
                                .flex_none()
                                .justify_center()
                                .child(switch(
                                    id,
                                    name,
                                    app.enabled,
                                    index != CAPTURES_INDEX || crate::captures::AVAILABLE,
                                    move |enabled, window, cx| {
                                        on_change(index, enabled, window, cx)
                                    },
                                )),
                        )
                }),
        )
}
