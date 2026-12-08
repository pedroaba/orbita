//! ClipX shortcut definitions shared by the editor, key dispatch and global registration.
use gpui_kit::{App, Global, Keystroke};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ShortcutAction {
    OpenSearch,
    CopyPaste,
    Copy,
    Pin,
    Delete,
    NextFilter,
    Close,
    Previous,
    Next,
    FocusSearch,
}
impl ShortcutAction {
    pub const ALL: [Self; 10] = [
        Self::OpenSearch,
        Self::CopyPaste,
        Self::Copy,
        Self::Pin,
        Self::Delete,
        Self::NextFilter,
        Self::Close,
        Self::Previous,
        Self::Next,
        Self::FocusSearch,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::OpenSearch => "Abrir pesquisa",
            Self::CopyPaste => "Copiar e colar",
            Self::Copy => "Copiar sem colar",
            Self::Pin => "Fixar / desafixar",
            Self::Delete => "Excluir item",
            Self::NextFilter => "Próximo filtro",
            Self::Close => "Fechar pesquisa",
            Self::Previous => "Item anterior",
            Self::Next => "Próximo item",
            Self::FocusSearch => "Focar pesquisa",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Shortcut {
    key: String,
    #[serde(default)]
    command: bool,
    #[serde(default)]
    control: bool,
    #[serde(default)]
    alt: bool,
    #[serde(default)]
    shift: bool,
}
impl Shortcut {
    pub fn from_keystroke(key: &Keystroke) -> Result<Self, String> {
        if key.is_modifier_key() || key.key.is_empty() {
            return Err("Pressione uma tecla junto com os modificadores.".into());
        }
        Ok(Self {
            key: key.key.to_ascii_lowercase(),
            command: key.modifiers.platform,
            control: key.modifiers.control,
            alt: key.modifiers.alt,
            shift: key.modifiers.shift,
        })
    }
    pub fn matches(&self, event: &Keystroke) -> bool {
        Self::from_keystroke(event).is_ok_and(|key| key == *self)
    }
    fn modified(&self) -> bool {
        self.command || self.control || self.alt || self.shift
    }
    pub fn display(&self) -> String {
        let mut parts = Vec::new();
        for (active, label) in [
            (self.command, "⌘"),
            (self.control, "⌃"),
            (self.alt, "⌥"),
            (self.shift, "⇧"),
        ] {
            if active {
                parts.push(label.to_owned());
            }
        }
        parts.push(match self.key.as_str() {
            "enter" => "↵".into(),
            "escape" => "Esc".into(),
            "up" => "↑".into(),
            "down" => "↓".into(),
            "left" => "←".into(),
            "right" => "→".into(),
            "tab" => "Tab".into(),
            "space" => "Espaço".into(),
            "backspace" => "⌫".into(),
            "delete" => "⌦".into(),
            _ => self.key.to_uppercase(),
        });
        parts.join(" ")
    }
    #[cfg(target_os = "macos")]
    pub fn hotkey(&self) -> Result<global_hotkey::hotkey::HotKey, String> {
        let mut parts = Vec::new();
        for (active, label) in [
            (self.command, "Command"),
            (self.control, "Control"),
            (self.alt, "Option"),
            (self.shift, "Shift"),
        ] {
            if active {
                parts.push(label.to_owned());
            }
        }
        parts.push(self.key.to_uppercase());
        parts
            .join("+")
            .parse()
            .map_err(|error| format!("Atalho global inválido: {error}"))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ClipXShortcuts {
    bindings: BTreeMap<ShortcutAction, Option<Shortcut>>,
}
impl Global for ClipXShortcuts {}
impl Default for ClipXShortcuts {
    fn default() -> Self {
        let bindings = ShortcutAction::ALL
            .into_iter()
            .map(|action| {
                let (key, command, control, shift) = match action {
                    ShortcutAction::OpenSearch => ("v", true, false, true),
                    ShortcutAction::CopyPaste => ("enter", false, false, false),
                    ShortcutAction::Copy => ("enter", true, false, false),
                    ShortcutAction::Pin => ("p", true, false, false),
                    ShortcutAction::Delete => ("d", true, false, false),
                    ShortcutAction::NextFilter => ("tab", false, true, false),
                    ShortcutAction::Close => ("escape", false, false, false),
                    ShortcutAction::Previous => ("up", false, false, false),
                    ShortcutAction::Next => ("down", false, false, false),
                    ShortcutAction::FocusSearch => ("f", true, false, false),
                };
                (
                    action,
                    Some(Shortcut {
                        key: key.into(),
                        command,
                        control,
                        shift,
                        alt: false,
                    }),
                )
            })
            .collect();
        Self { bindings }
    }
}
impl ClipXShortcuts {
    pub fn init(cx: &mut App) {
        let value = crate::captures::preferences::read("clipx-shortcuts.json")
            .ok()
            .and_then(|text| {
                Self::decode(&text)
                    .map_err(|error| eprintln!("ClipX: {error}"))
                    .ok()
            })
            .unwrap_or_default();
        cx.set_global(value);
    }
    fn decode(text: &str) -> Result<Self, String> {
        let loaded: Self = serde_json::from_str(text).map_err(|error| error.to_string())?;
        let mut config = Self::default();
        config.bindings.extend(loaded.bindings);
        config.validate()?;
        Ok(config)
    }
    pub fn get(&self, action: ShortcutAction) -> Option<&Shortcut> {
        self.bindings.get(&action).and_then(Option::as_ref)
    }
    pub fn label(&self, action: ShortcutAction) -> String {
        self.get(action)
            .map(Shortcut::display)
            .unwrap_or_else(|| "Sem atalho".into())
    }
    pub fn action_for(&self, key: &Keystroke) -> Option<ShortcutAction> {
        ShortcutAction::ALL
            .into_iter()
            .filter(|action| *action != ShortcutAction::OpenSearch)
            .find(|action| {
                self.get(*action)
                    .is_some_and(|binding| binding.matches(key))
            })
    }
    pub fn with(&self, action: ShortcutAction, shortcut: Option<Shortcut>) -> Result<Self, String> {
        let mut next = self.clone();
        next.bindings.insert(action, shortcut);
        next.validate()?;
        Ok(next)
    }
    pub fn restore(&self, action: ShortcutAction) -> Result<Self, String> {
        self.with(action, Self::default().get(action).cloned())
    }
    fn validate(&self) -> Result<(), String> {
        for (index, action) in ShortcutAction::ALL.into_iter().enumerate() {
            let Some(key) = self.get(action) else {
                continue;
            };
            if !(key.key.len() == 1
                && key.key.is_ascii()
                && key.key.chars().all(|c| c.is_ascii_alphanumeric()))
                && ![
                    "enter",
                    "escape",
                    "up",
                    "down",
                    "left",
                    "right",
                    "tab",
                    "space",
                    "backspace",
                    "delete",
                    "home",
                    "end",
                    "pageup",
                    "pagedown",
                ]
                .contains(&key.key.as_str())
            {
                return Err("Use uma letra, número ou tecla de navegação.".into());
            }
            if action == ShortcutAction::OpenSearch
                && (!(key.command || key.control || key.alt)
                    || key.key.len() != 1
                    || !key.key.chars().all(|key| key.is_ascii_alphanumeric()))
            {
                return Err("O atalho global precisa de ⌘, ⌃ ou ⌥ e uma letra ou número.".into());
            }
            if key.command
                && !key.control
                && !key.alt
                && (["q", "h", "w", "space"].contains(&key.key.as_str())
                    || (key.shift && key.key == "5"))
            {
                return Err("Essa combinação está reservada para o aplicativo ou o macOS.".into());
            }
            if !key.modified() && key.key.len() == 1 {
                return Err("Use um modificador para preservar a digitação na pesquisa.".into());
            }
            for other in ShortcutAction::ALL.into_iter().take(index) {
                if self.get(other) == Some(key) {
                    return Err(format!(
                        "{} já está associado a “{}”.",
                        key.display(),
                        other.label()
                    ));
                }
            }
        }
        Ok(())
    }
    pub fn persist(&self) -> Result<(), String> {
        self.validate()?;
        let text = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        crate::captures::preferences::write("clipx-shortcuts.json", &text)
            .map_err(|error| format!("Não foi possível salvar os atalhos do ClipX: {error}"))
    }
    pub fn save(self, cx: &mut App) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        {
            crate::clipboard::configure_shortcuts(self, cx)
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.persist()?;
            cx.set_global(self);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chord(value: &'static str) -> Shortcut {
        Shortcut::from_keystroke(&Keystroke::parse(value).unwrap()).unwrap()
    }
    #[test]
    fn edits_update_dispatch_and_survive_serialization() {
        let config = ClipXShortcuts::default()
            .with(ShortcutAction::Pin, Some(chord("cmd-shift-p")))
            .unwrap();
        assert_eq!(
            config.action_for(&Keystroke::parse("cmd-shift-p").unwrap()),
            Some(ShortcutAction::Pin)
        );
        assert_eq!(config.action_for(&Keystroke::parse("cmd-p").unwrap()), None);
        assert_eq!(
            ClipXShortcuts::decode(&serde_json::to_string(&config).unwrap()).unwrap(),
            config
        );
    }
    #[test]
    fn conflicts_and_typing_keys_are_rejected() {
        let config = ClipXShortcuts::default();
        assert!(
            config
                .with(ShortcutAction::Delete, Some(chord("cmd-p")))
                .unwrap_err()
                .contains("Fixar")
        );
        assert!(config.with(ShortcutAction::Pin, Some(chord("p"))).is_err());
        assert!(
            config
                .with(ShortcutAction::OpenSearch, Some(chord("enter")))
                .is_err()
        );
        assert!(
            config
                .with(ShortcutAction::Pin, Some(chord("cmd-q")))
                .is_err()
        );
        assert!(ClipXShortcuts::decode("invalid").is_err());
    }
    #[test]
    fn disabling_and_restoring_does_not_change_other_actions() {
        let config = ClipXShortcuts::default()
            .with(ShortcutAction::Close, None)
            .unwrap();
        assert_eq!(
            config.action_for(&Keystroke::parse("escape").unwrap()),
            None
        );
        assert_eq!(
            config.restore(ShortcutAction::Close).unwrap(),
            ClipXShortcuts::default()
        );
    }
    #[test]
    fn metadata_does_not_affect_key_matching() {
        let config = ClipXShortcuts::default();
        let mut key = Keystroke::parse("cmd-p").unwrap();
        key.key_char = Some("p".into());
        assert_eq!(config.action_for(&key), Some(ShortcutAction::Pin));
        key.modifiers.shift = true;
        assert_eq!(config.action_for(&key), None);
    }
}
