use std::rc::Rc;

use gpui::{App, Div, Window, prelude::*, px};

use crate::{
    components::{IconName, SwitchState, TextRole, column, divider, icon, row, switch, text},
    login_startup::{self, LoginStatus},
    state::use_theme,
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
    control: SwitchState,
}

pub(crate) struct SettingsState {
    applications: [ApplicationState; APPLICATIONS.len()],
    application_error: Option<String>,
    pub(crate) automatic_updates_enabled: bool,
    automatic_updates_switch: SwitchState,
    login_startup_status: Option<LoginStatus>,
    login_startup_error: bool,
    login_startup_switch: SwitchState,
}

impl SettingsState {
    pub(crate) fn new(cx: &App) -> Self {
        Self {
            applications: std::array::from_fn(|index| ApplicationState {
                enabled: index != CAPTURES_INDEX || crate::captures::enabled(cx),
                control: SwitchState::new(cx),
            }),
            application_error: None,
            automatic_updates_enabled: true,
            automatic_updates_switch: SwitchState::new(cx),
            login_startup_status: None,
            login_startup_error: false,
            login_startup_switch: SwitchState::new(cx),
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
    window: &Window,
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
                .child(application_list(settings, window, on_application_change))
                .children(
                    settings.application_error.clone().map(|error| {
                        text(TextRole::SmallLabel, error).text_color(theme.error.rgb())
                    }),
                ),
        )
}

pub(crate) fn settings_screen(
    settings: &SettingsState,
    window: &Window,
    on_application_change: impl Fn(usize, bool, &mut Window, &mut App) + 'static,
    on_automatic_updates_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    on_login_startup_change: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Div {
    let theme = use_theme();

    column()
        .flex_1()
        .px(spacing::S10)
        .pt(px(45.0))
        .child(
            column()
                .gap(spacing::S2_5)
                .child(text(TextRole::PageTitle, "Configurações"))
                .child(text(
                    TextRole::PageSubtitle,
                    "Gerencie os apps, as atualizações e a inicialização do Órbita.",
                )),
        )
        .child(
            column()
                .mt(spacing::S7)
                .gap(spacing::S3_5)
                .child(text(TextRole::SectionTitle, "Aplicativos"))
                .child(application_list(settings, window, on_application_change))
                .children(
                    settings.application_error.clone().map(|error| {
                        text(TextRole::SmallLabel, error).text_color(theme.error.rgb())
                    }),
                ),
        )
        .child(
            column()
                .mt(px(22.0))
                .rounded(CARD_RADIUS)
                .border_1()
                .border_color(theme.border.rgb())
                .bg(theme.background.rgb())
                .child(preference_row(
                    "Verificar atualizações automaticamente",
                    "Ao iniciar o Órbita, quando a verificação estiver disponível.",
                    false,
                    switch(
                        "automatic-updates",
                        settings.automatic_updates_enabled,
                        true,
                        &settings.automatic_updates_switch,
                        window,
                        on_automatic_updates_change,
                    ),
                ))
                .when(login_startup::is_supported(), |panel| {
                    let description = match settings.login_startup_status {
                        None => "Não foi possível ler a configuração de início de sessão.",
                        Some(_) if settings.login_startup_error => {
                            "Não foi possível salvar a alteração. Tente novamente."
                        }
                        Some(LoginStatus::RequiresApproval) => {
                            "Autorize o Órbita em Ajustes do Sistema › Geral › Itens de Início."
                        }
                        Some(_) => "Abra o Órbita automaticamente ao entrar no macOS.",
                    };
                    panel.child(divider()).child(preference_row(
                        "Iniciar com o macOS",
                        description,
                        settings.login_startup_error || settings.login_startup_status.is_none(),
                        switch(
                            "login-startup",
                            matches!(
                                settings.login_startup_status,
                                Some(LoginStatus::Enabled | LoginStatus::RequiresApproval)
                            ),
                            settings.login_startup_status.is_some(),
                            &settings.login_startup_switch,
                            window,
                            on_login_startup_change,
                        ),
                    ))
                }),
        )
}

fn application_list(
    settings: &SettingsState,
    window: &Window,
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
                                    app.enabled,
                                    index != CAPTURES_INDEX || crate::captures::AVAILABLE,
                                    &app.control,
                                    window,
                                    move |enabled, window, cx| {
                                        on_change(index, enabled, window, cx)
                                    },
                                )),
                        )
                }),
        )
}

fn preference_row(
    title: &'static str,
    description: &'static str,
    error: bool,
    control: impl IntoElement,
) -> Div {
    let theme = use_theme();
    let color = if error {
        theme.error
    } else {
        theme.muted_foreground
    };

    row()
        .h(spacing::S14)
        .items_center()
        .justify_between()
        .pl(px(15.0))
        .pr(px(11.0))
        .child(
            column()
                .gap(px(3.0))
                .child(text(TextRole::Label, title))
                .child(
                    text(TextRole::SmallLabel, description)
                        .font_weight(crate::theme::typography_tokens::NORMAL)
                        .line_height(px(19.0))
                        .text_color(color.rgb()),
                ),
        )
        .child(control)
}
