//! The shared Órbita menu bar entry, with app actions before settings and support.
use crate::{clipx_shortcuts::ClipXShortcuts, screens::SettingsSection, shortcuts};
use global_hotkey::hotkey::{HotKey, Modifiers};
use gpui_kit::{App, Global};
use objc2::{AnyThread, DefinedClass};
use objc2::{
    MainThreadMarker, MainThreadOnly, define_class, rc::Retained, runtime::AnyObject, sel,
};
use objc2_app_kit::{NSEventModifierFlags, NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem};
use objc2_foundation::{NSData, NSObject, NSString};

use super::{capture::CaptureMode, permission, workflow};

#[derive(Clone, Copy)]
enum Command {
    Capture(CaptureMode),
    ClipX,
    ShowEditor,
    Settings(SettingsSection),
    Permission,
    Logs,
    Orbita,
    Quit,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = async_channel::Sender<Command>]
    struct TrayActions;

    impl TrayActions {
        #[unsafe(method(captureScreen:))]
        fn capture_screen(&self, _: &AnyObject) { self.send(Command::Capture(CaptureMode::Screen)); }
        #[unsafe(method(captureRegion:))]
        fn capture_region(&self, _: &AnyObject) { self.send(Command::Capture(CaptureMode::Region)); }
        #[unsafe(method(captureWindow:))]
        fn capture_window(&self, _: &AnyObject) { self.send(Command::Capture(CaptureMode::Window)); }
        #[unsafe(method(openClipX:))]
        fn open_clipx(&self, _: &AnyObject) { self.send(Command::ClipX); }
        #[unsafe(method(showEditor:))]
        fn show_editor(&self, _: &AnyObject) { self.send(Command::ShowEditor); }
        #[unsafe(method(generalSettings:))]
        fn general_settings(&self, _: &AnyObject) { self.send(Command::Settings(SettingsSection::General)); }
        #[unsafe(method(spixSettings:))]
        fn spix_settings(&self, _: &AnyObject) { self.send(Command::Settings(SettingsSection::Spix)); }
        #[unsafe(method(clipxSettings:))]
        fn clipx_settings(&self, _: &AnyObject) { self.send(Command::Settings(SettingsSection::ClipX)); }
        #[unsafe(method(permission:))]
        fn permission(&self, _: &AnyObject) { self.send(Command::Permission); }
        #[unsafe(method(showLogs:))]
        fn show_logs(&self, _: &AnyObject) { self.send(Command::Logs); }
        #[unsafe(method(openOrbita:))]
        fn open_orbita(&self, _: &AnyObject) { self.send(Command::Orbita); }
        #[unsafe(method(quitOrbita:))]
        fn quit_orbita(&self, _: &AnyObject) { self.send(Command::Quit); }
    }
);

impl TrayActions {
    fn send(&self, command: Command) {
        let _ = self.ivars().try_send(command);
    }

    fn item(
        &self,
        menu: &NSMenu,
        title: &str,
        action: objc2::runtime::Sel,
    ) -> Retained<NSMenuItem> {
        // The target is retained by Tray for as long as the menu is installed.
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm()),
                &NSString::from_str(title),
                Some(action),
                &NSString::from_str(""),
            )
        };
        unsafe { item.setTarget(Some(self)) };
        menu.addItem(&item);
        item
    }

    fn submenu(&self, menu: &NSMenu, title: &str, symbol: &str) -> Retained<NSMenu> {
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm()),
                &NSString::from_str(title),
                None,
                &NSString::from_str(""),
            )
        };
        menu.addItem(&item);
        set_icon(&item, symbol);
        let submenu = NSMenu::new(self.mtm());
        submenu.setAutoenablesItems(false);
        item.setSubmenu(Some(&submenu));
        submenu
    }
}

