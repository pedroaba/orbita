use gpui_kit::{
    App, Div, ParentElement, Stateful, Styled,
    component::{Disableable, button::ButtonVariants},
    prelude::*,
    px,
};

use crate::{
    components::{IconName, TextRole, button, column, grid, icon, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};

struct ApplicationCardComponentProps {
    icon_name: IconName,
    app_name: &'static str,
    app_description: &'static str,
}

fn application_card_component(app: ApplicationCardComponentProps) -> Stateful<Div> {
    let theme = use_theme();

    let icon_box = column()
        .size(px(38.0))
        .justify_center()
        .items_center()
        .bg(theme.icon_box.rgb())
        .rounded(spacing::S2)
        .child(icon(app.icon_name).text_color(theme.accent.rgb()));

    column()
        .id(app.app_name)
        .whitespace_normal()
        .h(px(188.0))
        .border_1()
        .border_color(theme.border.rgb())
        .bg(theme.card.rgb())
        .px(spacing::S5)
        .pt(spacing::S5)
        .gap_y(px(7.0))
        .rounded(spacing::S2)
        .child(icon_box)
        .child(text(TextRole::CardTitle, app.app_name))
        .child(text(TextRole::Body, app.app_description))
}

pub(crate) fn home_screen(captures_enabled: bool, cx: &App) -> Div {
    let status = if !crate::captures::AVAILABLE {
        "Disponível no macOS"
    } else if captures_enabled {
        "Ativo na barra de menus"
    } else {
        "Desativado em Configurações"
    };
    column()
        .px(spacing::S10)
        .pt(spacing::S9)
        .flex_1()
        .gap_y(spacing::S8)
        .child(
            column()
                .gap_y(spacing::S2_5)
                .child(text(TextRole::PageTitle, "Início"))
                .child(text(
                    TextRole::PageSubtitle,
                    "Aplicativos integrados ao Órbita.",
                )),
        )
        .child(
            column()
                .gap_y(spacing::S4)
                .child(text(TextRole::SectionTitle, "Aplicações"))
                .child(
                    grid(3)
                        .gap(spacing::S4)
                        .child(application_card_component(ApplicationCardComponentProps {
                            icon_name: IconName::Screenshot,
                            app_name: "RSX",
                            app_description: "Capture e anote a tela, uma região ou uma janela.",
                        }).child(text(TextRole::Metadata, status).mt(spacing::S1)))
                        .child(button("open-clipx")
                            .ghost()
                            .accessibility_label("Abrir ClipX")
                            .disabled(!cfg!(target_os = "macos"))
                            .w_full()
                            .h(px(188.))
                            .p_0()
                            .border_0()
                            .on_click(|_, _, cx| {
                                #[cfg(target_os = "macos")]
                                crate::clipboard::open(cx);
                                #[cfg(not(target_os = "macos"))]
                                let _ = cx;
                            })
                            .child(application_card_component(ApplicationCardComponentProps {
                                icon_name: IconName::Clipboard,
                                app_name: "ClipX",
                                app_description: "Reutilize textos, links e imagens copiadas.",
                            }).w_full()
                                .when(cfg!(target_os = "macos"), |card| card
                                    .hover(|style| style.border_color(use_theme().focus.rgb())))
                                .child(text(TextRole::Metadata, if cfg!(target_os = "macos") {
                                    format!("Abrir pesquisa · {}", cx.global::<crate::clipx_shortcuts::ClipXShortcuts>().label(crate::clipx_shortcuts::ShortcutAction::OpenSearch))
                                } else {
                                    "Disponível no macOS".to_owned()
                                }).mt(spacing::S1))))
                        .child(button("open-drix").ghost().w_full().h(px(188.)).p_0().border_0()
                            .accessibility_label("Abrir DriX")
                            .disabled(!crate::drives::enabled(cx))
                            .on_click(|_, _, cx| crate::drives::open(cx))
                            .child(application_card_component(ApplicationCardComponentProps {
                                icon_name: IconName::Cloud,
                                app_name: "DriX",
                                app_description: "Acesse seus arquivos na nuvem.",
                            }).w_full().child(text(TextRole::Metadata, if crate::drives::enabled(cx) { "Abrir explorador" } else { "Desativado em Apps" }).mt(spacing::S1)))) ,
                ),
        )
}
