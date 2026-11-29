use crate::state::use_theme;

use crate::theme::RgbExt;
use gpui::{Div, div, prelude::*, px};

pub(crate) fn divider() -> Div {
    let theme = use_theme();

    div().h(px(1.0)).bg(theme.border.rgb())
}
