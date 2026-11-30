use gpui::{Div, ParentElement, Styled, div, px};

use crate::{
    components::{IconName, TextRole, icon, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};

struct ApplicationCardComponentProps {
    icon_name: IconName,
    app_name: &'static str,
    app_description: &'static str,
}

fn application_card_component(app: ApplicationCardComponentProps) -> Div {
    let theme = use_theme();

    let icon_box = div()
        .flex()
        .flex_col()
        .w(px(38.0))
        .h(px(38.0))
        .justify_center()
        .items_center()
        .bg(theme.icon_box.rgb())
        .rounded(spacing::S2)
        .child(icon(app.icon_name).text_color(theme.accent.rgb()));

    div()
        .flex_1()
        .min_w_0()
        .h(px(188.0))
        .border_1()
        .border_color(theme.border.rgb())
        .flex()
        .bg(theme.card.rgb())
        .flex_col()
        .px(spacing::S5)
        .pt(spacing::S5)
        .gap_y(px(7.0))
        .rounded(spacing::S2)
        .child(icon_box)
        .child(text(TextRole::CardTitle, app.app_name))
        .child(text(TextRole::Body, app.app_description))
}

pub(crate) fn home_screen() -> Div {
    div()
        .flex()
        .flex_col()
        .px(spacing::S10)
        .pt(spacing::S9)
        .flex_1()
        .gap_y(spacing::S8)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_y(spacing::S2_5)
                .child(text(TextRole::PageTitle, "Início"))
                .child(text(
                    TextRole::PageSubtitle,
                    "Abra seus aplicativos em janelas independentes.",
                )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_y(spacing::S4)
                .child(text(TextRole::SectionTitle, "Aplicações"))
                .child(
                    div()
                        .flex()
                        .gap_x(spacing::S4)
                        .child(application_card_component(ApplicationCardComponentProps {
                            icon_name: IconName::Screenshot,
                            app_name: "RSX",
                            app_description: "Capture a tela, uma região ou uma janela.",
                        }))
                        .child(application_card_component(ApplicationCardComponentProps {
                            icon_name: IconName::Clipboard,
                            app_name: "ClipX",
                            app_description: "Reutilize textos, links e imagens copiadas.",
                        }))
                        .child(application_card_component(ApplicationCardComponentProps {
                            icon_name: IconName::Cloud,
                            app_name: "DriX",
                            app_description: "Acesse seus arquivos na nuvem.",
                        })),
                ),
        )
}
