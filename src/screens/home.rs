use gpui::{Div, ParentElement, Styled, div, px};

use crate::{
    components::IconName,
    state::use_theme,
    theme::{RgbExt, spacing, typography_tokens},
};

struct ApplicationCardComponentProps {
    icon_name: IconName,
    app_name: &'static str,
    app_description: &'static str,
}

fn application_card_component(app: ApplicationCardComponentProps) -> Div {
    let theme = use_theme();

    div()
        .w(px(254.0))
        .h(px(188.0))
        .border_1()
        .border_color(theme.border.rgb())
}

pub(crate) fn home_screen() -> Div {
    let theme = use_theme();

    let home_title = div()
        .font_weight(typography_tokens::SEMIBOLD)
        .text_size(px(32.0))
        .line_height(px(40.0))
        .text_color(theme.foreground.rgb())
        .child("Início");

    let home_subtitle = div()
        .font_weight(typography_tokens::NORMAL)
        .text_size(typography_tokens::BASE_SIZE)
        .line_height(px(22.0))
        .text_color(theme.muted_foreground.rgb())
        .child("Abra seus aplicativos em janelas independentes.");

    let application_title_label = div()
        .font_weight(typography_tokens::SEMIBOLD)
        .text_size(px(20.0))
        .line_height(px(26.0))
        .text_color(theme.foreground.rgb())
        .child("Aplicações");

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
                .child(home_title)
                .child(home_subtitle),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_y(spacing::S4)
                .child(application_title_label)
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
