use gpui_kit::{component::Icon, prelude::*};

use crate::theme::icon_tokens;

#[derive(Debug, Copy, Clone)]
pub(crate) enum IconName {
    Home,
    Apps,
    Settings,
    Sun,
    Moon,
    Desktop,
    Screenshot,
    Clipboard,
    Cloud,
    Search,
    Code,
    Document,
    Pin,
}

impl IconName {
    pub(crate) fn path(&self) -> &'static str {
        match self {
            Self::Home => "home.svg",
            Self::Apps => "apps.svg",
            Self::Settings => "settings.svg",
            Self::Moon => "weather_moon.svg",
            Self::Sun => "weather_sunny.svg",
            Self::Desktop => "desktop.svg",
            Self::Screenshot => "screenshot.svg",
            Self::Clipboard => "clipboard.svg",
            Self::Cloud => "cloud.svg",
            Self::Search => "search.svg",
            Self::Code => "code.svg",
            Self::Document => "document.svg",
            Self::Pin => "pin.svg",
        }
    }
}

pub(crate) fn icon(icon_name: IconName) -> Icon {
    Icon::default()
        .path(icon_name.path())
        .size(icon_tokens::SIZE)
        .flex_none()
}
