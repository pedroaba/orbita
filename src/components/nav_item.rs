use gpui::{App, ClickEvent, IntoElement, Window, div, prelude::*};

use crate::{
    components::{IconName, TextRole, icon, text},
    state::{RouteEnum, use_theme},
    theme::{CONTROL_RADIUS, RgbExt, control_tokens, spacing},
};

pub(crate) fn nav_item(
    label: &'static str,
    icon_path: IconName,
    route: RouteEnum,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let theme = use_theme();

    let id = match route {
        RouteEnum::Home => "nav-home",
        RouteEnum::Settings => "nav-settings",
    };

    let color = if active {
        theme.foreground
    } else {
        theme.muted_foreground
    };

    let icon = icon(icon_path).text_color(color.rgb());
    let label_role = if active {
        TextRole::Label
    } else {
        TextRole::MutedLabel
    };

    div()
        .id(id)
        .relative()
        .h(control_tokens::BUTTON_DEFAULT)
        .flex()
        .items_center()
        .gap(spacing::S2)
        .px(spacing::S2)
        .rounded(CONTROL_RADIUS)
        .on_click(on_click)
        .when(active, |item| {
            let active_label = div()
                .absolute()
                .left_0()
                .top(spacing::S2)
                .bottom(spacing::S2)
                .w(spacing::S0_5)
                .rounded(spacing::S0_5)
                .bg(theme.accent.rgb());

            item.bg(theme.hover.rgb()).child(active_label)
        })
        .child(icon)
        .child(text(label_role, label))
}
