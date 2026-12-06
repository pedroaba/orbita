use gpui::{Div, Stateful, div, prelude::*, transparent_black};

use crate::{
    components::{IconName, TextRole, icon, row, text},
    state::{RouteEnum, ThemeEnum, ThemeState, use_theme},
    theme::{BAR_HEIGHT, CONTROL_RADIUS, RgbExt, control_tokens, toolbar_tokens},
};

fn toggle_theme_component() -> Stateful<Div> {
    let theme = use_theme();

    let theme_icon_name = match ThemeState::current() {
        ThemeEnum::Dark => IconName::Moon,
        ThemeEnum::Light => IconName::Sun,
    };
    let theme_icon = icon(theme_icon_name).text_color(theme.foreground.rgb());

    row()
        .id("toggle-theme")
        .tab_index(0)
        .size(control_tokens::BUTTON_XS)
        .items_center()
        .justify_center()
        .rounded(CONTROL_RADIUS)
        .border_2()
        .border_color(transparent_black())
        .hover(|style| style.bg(theme.hover.rgb()))
        .focus(|style| style.border_color(theme.focus.rgb()))
        .on_click(|_event, _window, cx| {
            ThemeState::toggle(cx);
        })
        .child(theme_icon)
}

fn route_label_component(route: RouteEnum) -> Div {
    let theme = use_theme();

    let route_text = match route {
        RouteEnum::Home => "Início",
        RouteEnum::Apps => "Apps",
        RouteEnum::Settings => "Configurações",
    };

    let route_icon = match route {
        RouteEnum::Home => icon(IconName::Home),
        RouteEnum::Apps => icon(IconName::Apps),
        RouteEnum::Settings => icon(IconName::Settings),
    };

    row()
        .items_center()
        .gap_1()
        .child(route_icon.text_color(theme.foreground.rgb()))
        .child(text(TextRole::Label, route_text))
}

pub fn header_component(route: RouteEnum) -> Div {
    let theme = use_theme();

    row()
        .h(BAR_HEIGHT)
        .flex_none()
        .items_center()
        .px(toolbar_tokens::PADDING_LEFT)
        .border_b_1()
        .border_color(theme.border.rgb())
        .child(route_label_component(route))
        .child(div().flex_1())
        .child(toggle_theme_component())
}
