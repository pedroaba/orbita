use gpui::{
    App, KeyBinding, Menu, MenuItem, OsAction, actions,
    component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo},
};

use super::{
    capture::CaptureMode,
    editor::{CloseCaptures, SavePng},
    workflow,
};

actions!(
    rsx_menu,
    [Screen, Region, Window, Shortcuts, Permission, Logs]
);

pub(crate) fn build(mut app_menu: Menu, cx: &mut App) -> Vec<Menu> {
    cx.on_action(|_: &Screen, cx| workflow::start(CaptureMode::Screen, cx));
    cx.on_action(|_: &Region, cx| workflow::start(CaptureMode::Region, cx));
    cx.on_action(|_: &Window, cx| workflow::start(CaptureMode::Window, cx));
    cx.on_action(|_: &Permission, cx| super::permission::show(cx));
    cx.on_action(|_: &Shortcuts, cx| {
        if let Err(error) = super::shortcuts::open_settings(cx) {
            workflow::alert("Não foi possível abrir os atalhos", &error.to_string(), cx);
        }
    });
    cx.on_action(|_: &Logs, cx| {
        if let Err(error) = super::logs_window::open(cx) {
            workflow::alert("Não foi possível abrir os logs", &error.to_string(), cx);
        }
    });
    cx.bind_keys([KeyBinding::new("cmd-,", Shortcuts, None)]);

    app_menu.items.splice(
        0..0,
        [
            MenuItem::action("Atalhos do RSX…", Shortcuts),
            MenuItem::action("Permissão de captura…", Permission),
            MenuItem::action("Ver logs do RSX…", Logs),
            MenuItem::separator(),
        ],
    );
    vec![
        app_menu,
        Menu {
            disabled: false,
            name: "Captura".into(),
            items: vec![
                MenuItem::action("Capturar tela principal", Screen),
                MenuItem::action("Capturar região…", Region),
                MenuItem::action("Capturar janela…", Window),
                MenuItem::separator(),
                MenuItem::action("Salvar PNG…", SavePng),
                MenuItem::action("Fechar editor", CloseCaptures),
            ],
        },
        Menu {
            disabled: false,
            name: "Editar".into(),
            items: vec![
                MenuItem::os_action("Desfazer", Undo, OsAction::Undo),
                MenuItem::os_action("Refazer", Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action("Recortar", Cut, OsAction::Cut),
                MenuItem::os_action("Copiar", Copy, OsAction::Copy),
                MenuItem::os_action("Colar", Paste, OsAction::Paste),
                MenuItem::os_action("Selecionar tudo", SelectAll, OsAction::SelectAll),
            ],
        },
    ]
}
