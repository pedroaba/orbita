use gpui_kit::{component::separator::Separator, prelude::*, px};

use crate::{state::use_theme, theme::RgbExt};

pub(crate) fn divider() -> Separator {
    Separator::horizontal()
        .h(px(1.))
        .color(use_theme().border.rgb())
}