struct Tray {
    status: Retained<NSStatusItem>,
    clipx: Retained<NSMenuItem>,
    capture_status: Retained<NSMenuItem>,
    capture_items: [Retained<NSMenuItem>; 3],
    show_editor: Retained<NSMenuItem>,
    quit: Retained<NSMenuItem>,
    _actions: Retained<TrayActions>,
}
impl Global for Tray {}
impl Drop for Tray {
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.status);
    }
}

pub(crate) fn is_installed(cx: &App) -> bool {
    cx.has_global::<Tray>()
}

pub(super) fn init(cx: &mut App) {
    let mtm = MainThreadMarker::new().expect("a barra de menus usa a thread principal");
    let (sender, receiver) = async_channel::bounded(8);
    let actions =
        unsafe { objc2::msg_send![super(TrayActions::alloc(mtm).set_ivars(sender)), init] };
    let actions: Retained<TrayActions> = actions;
    let menu = NSMenu::new(mtm);
    menu.setAutoenablesItems(false);

    let clipx = actions.item(&menu, "Abrir ClipX", sel!(openClipX:));
    set_icon(&clipx, "doc.on.clipboard");
    let spix = actions.submenu(&menu, "Spix", "viewfinder");
    let capture_status = actions.item(&spix, "", sel!(showEditor:));
    capture_status.setEnabled(false);
    let capture_items = [
        actions.item(&spix, "Capturar tela principal", sel!(captureScreen:)),
        actions.item(&spix, "Capturar região…", sel!(captureRegion:)),
        actions.item(&spix, "Capturar janela…", sel!(captureWindow:)),
    ];
    spix.addItem(&NSMenuItem::separatorItem(mtm));
    let show_editor = actions.item(&spix, "Mostrar editor", sel!(showEditor:));

    menu.addItem(&NSMenuItem::separatorItem(mtm));
    let orbita = actions.item(&menu, "Abrir Órbita", sel!(openOrbita:));
    set_icon(&orbita, "square.grid.2x2");
    let settings = actions.submenu(&menu, "Configurações", "gearshape");
    actions.item(&settings, "Geral…", sel!(generalSettings:));
    actions.item(&settings, "Spix…", sel!(spixSettings:));
    actions.item(&settings, "ClipX…", sel!(clipxSettings:));
    settings.addItem(&NSMenuItem::separatorItem(mtm));
    actions.item(&settings, "Permissão de captura…", sel!(permission:));
    let logs = actions.item(&menu, "Ver logs do Órbita…", sel!(showLogs:));
    set_icon(&logs, "doc.text.magnifyingglass");
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    let quit = actions.item(&menu, "Sair do Órbita", sel!(quitOrbita:));

    let status = NSStatusBar::systemStatusBar().statusItemWithLength(-1.0);
    if let Some(button) = status.button(mtm) {
        if let Some(icon) = icon() {
            icon.setTemplate(true);
            button.setImage(Some(&icon));
        } else {
            button.setTitle(&NSString::from_str("Órbita"));
        }
    }
    status.setMenu(Some(&menu));
    cx.set_global(Tray {
        status,
        clipx,
        capture_status,
        capture_items,
        show_editor,
        quit,
        _actions: actions,
    });
    sync(cx);
    cx.observe_global::<ClipXShortcuts>(|cx| sync(cx)).detach();

    cx.spawn(async move |cx| {
        while let Ok(command) = receiver.recv().await {
            cx.update(|cx| match command {
                Command::Capture(mode) => workflow::start(mode, cx),
                Command::ClipX => crate::clipboard::open(cx),
                Command::ShowEditor => super::show_editor(cx),
                Command::Settings(section) => crate::open_settings_section(section, cx),
                Command::Permission => permission::show(cx),
                Command::Logs => crate::telemetry::open(cx),
                Command::Orbita => crate::open_orbita(cx),
                Command::Quit => super::quit(cx),
            });
        }
    })
    .detach();
}

