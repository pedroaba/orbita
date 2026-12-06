use gpui_kit::{Div, ElementId, SharedString, component::button::Button, prelude::*};

use super::{row, small_button};
use crate::{
    state::use_theme,
    theme::{CONTROL_RADIUS, RgbExt, spacing},
};

pub(crate) fn toolbar_group() -> Div {
    let theme = use_theme();
    row()
        .items_center()
        .p(spacing::S0_5)
        .rounded(CONTROL_RADIUS)
        .border_1()
        .border_color(theme.border.rgb())
        .bg(theme.card.rgb())
}

pub(crate) fn toolbar_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    small_button(id).label(label).rounded(CONTROL_RADIUS)
}
