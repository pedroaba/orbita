use std::cell::Cell;

use crate::theme::{DARK, LIGHT, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ThemeEnum {
    #[default]
    Light,
    Dark,
}

thread_local! {
    static CURRENT_THEME: Cell<ThemeEnum> =
        const { Cell::new(ThemeEnum::Light) };
}

pub(crate) struct ThemeState;

impl ThemeState {
    pub(crate) fn current() -> ThemeEnum {
        CURRENT_THEME.get()
    }

    pub(crate) fn set(theme: ThemeEnum) {
        CURRENT_THEME.set(theme);
    }

    pub(crate) fn toggle() {
        let theme = match Self::current() {
            ThemeEnum::Light => ThemeEnum::Dark,
            ThemeEnum::Dark => ThemeEnum::Light,
        };

        Self::set(theme);
    }
}

pub(crate) fn use_theme() -> Theme {
    match ThemeState::current() {
        ThemeEnum::Light => LIGHT,
        ThemeEnum::Dark => DARK,
    }
}
