//! Persisted presentation preferences shared by the settings and search windows.
use gpui_kit::{App, Global};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pub compact_list: bool,
    pub show_preview: bool,
    pub content_lines: u8,
    pub show_metadata: bool,
    pub preview_font_size: u8,
    pub syntax_highlighting: bool,
    pub hide_on_blur: bool,
    pub keep_search: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            compact_list: false,
            show_preview: true,
            content_lines: 2,
            show_metadata: true,
            preview_font_size: 12,
            syntax_highlighting: true,
            hide_on_blur: true,
            keep_search: true,
        }
    }
}
impl Global for Preferences {}

impl Preferences {
    fn decode(value: &str) -> Result<Self, serde_json::Error> {
        let mut preferences: Self = serde_json::from_str(value)?;
        preferences.content_lines = preferences.content_lines.clamp(1, 3);
        if ![12, 14, 16, 18].contains(&preferences.preview_font_size) {
            preferences.preview_font_size = 12;
        }
        Ok(preferences)
    }

    pub(crate) fn init(cx: &mut App) {
        let preferences = match crate::captures::preferences::read("preferences.json") {
            Ok(value) => Self::decode(&value).unwrap_or_else(|error| {
                eprintln!("Não foi possível ler as preferências do Órbita: {error}");
                Self::default()
            }),
            Err(_) => Self::default(),
        };
        cx.set_global(preferences);
    }

    pub(crate) fn save(&self) -> Result<(), String> {
        let value = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        crate::captures::preferences::write("preferences.json", &value)
            .map_err(|error| format!("Não foi possível salvar as preferências: {error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_or_partial_preferences_keep_new_defaults() {
        let value =
            Preferences::decode(r#"{"compact_list":true,"unknown_future_field":1}"#).unwrap();
        assert!(value.compact_list);
        assert!(value.show_preview);
        assert_eq!(value.content_lines, 2);
        assert_eq!(value.preview_font_size, 12);
    }
    #[test]
    fn preferences_roundtrip_and_reject_invalid_input() {
        let value = Preferences {
            show_metadata: false,
            content_lines: 3,
            ..Default::default()
        };
        assert_eq!(
            Preferences::decode(&serde_json::to_string(&value).unwrap()).unwrap(),
            value
        );
        let bounded =
            Preferences::decode(r#"{"content_lines":255,"preview_font_size":99}"#).unwrap();
        assert_eq!(bounded.content_lines, 3);
        assert_eq!(bounded.preview_font_size, 12);
        assert!(Preferences::decode("broken").is_err());
    }
}