pub(crate) fn sync(cx: &App) {
    let Some(tray) = cx.try_global::<Tray>() else {
        return;
    };
    let enabled = super::enabled(cx);
    let busy = workflow::is_busy(cx);
    let ready = enabled && !busy;
    let state = if !enabled {
        Some("Spix desativado · ative em Apps")
    } else if busy {
        Some("Captura em andamento…")
    } else if !permission::status(cx) {
        Some("Permissão de captura necessária")
    } else {
        None
    };
    tray.capture_status.setHidden(state.is_none());
    if let Some(state) = state {
        tray.capture_status.setTitle(&NSString::from_str(state));
    }
    if let Some(button) = MainThreadMarker::new().and_then(|mtm| tray.status.button(mtm)) {
        button.setToolTip(Some(&NSString::from_str("Órbita — ClipX e Spix")));
    }
    // This entry belongs to Órbita and remains available when Spix is turned off.
    tray.status.setVisible(true);
    tray.clipx
        .setEnabled(cx.has_global::<crate::clipboard::ClipboardHistory>());
    set_shortcut(&tray.clipx, crate::clipboard::active_shortcut(cx));
    let bindings = shortcuts::bindings(cx);
    for (index, item) in tray.capture_items.iter().enumerate() {
        item.setEnabled(ready);
        set_shortcut(
            item,
            if enabled && index < 2 {
                bindings.map(|pair| pair[index])
            } else {
                None
            },
        );
    }
    tray.show_editor
        .setEnabled(ready && super::editor_window(cx).is_some());
    tray.quit.setEnabled(!busy);
}

fn set_icon(item: &NSMenuItem, name: &str) {
    if let Some(image) =
        NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)
    {
        item.setImage(Some(&image));
    }
}

fn set_shortcut(item: &NSMenuItem, hotkey: Option<HotKey>) {
    let (key, modifiers) = menu_shortcut(hotkey);
    item.setKeyEquivalent(&NSString::from_str(&key));
    item.setKeyEquivalentModifierMask(modifiers);
}

fn menu_shortcut(hotkey: Option<HotKey>) -> (String, NSEventModifierFlags) {
    let mut modifiers = NSEventModifierFlags::empty();
    let key = hotkey
        .map(|hotkey| {
            for (flag, native) in [
                (Modifiers::SUPER, NSEventModifierFlags::Command),
                (Modifiers::CONTROL, NSEventModifierFlags::Control),
                (Modifiers::ALT, NSEventModifierFlags::Option),
                (Modifiers::SHIFT, NSEventModifierFlags::Shift),
            ] {
                if hotkey.mods.contains(flag) {
                    modifiers |= native;
                }
            }
            hotkey
                .key
                .to_string()
                .trim_start_matches("Key")
                .trim_start_matches("Digit")
                .to_ascii_lowercase()
        })
        .unwrap_or_default();
    (key, modifiers)
}

fn icon() -> Option<Retained<NSImage>> {
    let data = NSData::with_bytes(crate::assets::ORBITA_LOGO_BYTES);
    let icon = NSImage::initWithData(NSImage::alloc(), &data)?;
    icon.setSize(objc2_foundation::NSSize::new(18., 18.));
    Some(icon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_shortcuts_preserve_letters_digits_and_modifiers() {
        assert_eq!(
            menu_shortcut(Some("Command+Shift+V".parse().unwrap())),
            (
                "v".into(),
                NSEventModifierFlags::Command | NSEventModifierFlags::Shift
            ),
        );
        assert_eq!(
            menu_shortcut(Some("Command+Control+Option+3".parse().unwrap())),
            (
                "3".into(),
                NSEventModifierFlags::Command
                    | NSEventModifierFlags::Control
                    | NSEventModifierFlags::Option
            ),
        );
    }

    #[test]
    fn unavailable_shortcuts_clear_the_native_key_equivalent() {
        assert_eq!(
            menu_shortcut(None),
            (String::new(), NSEventModifierFlags::empty())
        );
    }
}
