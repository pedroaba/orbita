use global_hotkey::{
    GlobalHotKeyManager,
    hotkey::{Code, HotKey, Modifiers},
};
use gpui_kit::{App, Global};
use std::rc::Rc;

use super::{ClipboardHistory, window};

struct ClipboardHotkey {
    manager: Rc<GlobalHotKeyManager>,
    key: HotKey,
}

impl Global for ClipboardHotkey {}

impl Drop for ClipboardHotkey {
    fn drop(&mut self) {
        let _ = self.manager.unregister(self.key);
    }
}

pub(super) fn init(cx: &mut App) {
    let result = (|| {
        let manager = crate::hotkeys::manager()?;
        let key = HotKey::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyV);

        manager.register(key).map_err(|error| error.to_string())?;

        Ok::<_, String>(ClipboardHotkey { manager, key })
    })();

    match result {
        Ok(registration) => cx.set_global(registration),
        Err(error) => {
            crate::telemetry::error("clipboard.hotkey", "registration_failed");
            eprintln!("Atalho do ClipX indisponível: {error}");
            cx.global_mut::<ClipboardHistory>().shortcut_error =
                Some("O atalho ⌘⇧V está indisponível. Abra o ClipX pelo Início do Órbita.".into());
        }
    }
}

pub(crate) fn handle(id: u32, cx: &mut App) -> bool {
    if cx
        .try_global::<ClipboardHotkey>()
        .is_some_and(|hotkey| hotkey.key.id() == id)
    {
        window::toggle(cx);
        true
    } else {
        false
    }
}
