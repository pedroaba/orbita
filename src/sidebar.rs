use std::rc::Rc;

use gpui_kit::{App, Window, div, img, prelude::*, px};

use crate::{
    assets::sidebar_logo,
    components::{IconName, TextRole, column, divider, nav_item, row, text},
    state::{RouteEnum, use_theme},
    theme::{BAR_HEIGHT, BODY_SIZE, RgbExt, SIDEBAR_WIDTH, spacing},
};

pub fn sidebar_component(
    current_route: RouteEnum,
    scale_factor: f32,
    on_navigate: impl Fn(&RouteEnum, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let on_navigate = Rc::new(on_navigate);
    let on_home = Rc::clone(&on_navigate);
    let on_apps = Rc::clone(&on_navigate);
    let theme = use_theme();

    let navigation = column()
        .pt(BAR_HEIGHT)
        .px(spacing::S3)
        .gap(spacing::S1_5)
        .child(
            row()
                .items_center()
                .gap_2()
                .px(spacing::S2)
                .pb(spacing::S2)
                .child(img(sidebar_logo(scale_factor)).size(px(26.0)))
                .child(text(TextRole::Label, "Órbita")),
        )
        .child(nav_item(
            "Início",
            IconName::Home,
            RouteEnum::Home,
            current_route == RouteEnum::Home,
            move |_, window, cx| on_home(&RouteEnum::Home, window, cx),
        ))
        .child(nav_item(
            "Apps",
            IconName::Apps,
            RouteEnum::Apps,
            current_route == RouteEnum::Apps,
            move |_, window, cx| on_apps(&RouteEnum::Apps, window, cx),
        ))
        .child(nav_item(
            "Configurações",
            IconName::Settings,
            RouteEnum::Settings,
            current_route == RouteEnum::Settings,
            move |_, window, cx| on_navigate(&RouteEnum::Settings, window, cx),
        ));

    let footer = div()
        .pt(spacing::S2)
        .px(spacing::S3)
        .border_color(theme.border.rgb())
        .child(
            row()
                .justify_between()
                .child(text(TextRole::SmallLabel, "Versão"))
                .child(text(TextRole::Monospace, env!("CARGO_PKG_VERSION"))),
        )
        .child(text(TextRole::Metadata, "Licença MIT").mt(spacing::S1));

    column()
        .w(SIDEBAR_WIDTH)
        .flex_none()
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
