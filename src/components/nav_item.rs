use gpui::{App, ClickEvent, IntoElement, Window, div, prelude::*, transparent_black};

use crate::{
    components::{IconName, TextRole, icon, row, text},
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

    row()
        .id(id)
        .tab_index(0)
        .relative()
        .h(control_tokens::BUTTON_DEFAULT)
        .items_center()
        .gap(spacing::S2)
        .px(spacing::S1_5)
        .rounded(CONTROL_RADIUS)
        .border_2()
        .border_color(transparent_black())
        .hover(|style| style.bg(theme.hover.rgb()))
        .focus(|style| style.border_color(theme.focus.rgb()))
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
