//! Immediate ClipX shortcut recording; no draft or Apply button.
use super::SettingsState;
use crate::clipx_shortcuts::{ClipXShortcuts, Shortcut, ShortcutAction};
use gpui_kit::{App, Keystroke};

impl SettingsState {
    pub(crate) fn cancel_shortcut_recording(&mut self, cx: &mut App) {
        let clipx = self.recording_shortcut.take().is_some();
        let spix = self.recording_spix.take().is_some();
        if !clipx && !spix {
            return;
        }
        #[cfg(target_os = "macos")]
        {
            crate::clipboard::set_shortcut_recording(false, cx);
            crate::shortcuts::set_recording(false, cx);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = cx;
    }
    pub(super) fn start_shortcut_recording(&mut self, action: ShortcutAction, cx: &mut App) {
        self.cancel_shortcut_recording(cx);
        self.recording_shortcut = Some(action);
        #[cfg(target_os = "macos")]
        {
            crate::clipboard::set_shortcut_recording(true, cx);
            crate::shortcuts::set_recording(true, cx);
        }
    }
    pub(crate) fn record_settings_shortcut(&mut self, key: &Keystroke, cx: &mut App) -> bool {
        if self.recording_spix.is_some() {
            if key.is_modifier_key() {
                return true;
            }
            if key.key == "escape" || key.key == "tab" {
                self.cancel_shortcut_recording(cx);
                self.message = None;
                self.message_error = false;
                return key.key != "tab";
            }
            #[cfg(target_os = "macos")]
            match crate::shortcuts::settings::record(
                self.recording_spix.unwrap(),
                key,
                &mut self.spix_pending,
                cx,
            ) {
                Ok(()) => {
                    self.cancel_shortcut_recording(cx);
                    self.message = None;
                    self.message_error = false;
                }
                Err(error) => {
                    self.message = Some(error);
                    self.message_error = true;
                }
            }
            return true;
        }
        self.record_clipx_shortcut(key, cx)
    }
    pub(crate) fn record_clipx_shortcut(&mut self, key: &Keystroke, cx: &mut App) -> bool {
        let Some(action) = self.recording_shortcut else {
            return false;
        };
        if key.is_modifier_key() {
            return true;
        }
        if key.key == "escape" {
            self.cancel_shortcut_recording(cx);
            self.message = None;
            self.message_error = false;
            return true;
        }
        let remove = key.key == "backspace"
            && !key.modifiers.platform
            && !key.modifiers.control
            && !key.modifiers.alt
            && !key.modifiers.shift;
        let next = if remove {
            Ok(None)
        } else {
            Shortcut::from_keystroke(key).map(Some)
        }
        .and_then(|binding| cx.global::<ClipXShortcuts>().with(action, binding));
        match next.and_then(|config| config.save(cx)) {
            Ok(()) => {
                self.cancel_shortcut_recording(cx);
                self.message = None;
                self.message_error = false;
            }
            Err(error) => {
                self.message = Some(error);
                self.message_error = true;
            }
        }
        true
    }
    pub(super) fn restore_shortcut(&mut self, action: ShortcutAction, cx: &mut App) {
        self.cancel_shortcut_recording(cx);
        if let Err(error) = cx
            .global::<ClipXShortcuts>()
            .restore(action)
            .and_then(|config| config.save(cx))
        {
            self.message = Some(error);
            self.message_error = true;
        }
    }
}
