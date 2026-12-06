use std::{
    cell::Cell,
    fs,
    io::{self, Write},
    path::PathBuf,
};

use gpui_kit::{App, Window, WindowAppearance};

use crate::theme::{DARK, LIGHT, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ThemeEnum {
    #[default]
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ThemePreference {
    #[default]
    Light,
    Dark,
    System,
}

impl ThemePreference {
    fn resolve(self, appearance: WindowAppearance) -> ThemeEnum {
        match self {
            Self::Light => ThemeEnum::Light,
            Self::Dark => ThemeEnum::Dark,
            Self::System => match appearance {
                WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeEnum::Dark,
                _ => ThemeEnum::Light,
            },
        }
    }
}

thread_local! {
    static CURRENT_THEME: Cell<ThemeEnum> = const { Cell::new(ThemeEnum::Light) };
    static PREFERENCE: Cell<ThemePreference> = const { Cell::new(ThemePreference::Light) };
    static PREVIEW: Cell<Option<ThemePreference>> = const { Cell::new(None) };
}

pub(crate) struct ThemeState;

impl ThemeState {
    pub(crate) fn init(cx: &App) {
        let saved = path().and_then(fs::read_to_string).unwrap_or_default();
        let preference = match saved.trim() {
            "dark" => ThemePreference::Dark,
            "system" => ThemePreference::System,
            _ => ThemePreference::Light,
        };
        PREFERENCE.set(preference);
        CURRENT_THEME.set(preference.resolve(cx.window_appearance()));
    }

    pub(crate) fn current() -> ThemeEnum {
        CURRENT_THEME.get()
    }

    pub(crate) fn preference() -> ThemePreference {
        PREFERENCE.get()
    }

    pub(crate) fn observe(window: &Window) {
        window
            .observe_window_appearance(|window, cx| {
                Self::sync(window.appearance(), cx);
            })
            .detach();
    }

    fn sync(appearance: WindowAppearance, cx: &mut App) {
        let theme = PREVIEW
            .get()
            .unwrap_or_else(Self::preference)
            .resolve(appearance);
        if CURRENT_THEME.replace(theme) != theme {
            crate::kit_theme::sync(cx);
        }
    }

    pub(crate) fn preview(preference: Option<ThemePreference>, cx: &mut App) {
        PREVIEW.set(preference);
        Self::sync(cx.window_appearance(), cx);
    }

    pub(crate) fn apply(preference: ThemePreference, cx: &mut App) -> io::Result<()> {
        let value = match preference {
            ThemePreference::Light => "light",
            ThemePreference::Dark => "dark",
            ThemePreference::System => "system",
        };
        let path = path()?;
        let directory = path.parent().ok_or(io::ErrorKind::NotFound)?;
        fs::create_dir_all(directory)?;
        let mut file = tempfile::NamedTempFile::new_in(directory)?;
        file.write_all(value.as_bytes())?;
        file.persist(path)?;
        PREFERENCE.set(preference);
        Self::preview(None, cx);
        Ok(())
    }

    pub(crate) fn toggle(cx: &mut App) {
        let preference = match Self::current() {
            ThemeEnum::Light => ThemePreference::Dark,
            ThemeEnum::Dark => ThemePreference::Light,
        };
        if let Err(error) = Self::apply(preference, cx) {
            eprintln!("Não foi possível guardar o tema do Órbita: {error}");
            PREFERENCE.set(preference);
            Self::preview(None, cx);
        }
    }
}

fn path() -> io::Result<PathBuf> {
    let data = dirs::data_dir().ok_or(io::ErrorKind::NotFound)?;
    Ok(data.join("Orbita").join("theme"))
}

pub(crate) fn use_theme() -> Theme {
    match ThemeState::current() {
        ThemeEnum::Light => LIGHT,
        ThemeEnum::Dark => DARK,
    }
}
