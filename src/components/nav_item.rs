use gpui_kit::{
    App, ClickEvent, IntoElement, Window,
    component::{Selectable, button::ButtonVariants},
    div,
    prelude::*,
};

use crate::{
    components::{IconName, TextRole, button, icon, row, text},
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
        RouteEnum::Apps => "nav-apps",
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
        .relative()
        .child(
            button(id)
                .ghost()
                .accessibility_label(label)
                .selected(active)
                .w_full()
                .h(control_tokens::BUTTON_DEFAULT)
                .py_0()
                .px(spacing::S1_5)
                .rounded(CONTROL_RADIUS)
                .border_2()
                .border_color(gpui_kit::transparent_black())
                .on_click(on_click)
                .when(active, |item| item.bg(theme.hover.rgb()))
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .gap(spacing::S2)
                        .child(icon)
                        .child(text(label_role, label)),
                ),
        )
        .when(active, |item| {
            item.child(
                div()
                    .absolute()
                    .left_0()
                    .top(spacing::S2)
                    .bottom(spacing::S2)
                    .w(spacing::S0_5)
                    .rounded(spacing::S0_5)
                    .bg(theme.accent.rgb()),
            )
        })
}
