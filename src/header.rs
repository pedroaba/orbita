use gpui::{Div, Stateful, div, prelude::*};

use crate::{
    components::{IconName, icon},
    state::{RouteEnum, RouteState, ThemeEnum, ThemeState, use_theme},
    theme::{BAR_HEIGHT, CONTROL_RADIUS, RgbExt, control_tokens, spacing, toolbar_tokens},
};

fn toggle_theme_component() -> Stateful<Div> {
    let theme = use_theme();

    let theme_icon_name = match ThemeState::current() {
        ThemeEnum::Dark => IconName::Moon,
        ThemeEnum::Light => IconName::Sun,
    };
    let theme_icon = icon(theme_icon_name).text_color(theme.foreground.rgb());

    div()
        .id("toggle-theme")
        .size(control_tokens::BUTTON_XS)
        .flex()
        .items_center()
        .justify_center()
        .rounded(CONTROL_RADIUS)
        .hover(|style| style.bg(theme.hover.rgb()))
        .on_click(|_event, window, _cx| {
            ThemeState::toggle();
            window.refresh();
        })
        .child(theme_icon)
}

fn route_label_component() -> Div {
    let theme = use_theme();

    let route_text = match RouteState::current() {
        RouteEnum::Home => "Início",
        RouteEnum::Settings => "Configurações",
    };

    let route_icon = match RouteState::current() {
        RouteEnum::Home => icon(IconName::Home),
        RouteEnum::Settings => icon(IconName::Settings),
    };

    div()
        .flex()
        .items_center()
        .gap_1()
        .child(route_icon.text_color(theme.foreground.rgb()))
        .child(route_text)
}

pub fn header_component() -> Div {
    let theme = use_theme();

    div()
        .h(BAR_HEIGHT)
        .flex_none()
        .flex()
        .items_center()
        .px(toolbar_tokens::PADDING_LEFT)
        .border_b_1()
        .border_color(theme.border.rgb())
        .child(route_label_component())
        .child(div().flex_1())
        .child(toggle_theme_component())
}
