use gpui::{App, Global};
use objc2::{AnyThread, DefinedClass};
use objc2::{
    MainThreadMarker, MainThreadOnly, define_class, rc::Retained, runtime::AnyObject, sel,
};
use objc2_app_kit::{NSImage, NSMenu, NSMenuItem, NSStatusBar, NSStatusItem};
use objc2_foundation::{NSData, NSObject, NSString};

use super::{capture::CaptureMode, permission, shortcuts, workflow};

#[derive(Clone, Copy)]
enum Command {
    Capture(CaptureMode),
    ShowEditor,
    Shortcuts,
    Permission,
    Logs,
    Appearance,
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
        #[unsafe(method(showEditor:))]
        fn show_editor(&self, _: &AnyObject) { self.send(Command::ShowEditor); }
        #[unsafe(method(shortcuts:))]
        fn shortcuts(&self, _: &AnyObject) { self.send(Command::Shortcuts); }
        #[unsafe(method(permission:))]
        fn permission(&self, _: &AnyObject) { self.send(Command::Permission); }
        #[unsafe(method(showAppearance:))]
        fn show_appearance(&self, _: &AnyObject) { self.send(Command::Appearance); }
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
}

struct Tray {
    status: Retained<NSStatusItem>,
    capture_items: [Retained<NSMenuItem>; 3],
    show_editor: Retained<NSMenuItem>,
    _actions: Retained<TrayActions>,
}

impl Global for Tray {}

impl Drop for Tray {
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.status);
    }
}

pub(super) fn init(cx: &mut App) {
    let mtm = MainThreadMarker::new().expect("a barra de menus usa a thread principal");
    let (sender, receiver) = async_channel::bounded(8);
    let actions =
        unsafe { objc2::msg_send![super(TrayActions::alloc(mtm).set_ivars(sender)), init] };
    let actions: Retained<TrayActions> = actions;
    let menu = NSMenu::new(mtm);
    menu.setAutoenablesItems(false);
    let capture_items = [
        actions.item(&menu, "Capturar tela principal", sel!(captureScreen:)),
        actions.item(&menu, "Capturar região…", sel!(captureRegion:)),
        actions.item(&menu, "Capturar janela…", sel!(captureWindow:)),
    ];
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    let show_editor = actions.item(&menu, "Mostrar editor", sel!(showEditor:));
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    actions.item(&menu, "Aparência…", sel!(showAppearance:));
    actions.item(&menu, "Atalhos…", sel!(shortcuts:));
    actions.item(&menu, "Permissão de captura…", sel!(permission:));
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    actions.item(&menu, "Ver logs…", sel!(showLogs:));
    actions.item(&menu, "Abrir Órbita", sel!(openOrbita:));
    actions.item(&menu, "Sair do Órbita", sel!(quitOrbita:));

    let status = NSStatusBar::systemStatusBar().statusItemWithLength(-1.0);
    if let Some(button) = status.button(mtm) {
        if let Some(icon) = icon() {
            icon.setTemplate(true);
            button.setImage(Some(&icon));
        } else {
            button.setTitle(&NSString::from_str("Órbita"));
        }
        button.setToolTip(Some(&NSString::from_str("RSX — Capturas de tela")));
    }
    status.setMenu(Some(&menu));
    cx.set_global(Tray {
        status,
        capture_items,
        show_editor,
        _actions: actions,
    });
    sync(cx);

    cx.spawn(async move |cx| {
        while let Ok(command) = receiver.recv().await {
            cx.update(|cx| match command {
                Command::Capture(mode) => workflow::start(mode, cx),
                Command::ShowEditor => super::show_editor(cx),
                Command::Shortcuts => {
                    if let Err(error) = shortcuts::open_settings(cx) {
                        workflow::alert(
                            "Não foi possível abrir os atalhos",
                            &error.to_string(),
                            cx,
                        );
                    }
                }
                Command::Permission => permission::show(cx),
                Command::Appearance => {
                    if let Err(error) = super::appearance::open(cx) {
                        workflow::alert(
                            "Não foi possível abrir a aparência",
                            &error.to_string(),
                            cx,
                        );
                    }
                }
                Command::Logs => {
                    if let Err(error) = super::logs_window::open(cx) {
                        workflow::alert("Não foi possível abrir os logs", &error.to_string(), cx);
                    }
                }
                Command::Orbita => crate::open_orbita(cx),
                Command::Quit => super::quit(cx),
            });
        }
    })
    .detach();
}

pub(super) fn sync(cx: &App) {
    let tray = cx.global::<Tray>();
    let enabled = super::enabled(cx);
    let ready = enabled && !workflow::is_busy(cx);
    if let Some(button) = MainThreadMarker::new().and_then(|mtm| tray.status.button(mtm)) {
        let description = if permission::status(cx) {
            "RSX — Capturas de tela"
        } else {
            "RSX — Consulte Permissão de captura… no menu"
        };
        button.setToolTip(Some(&NSString::from_str(description)));
    }
    tray.status.setVisible(enabled);
    for item in &tray.capture_items {
        item.setEnabled(ready);
    }
    tray.show_editor
        .setEnabled(ready && super::editor_window(cx).is_some());
}

fn icon() -> Option<Retained<NSImage>> {
    let data = NSData::with_bytes(crate::assets::ORBITA_LOGO_BYTES);
    let icon = NSImage::initWithData(NSImage::alloc(), &data)?;
    icon.setSize(objc2_foundation::NSSize::new(18., 18.));
    Some(icon)
}
