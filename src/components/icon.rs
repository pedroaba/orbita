use gpui::{Svg, prelude::*, svg};

use crate::theme::icon_tokens;

#[derive(Debug, Copy, Clone)]
pub(crate) enum IconName {
    Home,
    Settings,
}

impl IconName {
    pub(crate) fn path(&self) -> &'static str {
        match self {
            Self::Home => "home.svg",
            Self::Settings => "settings.svg",
        }
    }
}

pub(crate) fn icon(icon_name: IconName) -> Svg {
    svg()
        .path(icon_name.path())
        .size(icon_tokens::SIZE)
        .flex_none()
}
