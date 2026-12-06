use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Global, KeyBinding, WindowBounds, WindowKind,
    WindowOptions, actions, px, size,
};

use super::{ClipboardHistory, paste::PasteTarget, ui::ClipboardView};

actions!(clipx, [OpenClipboard, ToggleClipboard]);

#[derive(Default)]
struct ClipboardWindow {
    handle: Option<AnyWindowHandle>,
    generation: u64,
}

impl Global for ClipboardWindow {}

pub(super) fn init(cx: &mut App) {
    cx.set_global(ClipboardWindow::default());

    cx.on_action(|_: &OpenClipboard, cx| open(cx));
    cx.on_action(|_: &ToggleClipboard, cx| toggle(cx));
    cx.bind_keys([KeyBinding::new("cmd-shift-v", ToggleClipboard, None)]);

    cx.on_window_closed(|cx, id| {
        let state = cx.global_mut::<ClipboardWindow>();

        if state.handle.is_some_and(|handle| handle.window_id() == id) {
            state.handle = None;
        }
    })
    .detach();
}

pub(crate) fn open(cx: &mut App) {
    if let Some(handle) = cx.global::<ClipboardWindow>().handle {
        if handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
        {
            cx.activate(true);
            return;
        }
    }

    let target = PasteTarget::current();

    cx.global_mut::<ClipboardWindow>().generation += 1;

    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(900.), px(560.)),
            cx,
        ))),
        window_min_size: Some(size(px(760.), px(460.))),
        kind: WindowKind::PopUp,
        titlebar: None,
        is_minimizable: false,
        ..Default::default()
    };

    match gpui_kit::open_window(options, cx, |window, cx| {
        crate::state::ThemeState::observe(window);

        cx.new(|cx| ClipboardView::new(target, window, cx))
    }) {
        Ok((handle, _)) => {
            cx.global_mut::<ClipboardWindow>().handle = Some(handle);
            cx.activate(true);
        }
        Err(error) => {
            crate::telemetry::error("clipboard.window", "open_failed");
            eprintln!("Não foi possível abrir o ClipX: {error}");
            cx.global_mut::<ClipboardHistory>().error =
                Some("Não foi possível abrir o ClipX.".into());
        }
    }
}

pub(super) fn toggle(cx: &mut App) {
    if let Some(handle) = cx.global::<ClipboardWindow>().handle {
        let closed = handle
            .update(cx, |_, window, _| {
                if window.is_window_active() {
                    window.remove_window();
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);

        if closed {
            return;
        }
    }

    open(cx);
}

pub(super) fn generation(cx: &App) -> u64 {
    cx.global::<ClipboardWindow>().generation
}
