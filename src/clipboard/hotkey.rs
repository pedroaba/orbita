use super::{ClipboardHistory, window};
use crate::clipx_shortcuts::{ClipXShortcuts, ShortcutAction};
use global_hotkey::{GlobalHotKeyManager, hotkey::HotKey};
use gpui_kit::{App, Global};
use std::rc::Rc;

struct Registration {
    manager: Rc<GlobalHotKeyManager>,
    key: HotKey,
}
impl Drop for Registration {
    fn drop(&mut self) {
        let _ = self.manager.unregister(self.key);
    }
}
#[derive(Default)]
struct ClipboardHotkey {
    registration: Option<Registration>,
    recording: bool,
}
impl Global for ClipboardHotkey {}

fn register(config: &ClipXShortcuts, cx: &App) -> Result<Option<Registration>, String> {
    let Some(shortcut) = config.get(ShortcutAction::OpenSearch) else {
        return Ok(None);
    };
    let key = shortcut.hotkey()?;
    crate::shortcuts::validate_external_hotkey(key, cx)?;
    let manager = crate::hotkeys::manager()?;
    manager
        .register(key)
        .map_err(|error| format!("Não foi possível registrar {}: {error}", shortcut.display()))?;
    Ok(Some(Registration { manager, key }))
}

// Keep the old registration alive until the replacement is registered and persisted.
fn commit_registration<R>(
    current: &mut Option<R>,
    register: impl FnOnce() -> Result<Option<R>, String>,
    persist: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let candidate = register()?;
    persist()?;
    *current = candidate;
    Ok(())
}

pub(super) fn init(cx: &mut App) {
    cx.set_global(ClipboardHotkey::default());
    resume(cx);
}
fn resume(cx: &mut App) {
    if cx.global::<ClipboardHotkey>().recording
        || cx.global::<ClipboardHotkey>().registration.is_some()
    {
        return;
    }
    let config = cx.global::<ClipXShortcuts>().clone();
    match register(&config, cx) {
        Ok(registration) => {
            cx.global_mut::<ClipboardHotkey>().registration = registration;
            cx.global_mut::<ClipboardHistory>().shortcut_error = None;
        }
        Err(error) => {
            crate::telemetry::error("clipboard.hotkey", "registration_failed");
            cx.global_mut::<ClipboardHistory>().shortcut_error = Some(error);
        }
    }
}
pub(crate) fn active(cx: &App) -> Option<HotKey> {
    cx.try_global::<ClipboardHotkey>().and_then(|state| {
        state
            .registration
            .as_ref()
            .map(|registration| registration.key)
    })
}

pub(crate) fn set_recording(recording: bool, cx: &mut App) {
    if !cx.has_global::<ClipboardHotkey>() {
        return;
    }
    let state = cx.global_mut::<ClipboardHotkey>();
    state.recording = recording;
    if recording {
        state.registration = None;
    } else {
        resume(cx);
    }
    crate::captures::tray::sync(cx);
}
pub(crate) fn configure(config: ClipXShortcuts, cx: &mut App) -> Result<(), String> {
    let desired = config
        .get(ShortcutAction::OpenSearch)
        .map(|shortcut| shortcut.hotkey())
        .transpose()?;
    let current = cx
        .global::<ClipboardHotkey>()
        .registration
        .as_ref()
        .map(|registration| registration.key);
    let previous = cx.global::<ClipXShortcuts>();
    let global_changed =
        previous.get(ShortcutAction::OpenSearch) != config.get(ShortcutAction::OpenSearch);
    if !global_changed || desired == current {
        config.persist()?;
    } else {
        let candidate = register(&config, cx)?;
        commit_registration(
            &mut cx.global_mut::<ClipboardHotkey>().registration,
            || Ok(candidate),
            || config.persist(),
        )?;
    }
    cx.set_global(config);
    if desired.is_none() || cx.global::<ClipboardHotkey>().registration.is_some() {
        cx.global_mut::<ClipboardHistory>().shortcut_error = None;
    }
    cx.refresh_windows();
    Ok(())
}
pub(crate) fn handle(id: u32, cx: &mut App) -> bool {
    if cx.try_global::<ClipboardHotkey>().is_some_and(|state| {
        !state.recording
            && state
                .registration
                .as_ref()
                .is_some_and(|registration| registration.key.id() == id)
    }) {
        window::toggle(cx);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_registration_or_persistence_keeps_the_old_binding() {
        let mut current = Some(1);
        assert!(
            commit_registration(
                &mut current,
                || Err("occupied".into()),
                || panic!("must not persist")
            )
            .is_err()
        );
        assert_eq!(current, Some(1));
        assert!(
            commit_registration(&mut current, || Ok(Some(2)), || Err("disk full".into())).is_err()
        );
        assert_eq!(current, Some(1));
        commit_registration(&mut current, || Ok(Some(2)), || Ok(())).unwrap();
        assert_eq!(current, Some(2));
    }
    #[test]
    fn disabling_is_persisted_before_releasing_the_old_binding() {
        let mut current = Some(1);
        assert!(
            commit_registration(&mut current, || Ok(None), || Err("disk full".into())).is_err()
        );
        assert_eq!(current, Some(1));
        commit_registration(&mut current, || Ok(None), || Ok(())).unwrap();
        assert_eq!(current, None);
    }
}
