use std::time::Duration;

use core_graphics::{
    event::{CGEvent, CGEventFlags},
    event_source::{CGEventSource, CGEventSourceStateID},
};
use gpui_kit::App;
use objc2::{
    rc::{Retained, autoreleasepool},
    runtime::ProtocolObject,
};
use objc2_app_kit::{
    NSApplicationActivationOptions, NSPasteboard, NSPasteboardItem, NSPasteboardTypeString,
    NSPasteboardWriting, NSRunningApplication, NSWorkspace,
};
use objc2_foundation::{NSArray, NSString};

use super::{ClipboardHistory, window};

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

pub(super) struct PasteTarget(Retained<NSRunningApplication>);

impl PasteTarget {
    pub(super) fn current() -> Option<Self> {
        let application = NSWorkspace::sharedWorkspace().frontmostApplication()?;

        (application.processIdentifier() != std::process::id() as i32).then_some(Self(application))
    }

    pub(super) fn check(&self) -> Result<(), String> {
        if self.0.isTerminated() {
            return Err("Texto copiado. O aplicativo de destino foi encerrado.".into());
        }

        // SAFETY: função sem argumentos do framework ApplicationServices.
        if !unsafe { AXIsProcessTrusted() } {
            return Err("Texto copiado. Para colar automaticamente, permita o Órbita em Ajustes do Sistema → Privacidade e Segurança → Acessibilidade. Você também pode usar ⌘V.".into());
        }

        Ok(())
    }

    pub(super) fn paste(self, cx: &mut App) {
        let generation = window::generation(cx);
        let executor = cx.background_executor().clone();

        #[allow(deprecated)]
        let activated = self
            .0
            .activateWithOptions(NSApplicationActivationOptions::ActivateIgnoringOtherApps);

        if !activated {
            cx.global_mut::<ClipboardHistory>().error =
                Some("Texto copiado. Não foi possível ativar o destino; use ⌘V.".into());
            return;
        }

        cx.spawn(async move |cx| {
            for _ in 0..20 {
                executor.timer(Duration::from_millis(50)).await;

                if cx.update(|cx| window::generation(cx)) != generation {
                    return;
                }

                let frontmost = NSWorkspace::sharedWorkspace().frontmostApplication();

                if !frontmost
                    .is_some_and(|app| app.processIdentifier() == self.0.processIdentifier())
                {
                    continue;
                }

                if let Err(error) = post_paste(self.0.processIdentifier()) {
                    cx.update(|cx| cx.global_mut::<ClipboardHistory>().error = Some(error));
                }

                return;
            }

            cx.update(|cx| {
                cx.global_mut::<ClipboardHistory>().error =
                    Some("Texto copiado. O destino não recuperou o foco; use ⌘V.".into());
            });
        })
        .detach();
    }
}

pub(super) fn copy_text(text: &str) -> Result<(), String> {
    autoreleasepool(|_| copy_text_to(&NSPasteboard::generalPasteboard(), text))
}

fn copy_text_to(pasteboard: &NSPasteboard, text: &str) -> Result<(), String> {
    let item = NSPasteboardItem::new();
    // SAFETY: constante de texto exportada pelo AppKit.
    let text_type = unsafe { NSPasteboardTypeString };

    if !item.setString_forType(&NSString::from_str(text), text_type)
        || !item.setString_forType(
            &NSString::from_str("Orbita"),
            &NSString::from_str("org.orbita.self"),
        )
    {
        return Err("Não foi possível preparar a cópia do texto.".into());
    }

    let item: Retained<ProtocolObject<dyn NSPasteboardWriting>> =
        ProtocolObject::from_retained(item);
    let objects = NSArray::from_retained_slice(&[item]);
    pasteboard.clearContents();

    if !pasteboard.writeObjects(&objects) {
        return Err("O macOS não confirmou a cópia do texto.".into());
    }

    Ok(())
}

fn post_paste(pid: i32) -> Result<(), String> {
    let failure = || "Texto copiado. Não foi possível colar automaticamente; use ⌘V.".to_owned();
    let source =
        CGEventSource::new(CGEventSourceStateID::CombinedSessionState).map_err(|_| failure())?;
    let down = CGEvent::new_keyboard_event(source.clone(), 9, true).map_err(|_| failure())?;
    let up = CGEvent::new_keyboard_event(source, 9, false).map_err(|_| failure())?;

    down.set_flags(CGEventFlags::CGEventFlagCommand);
    up.set_flags(CGEventFlags::CGEventFlagCommand);
    down.post_to_pid(pid);
    up.post_to_pid(pid);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_exact_text_with_the_self_marker_without_using_the_general_clipboard() {
        autoreleasepool(|_| {
            let pasteboard = NSPasteboard::pasteboardWithUniqueName();
            let text = "  Olá 🪐\nsegunda linha\n";

            copy_text_to(&pasteboard, text).unwrap();

            // SAFETY: constante de texto exportada pelo AppKit.
            let text_type = unsafe { NSPasteboardTypeString };

            assert_eq!(
                pasteboard.stringForType(text_type).unwrap().to_string(),
                text
            );
            assert_eq!(
                pasteboard
                    .stringForType(&NSString::from_str("org.orbita.self"))
                    .unwrap()
                    .to_string(),
                "Orbita"
            );
        });
    }
}
