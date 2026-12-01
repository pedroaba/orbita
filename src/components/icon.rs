use gpui::{Svg, prelude::*, svg};

use crate::theme::icon_tokens;

#[derive(Debug, Copy, Clone)]
pub(crate) enum IconName {
    Home,
    Settings,
    Sun,
    Moon,
    Screenshot,
    Clipboard,
    Cloud,
    Sync,
    Info,
}

impl IconName {
    pub(crate) fn path(&self) -> &'static str {
        match self {
            Self::Home => "home.svg",
            Self::Settings => "settings.svg",
            Self::Moon => "weather_moon.svg",
            Self::Sun => "weather_sunny.svg",
            Self::Screenshot => "screenshot.svg",
            Self::Clipboard => "clipboard.svg",
            Self::Cloud => "cloud.svg",
            Self::Sync => "arrow_sync.svg",
            Self::Info => "info.svg",
        }
    }
}

pub(crate) fn icon(icon_name: IconName) -> Svg {
    svg()
        .path(icon_name.path())
        .size(icon_tokens::SIZE)
        .flex_none()
}
