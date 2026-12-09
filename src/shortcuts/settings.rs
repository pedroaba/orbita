//! Shared capture shortcut editing for the settings page.
use super::{Shortcuts, canonical, configure, macos};
use gpui_kit::{App, Keystroke};

pub(crate) fn open_settings(cx: &mut App) -> gpui_kit::Result<()> {
    crate::open_spix_settings(cx);
    Ok(())
}

pub(crate) fn labels(cx: &App) -> [String; 2] {
    cx.global::<Shortcuts>()
        .configured
        .map(|pair| pair.map(|key| symbols(&canonical(key))))
        .unwrap_or_else(|| ["Não definido".into(), "Não definido".into()])
}

pub(crate) fn pending_label(value: &str) -> String {
    symbols(value)
}

pub(crate) fn error(cx: &App) -> Option<String> {
    cx.global::<Shortcuts>().error.clone()
}

pub(crate) fn record(
    index: usize,
    key: &Keystroke,
    pending: &mut [Option<String>; 2],
    cx: &mut App,
) -> Result<(), String> {
    let hotkey = macos::current_hotkey()
        .unwrap_or_else(|| key_string(key).and_then(|value| macos::parse(&value)))?;
    if macos::system_conflict(hotkey)? {
        return Err("Combinação ativa no macOS. Escolha outra ou abra Ajustes de Teclado.".into());
    }
    if cx
        .global::<crate::clipx_shortcuts::ClipXShortcuts>()
        .get(crate::clipx_shortcuts::ShortcutAction::OpenSearch)
        .and_then(|key| key.hotkey().ok())
        == Some(hotkey)
    {
        return Err("Essa combinação já está associada ao ClipX.".into());
    }
    let configured = cx.global::<Shortcuts>().configured;
    let mut draft = pending.clone();
    draft[index] = Some(canonical(hotkey));
    let values = if let Some(pair) = configured {
        let mut values = pair.map(canonical);
        values[index] = canonical(hotkey);
        values
    } else if let [Some(screen), Some(region)] = &draft {
        [screen.clone(), region.clone()]
    } else {
        *pending = draft;
        return Ok(());
    };
    super::set_recording(false, cx);
    let result = configure(Some(values.each_ref().map(String::as_str)), cx);
    if result.is_err() {
        super::set_recording(true, cx);
    } else {
        *pending = [None, None];
    }
    result
}

fn key_string(key: &Keystroke) -> Result<String, String> {
    if key.key.len() != 1
        || !key.key.as_bytes()[0].is_ascii_alphanumeric()
        || key.modifiers.function
    {
        return Err("Use uma letra ou número com os modificadores indicados.".into());
    }
    let mods = key.modifiers;
    let mut parts: Vec<_> = [
        (mods.platform, "Command"),
        (mods.control, "Control"),
        (mods.alt, "Option"),
        (mods.shift, "Shift"),
    ]
    .into_iter()
    .filter_map(|(active, name)| active.then_some(name))
    .collect();
    parts.push(&key.key);
    Ok(parts.join("+"))
}

fn symbols(value: &str) -> String {
    value
        .replace("Command", "⌘")
        .replace("Control", "⌃")
        .replace("Option", "⌥")
        .replace("Shift", "⇧")
        .replace('+', " ")
}
