use gpui_kit::{
    App,
    component::{Theme, ThemeMode},
};

use crate::{
    state::{ThemeEnum, ThemeState, use_theme},
    theme::{CARD_RADIUS, CONTROL_RADIUS, RgbExt},
};

pub(crate) fn init(cx: &mut App) {
    gpui_kit::component::set_locale("pt-BR");
    gpui_kit::component::set_icon_resolver(cx, |path, _| {
        let name = match path {
            "icons/check.svg" => "checkmark.svg",
            "icons/x.svg" => "dismiss.svg",
            "icons/chevrons-up-down.svg" => "chevron_up_down.svg",
            "icons/chevron-down.svg" => "chevron_down.svg",
            "icons/chevron-up.svg" => "chevron_up.svg",
            _ => return None,
        };
        Some(name.into())
    });
    sync(cx);
}

pub(crate) fn sync(cx: &mut App) {
    Theme::change(
        match ThemeState::current() {
            ThemeEnum::Light => ThemeMode::Light,
            ThemeEnum::Dark => ThemeMode::Dark,
        },
        None,
        cx,
    );

    let orbita = use_theme();
    let color = |value: u32| value.rgb().into();
    Theme::update(cx, |theme| {
        theme.radius = CONTROL_RADIUS;
        theme.radius_lg = CARD_RADIUS;
        theme.shadow = false;
        theme.background = color(orbita.background);
        theme.foreground = color(orbita.foreground);
        theme.muted = color(orbita.sidebar);
        theme.muted_foreground = color(orbita.muted_foreground);
        theme.popover = color(orbita.background);
        theme.popover_foreground = color(orbita.foreground);
        theme.border = color(orbita.border);
        theme.input = color(orbita.input_border);
        theme.ring = color(orbita.focus);
        theme.accent = color(orbita.hover);
        theme.accent_foreground = color(orbita.foreground);
        theme.selection = color(orbita.selection);
        theme.primary = color(orbita.primary);
        theme.primary_foreground = color(orbita.primary_foreground);
        theme.primary_hover = color(orbita.primary_hover);
        theme.primary_active = color(orbita.primary_pressed);
        theme.button_primary = theme.primary;
        theme.button_primary_foreground = theme.primary_foreground;
        theme.button_primary_hover = theme.primary_hover;
        theme.button_primary_active = theme.primary_active;
        theme.secondary = color(orbita.card);
        theme.secondary_foreground = color(orbita.foreground);
        theme.secondary_hover = color(orbita.hover);
        theme.secondary_active = color(orbita.selection);
        theme.button_secondary = theme.secondary;
        theme.button_secondary_foreground = theme.secondary_foreground;
        theme.button_secondary_hover = theme.secondary_hover;
        theme.button_secondary_active = theme.secondary_active;
        theme.list_hover = color(orbita.hover);
        theme.switch = gpui_kit::Hsla::from(orbita.background.rgb())
            .blend(gpui_kit::Hsla::from(orbita.muted_foreground.rgb()).opacity(0.62));
        theme.switch_thumb = color(orbita.background);
        theme.list_active = color(orbita.selection);
        theme.list_active_border = color(orbita.focus);
        theme.danger = color(orbita.error);
    });
}
