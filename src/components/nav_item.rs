use gpui::{IntoElement, div, prelude::*};

use crate::{
    components::{IconName, icon},
    state::use_theme,
    theme::{CONTROL_RADIUS, RgbExt, control_tokens, spacing, typography_tokens},
};

pub(crate) fn nav_item(label: &'static str, icon_path: IconName, active: bool) -> impl IntoElement {
    let theme = use_theme();

    let color = if active {
        theme.foreground
    } else {
        theme.muted_foreground
    };

    let icon = icon(icon_path).text_color(color.rgb());

    div()
        .relative()
        .h(control_tokens::BUTTON_DEFAULT)
        .flex()
        .items_center()
        .gap(spacing::S2)
        .px(spacing::S2)
        .rounded(CONTROL_RADIUS)
        .text_color(color.rgb())
        .when(active, |item| {
            let active_label = div()
                .absolute()
                .left_0()
                .top(spacing::S2)
                .bottom(spacing::S2)
                .w(spacing::S0_5)
                .rounded(spacing::S0_5)
                .bg(theme.accent.rgb());

            item.bg(theme.hover.rgb())
                .font_weight(typography_tokens::SEMIBOLD)
                .child(active_label)
        })
        .child(icon)
        .child(label)
}
