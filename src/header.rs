use gpui_kit::{Div, prelude::*};

use crate::{
    components::{IconName, TextRole, icon, row, text},
    state::{RouteEnum, use_theme},
    theme::{BAR_HEIGHT, RgbExt, toolbar_tokens},
};

fn route_label_component(route: RouteEnum, section: Option<&'static str>) -> Div {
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
        .when_some(section, |header, section| {
            header
                .child(text(TextRole::MutedLabel, "/"))
                .child(text(TextRole::Label, section))
        })
}

pub fn header_component(route: RouteEnum, section: Option<&'static str>) -> Div {
    let theme = use_theme();

    row()
        .h(BAR_HEIGHT)
        .flex_none()
        .items_center()
        .px(toolbar_tokens::PADDING_LEFT)
        .border_b_1()
        .border_color(theme.border.rgb())
        .child(route_label_component(route, section))
}
