use crate::theme::Theme;

use crate::theme::RgbExt;
use gpui::{Div, div, prelude::*, px};

pub(crate) fn divider(theme: &Theme) -> Div {
    div().h(px(1.0)).bg(theme.border.rgb())
}
