//! Conversão de teclas e conflitos com atalhos do macOS adaptados do RSX. Consulte LICENSE-RSX.

use std::rc::Rc;

use global_hotkey::{
    GlobalHotKeyManager,
    hotkey::{Code, HotKey, Modifiers},
};
use objc2::{MainThreadMarker, msg_send, rc::Retained, runtime::AnyObject};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSEventType};
use objc2_foundation::{NSArray, NSDictionary, NSString};

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn CopySymbolicHotKeys(keys: *mut *mut NSArray<NSDictionary<NSString, AnyObject>>) -> i32;
}

const KEY_CODES: [(u16, Code); 36] = {
    use Code::*;
    [
        (0, KeyA),
        (1, KeyS),
        (2, KeyD),
        (3, KeyF),
        (4, KeyH),
        (5, KeyG),
        (6, KeyZ),
        (7, KeyX),
        (8, KeyC),
        (9, KeyV),
        (11, KeyB),
        (12, KeyQ),
        (13, KeyW),
        (14, KeyE),
        (15, KeyR),
        (16, KeyY),
        (17, KeyT),
        (18, Digit1),
        (19, Digit2),
        (20, Digit3),
        (21, Digit4),
        (22, Digit6),
        (23, Digit5),
        (25, Digit9),
        (26, Digit7),
        (28, Digit8),
        (29, Digit0),
        (31, KeyO),
        (32, KeyU),
        (34, KeyI),
        (35, KeyP),
        (37, KeyL),
        (38, KeyJ),
        (40, KeyK),
        (45, KeyN),
        (46, KeyM),
    ]
};
fn keycode(key: Code) -> Option<u32> {
    KEY_CODES
        .into_iter()
        .find_map(|(code, mapped)| (mapped == key).then_some(u32::from(code)))
}

pub(super) fn current_hotkey() -> Option<Result<HotKey, String>> {
    let event = NSApplication::sharedApplication(MainThreadMarker::new()?).currentEvent()?;
    if event.r#type() != NSEventType::KeyDown {
        return None;
    }
    Some(from_keycode(event.keyCode(), event.modifierFlags()))
}

fn from_keycode(code: u16, flags: NSEventModifierFlags) -> Result<HotKey, String> {
    let key = KEY_CODES
        .into_iter()
        .find_map(|(native, key)| (native == code).then_some(key))
        .ok_or("Use uma letra ou número com os modificadores indicados.")?;
    let mut modifiers = Modifiers::empty();
    for (native, flag) in [
        (NSEventModifierFlags::Command, Modifiers::SUPER),
        (NSEventModifierFlags::Control, Modifiers::CONTROL),
        (NSEventModifierFlags::Option, Modifiers::ALT),
        (NSEventModifierFlags::Shift, Modifiers::SHIFT),
    ] {
        if flags.contains(native) {
            modifiers.insert(flag);
        }
    }
    parse(&canonical(HotKey::new(Some(modifiers), key)))
}

pub fn canonical(key: HotKey) -> String {
    let mut parts = Vec::new();
    for (flag, text) in [
        (Modifiers::SUPER, "Command"),
        (Modifiers::CONTROL, "Control"),
        (Modifiers::ALT, "Option"),
        (Modifiers::SHIFT, "Shift"),
    ] {
        if key.mods.contains(flag) {
            parts.push(text.to_string());
        }
    }
    let key_name = key.key.to_string();
    parts.push(
        key_name
            .trim_start_matches("Key")
            .trim_start_matches("Digit")
            .to_string(),
    );
    parts.join("+")
}
pub fn validate_pair(screen: &str, region: &str) -> Result<[HotKey; 2], String> {
    let proposed = [parse(screen)?, parse(region)?];
    if proposed[0] == proposed[1] {
        return Err("Escolha atalhos diferentes para tela inteira e seleção.".into());
    }
    Ok(proposed)
}

pub fn parse(text: &str) -> Result<HotKey, String> {
    let hotkey: HotKey = text
        .parse()
        .map_err(|_| format!("Atalho inválido: {text}. Exemplo: Command+Shift+3."))?;
    if !hotkey.mods.contains(Modifiers::SUPER)
        || !hotkey
            .mods
            .intersects(Modifiers::SHIFT | Modifiers::ALT | Modifiers::CONTROL)
        || keycode(hotkey.key).is_none()
    {
        return Err("Use Command com Shift, Option ou Control, seguido de uma letra ou número. Exemplo: Command+Option+4.".into());
    }
    if hotkey == "Command+Shift+5".parse::<HotKey>().unwrap() {
        return Err("Command+Shift+5 fica reservado para a ferramenta de captura do macOS.".into());
    }
    Ok(hotkey)
}

