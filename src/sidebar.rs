use gpui::{div, prelude::*};

use crate::{
    components::{IconName, divider, nav_item},
    state::{RouteEnum, use_theme},
    theme::{BAR_HEIGHT, BODY_SIZE, RgbExt, SIDEBAR_WIDTH, spacing, typography_tokens},
};

pub fn sidebar_component() -> impl IntoElement {
    let theme = use_theme();

    let navigation = div()
        .flex()
        .flex_col()
        .pt(BAR_HEIGHT)
        .px(spacing::S3)
        .gap(spacing::S1_5)
        .child(nav_item("Início", IconName::Home, RouteEnum::Home))
        .child(nav_item(
            "Configurações",
            IconName::Settings,
            RouteEnum::Settings,
        ));

    let footer = div()
        .pt(spacing::S2)
        .px(spacing::S3)
        .border_color(theme.border.rgb())
        .text_size(typography_tokens::METADATA_SIZE)
        .text_color(theme.muted_foreground.rgb())
        .child(
            div()
                .flex()
                .justify_between()
                .child("Versão")
                .child(env!("CARGO_PKG_VERSION")),
        )
        .child(div().mt(spacing::S1).child("Licença MIT"));

    div()
        .w(SIDEBAR_WIDTH)
        .flex_none()
        .flex()
        .flex_col()
        .bg(theme.sidebar.rgb())
        .border_r_1()
        .border_color(theme.border.rgb())
        .text_color(theme.foreground.rgb())
        .text_size(BODY_SIZE)
        .pb(spacing::S4)
        .child(navigation)
        .child(div().flex_1())
        .child(divider())
        .child(footer)
}
