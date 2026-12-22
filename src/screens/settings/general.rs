//! Global theme, startup and shared diagnostics.
use super::{
    SettingsState,
    actions::{OnAction, SettingsAction},
    components::{action_button, panel, preference},
};
use crate::{
    assets,
    components::{IconName, TextRole, button, column, icon, row, switch, text},
    login_startup::{self, LoginStatus},
    state::{ThemePreference, use_theme},
    theme::{RgbExt, spacing},
};
use gpui_kit::{
    App, Div, ObjectFit,
    component::{
        Disableable, Selectable,
        button::{ButtonCustomVariant, ButtonVariants},
    },
    img,
    prelude::*,
    px,
};
use std::rc::Rc;

pub(super) fn render(settings: &SettingsState, handler: &OnAction, cx: &App) -> Div {
    let theme = use_theme();

    let theme_options = [
        (
            "Claro",
            "Interface clara e de alto contraste.",
            assets::THEME_LIGHT,
            IconName::Sun,
            ThemePreference::Light,
        ),
        (
            "Escuro",
            "Interface escura para ambientes de pouca luz.",
            assets::THEME_DARK,
            IconName::Moon,
            ThemePreference::Dark,
        ),
        (
            "Sistema",
            "Segue o tema do seu sistema.",
            assets::THEME_SYSTEM,
            IconName::Desktop,
            ThemePreference::System,
        ),
    ];

    column()
        .gap(spacing::S5)
        .child(
            panel().child(
                column()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(76.))
                    .gap_1()
                    .p(spacing::S4)
                    .child(text(TextRole::Label, "Tema"))
                    .child(
                        text(
                            TextRole::Body,
                            "Define a aparência de todas as janelas do Órbita.",
                        )
                        .text_size(px(12.))
                        .line_height(px(18.)),
                    )
                    .child(row().gap(px(12.)).flex_wrap().children(
                        theme_options.into_iter().enumerate().map(
                            |(index, (label, description, image, theme_icon, preference))| {
                                let selected = settings.theme_preference == preference;
                                let handler = Rc::clone(handler);
                                button(("settings-theme", index))
                                    .custom(
                                        ButtonCustomVariant::new(cx)
                                            .color(theme.focus.rgb().into())
                                            .foreground(theme.foreground.rgb().into())
                                            .hover(theme.background.rgb().into())
                                            .active(theme.background.rgb().into()),
                                    )
                                    .selected(selected)
                                    .toggled(selected)
                                    .accessibility_label(label)
                                    .w(px(240.))
                                    .h(px(220.))
                                    .p(px(12.))
                                    .border_2()
                                    .border_color(
                                        if selected { theme.focus } else { theme.border }.rgb(),
                                    )
                                    .bg(theme.background.rgb())
                                    .rounded(px(10.))
                                    .child(
                                        column()
                                            .w_full()
                                            .min_w_0()
                                            .gap(px(12.))
                                            .whitespace_normal()
                                            .child(
                                                img(image)
                                                    .w_full()
                                                    .h(px(120.))
                                                    .object_fit(ObjectFit::Contain),
                                            )
                                            .child(
                                                row()
                                                    .items_start()
                                                    .gap(px(8.))
                                                    .child(
                                                        icon(theme_icon)
                                                            .size(px(20.))
                                                            .mt(px(2.))
                                                            .text_color(
                                                                if selected {
                                                                    theme.focus
                                                                } else {
                                                                    theme.foreground
                                                                }
                                                                .rgb(),
                                                            ),
                                                    )
                                                    .child(
                                                        column()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .gap(px(4.))
                                                            .child(text(TextRole::Label, label))
                                                            .child(
                                                                text(TextRole::Body, description)
                                                                    .text_size(px(12.))
                                                                    .line_height(px(18.))
                                                                    .whitespace_normal(),
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .on_click(move |_, window, cx| {
                                        handler(SettingsAction::Theme(preference), window, cx)
                                    })
                            },
                        ),
                    )),
            ),
        )
        .when(login_startup::is_supported(), |content| {
            let handler = Rc::clone(handler);
            let label = if cfg!(target_os = "linux") {
                "Iniciar com o Linux"
            } else {
                "Iniciar com o macOS"
            };
            let description = match settings.login_startup_status {
                None => "Não foi possível ler a configuração de início de sessão.",
                _ if settings.login_startup_error => "Não foi possível salvar. Tente novamente.",
                Some(LoginStatus::RequiresApproval) => {
                    "Autorize em Ajustes do Sistema › Geral › Itens de Início."
                }
                _ if cfg!(target_os = "linux") => {
                    "Abra o Órbita ao iniciar a sessão. Esta opção é aplicada imediatamente."
                }
                _ => "Abra o Órbita ao entrar no macOS. Esta opção é aplicada imediatamente.",
            };
            content.child(panel().child(preference(
                label,
                description,
                switch(
                    "settings-startup",
                    label,
                    matches!(
                        settings.login_startup_status,
                        Some(LoginStatus::Enabled | LoginStatus::RequiresApproval)
                    ),
                    settings.login_startup_status.is_some(),
                    move |value, window, cx| {
                        handler(SettingsAction::LoginStartup(value), window, cx)
                    },
                ),
            )))
        })
        .child(text(
            TextRole::Metadata,
            "Escala da interface e movimento serão adicionados em uma próxima etapa.",
        ))
        .child(
            panel().child(preference(
                "Dados e diagnóstico do Órbita",
                "Acesse os arquivos de configuração e os registros de todos os apps.",
                row()
                    .gap(spacing::S2)
                    .child(action_button(
                        "data-folder",
                        "Abrir pasta de dados",
                        SettingsAction::DataFolder,
                        handler,
                    ))
                    .child(
                        action_button("settings-logs", "Ver logs", SettingsAction::Logs, handler)
                            .disabled(!cfg!(target_os = "macos")),
                    ),
            )),
        )
}
