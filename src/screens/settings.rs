use gpui::{App, ClickEvent, Div, Hsla, Window, prelude::*, px, transparent_black};

use crate::{
    components::{IconName, SwitchState, TextRole, column, divider, icon, row, switch, text},
    login_startup::{self, LoginStatus},
    state::use_theme,
    theme::{CARD_RADIUS, CONTROL_RADIUS, RgbExt, control_tokens, spacing},
};

const APPLICATIONS: [(IconName, &str); 3] = [
    (IconName::Screenshot, "Capturas"),
    (IconName::Clipboard, "Área de transferência"),
    (IconName::Cloud, "Drives"),
];

pub(crate) struct SettingsState {
    pub(crate) update_check_attempted: bool,
    pub(crate) automatic_updates_enabled: bool,
    automatic_updates_switch: SwitchState,
    login_startup_status: Option<LoginStatus>,
    login_startup_error: bool,
    login_startup_switch: SwitchState,
}

impl SettingsState {
    pub(crate) fn new(cx: &App) -> Self {
        Self {
            update_check_attempted: false,
            automatic_updates_enabled: true,
            automatic_updates_switch: SwitchState::new(cx),
            login_startup_status: None,
            login_startup_error: false,
            login_startup_switch: SwitchState::new(cx),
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

pub(crate) fn settings_screen(
    settings: &SettingsState,
    window: &Window,
    on_check_updates: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_automatic_updates_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    on_login_startup_change: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Div {
    let theme = use_theme();

    let check_updates = row()
        .id("check-updates")
        .tab_index(0)
        .h(control_tokens::BUTTON_SM)
        .w(px(184.0))
        .flex_none()
        .items_center()
        .gap(spacing::S1)
        .px(spacing::S2)
        .rounded(CONTROL_RADIUS)
        .border_2()
        .border_color(transparent_black())
        .bg(theme.foreground.rgb())
        .hover(|style| style.bg(Hsla::from(theme.foreground.rgb()).opacity(0.88)))
        .active(|style| style.bg(Hsla::from(theme.foreground.rgb()).opacity(0.78)))
        .focus(|style| style.border_color(theme.focus.rgb()))
        .on_click(on_check_updates)
        .child(icon(IconName::Sync).text_color(theme.background.rgb()))
        .child(
            text(TextRole::SmallLabel, "Verificar atualizações").text_color(theme.background.rgb()),
        );

    let update_status = row()
        .h(control_tokens::BUTTON_SM)
        .items_center()
        .gap(spacing::S1_5)
        .px(spacing::S3)
        .rounded(CONTROL_RADIUS)
        .bg(theme.card.rgb())
        .border_1()
        .border_color(theme.border.rgb())
        .child(icon(IconName::Info).text_color(theme.muted_foreground.rgb()))
        .child(
            text(TextRole::SmallLabel, "Verificação indisponível")
                .text_color(theme.muted_foreground.rgb()),
        );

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
                    "Gerencie a inicialização do Órbita e as atualizações dos seus apps.",
                )),
        )
        .child(
            column()
                .mt(spacing::S7)
                .gap(spacing::S3_5)
                .child(
                    row()
                        .items_center()
                        .justify_between()
                        .child(text(TextRole::SectionTitle, "Atualizações"))
                        .child(
                            row()
                                .items_center()
                                .gap(spacing::S4)
                                .children(settings.update_check_attempted.then_some(update_status))
                                .child(check_updates),
                        ),
                )
                .child(installed_versions()),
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

fn installed_versions() -> Div {
    let theme = use_theme();
    // As versões instaladas ficam em aberto até que os apps sejam integrados.
    let version_column_width = px(154.0);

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
                ),
        )
        .children(APPLICATIONS.into_iter().map(|(app_icon, name)| {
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
                    text(TextRole::Monospace, "—")
                        .w(version_column_width)
                        .flex_none(),
                )
        }))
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