pub(super) fn system_conflict(hotkey: HotKey) -> Result<bool, String> {
    let mut raw = std::ptr::null_mut();
    // Copy follows the CF create rule. NSArray is toll-free bridged to CFArray.
    if unsafe { CopySymbolicHotKeys(&mut raw) } != 0 {
        return Err("Não foi possível consultar os atalhos do macOS.".into());
    }
    let keys =
        unsafe { Retained::from_raw(raw) }.ok_or("O macOS não retornou a lista de atalhos.")?;
    let mut modifiers = 256_u32;
    if hotkey.mods.contains(Modifiers::SHIFT) {
        modifiers |= 512;
    }
    if hotkey.mods.contains(Modifiers::ALT) {
        modifiers |= 2048;
    }
    if hotkey.mods.contains(Modifiers::CONTROL) {
        modifiers |= 4096;
    }
    for entry in keys.iter() {
        let Some(enabled) = entry.objectForKey(&NSString::from_str("kHISymbolicHotKeyEnabled"))
        else {
            continue;
        };
        let Some(code) = entry.objectForKey(&NSString::from_str("kHISymbolicHotKeyCode")) else {
            continue;
        };
        let Some(mods) = entry.objectForKey(&NSString::from_str("kHISymbolicHotKeyModifiers"))
        else {
            continue;
        };
        let enabled: bool = unsafe { msg_send![&*enabled, boolValue] };
        let code: u32 = unsafe { msg_send![&*code, unsignedIntValue] };
        let mods: u32 = unsafe { msg_send![&*mods, unsignedIntValue] };
        if enabled && Some(code) == keycode(hotkey.key) && mods == modifiers {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) struct Registration {
    manager: Rc<GlobalHotKeyManager>,
    active: Option<[HotKey; 2]>,
    owned: Vec<HotKey>,
}

impl Registration {
    pub(super) fn new() -> Result<Self, String> {
        Ok(Self {
            manager: crate::hotkeys::manager()?,
            active: None,
            owned: Vec::new(),
        })
    }

    pub(super) fn apply(&mut self, next: [HotKey; 2]) -> Result<(), String> {
        for key in next {
            if system_conflict(key)? {
                return Err(format!(
                    "{} está ativo nos Ajustes do Sistema. Escolha outra combinação.",
                    canonical(key)
                ));
            }
        }

        let active = self.active;
        let previous = active.as_slice().as_flattened();
        let mut added = Vec::new();
        for key in next.into_iter().filter(|key| !previous.contains(key)) {
            if let Err(error) = self.manager.register(key) {
                for key in added {
                    let _ = self.manager.unregister(key);
                    self.owned.retain(|owned| *owned != key);
                }
                return Err(format!(
                    "O atalho {} está em uso ou não pôde ser registrado: {error}",
                    canonical(key)
                ));
            }
            added.push(key);
            self.owned.push(key);
        }
        for key in previous.iter().filter(|key| !next.contains(key)) {
            if let Err(error) = self.manager.unregister(*key) {
                // O chamador descarta o registro parcial e libera as teclas restantes.
                self.active = None;
                return Err(format!(
                    "Não foi possível remover {}: {error}",
                    canonical(*key)
                ));
            }
            self.owned.retain(|owned| owned != key);
        }
        self.active = Some(next);
        Ok(())
    }

    pub(super) fn active(&self) -> Option<[HotKey; 2]> {
        self.active
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        for key in self.owned.drain(..) {
            let _ = self.manager.unregister(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_shifted_digit_keeps_its_physical_key_and_modifiers() {
        let modifiers = NSEventModifierFlags::Command | NSEventModifierFlags::Shift;
        assert_eq!(
            from_keycode(20, modifiers | NSEventModifierFlags::CapsLock).map(canonical),
            Ok("Command+Shift+3".into())
        );
        assert_eq!(
            from_keycode(21, modifiers).map(canonical),
            Ok("Command+Shift+4".into())
        );
        assert!(from_keycode(23, modifiers).is_err());
        assert!(from_keycode(53, modifiers).is_err());
    }

    #[test]
    fn only_distinct_supported_shortcuts_are_accepted() {
        let pair = validate_pair("Command+Option+3", "Command+Option+4").unwrap();
        assert_eq!(
            pair.map(canonical),
            ["Command+Option+3", "Command+Option+4"]
        );
        assert!(validate_pair("Command+Option+3", "Command+Option+3").is_err());
        assert!(parse("Command+Shift+5").is_err());
        assert!(parse("Command+C").is_err());
    }
}
