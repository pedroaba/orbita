use super::ui::DrivesView;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Global, WindowBounds, WindowOptions, actions, px,
    size,
};

actions!(drix, [OpenDrives]);
struct DrivesWindow {
    enabled: bool,
    handle: Option<AnyWindowHandle>,
}
impl Global for DrivesWindow {}
pub(crate) fn init(cx: &mut App) {
    match super::onedrive::Service::start() {
        Ok(service) => cx.set_global(service),
        Err(error) => eprintln!("{error}"),
    }
    cx.set_global(DrivesWindow {
        enabled: true,
        handle: None,
    });
    cx.on_action(|_: &OpenDrives, cx| open(cx));
    cx.on_window_closed(|cx, id| {
        let state = cx.global_mut::<DrivesWindow>();
        if state.handle.is_some_and(|handle| handle.window_id() == id) {
            state.handle = None;
        }
    })
    .detach();
}
pub(crate) fn enabled(cx: &App) -> bool {
    cx.global::<DrivesWindow>().enabled
}
pub(crate) fn set_enabled(enabled: bool, cx: &mut App) {
    let state = cx.global_mut::<DrivesWindow>();
    state.enabled = enabled;
    if !enabled && let Some(handle) = state.handle.take() {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
    }
}
pub(crate) fn open(cx: &mut App) {
    if !enabled(cx) {
        return;
    }
    if let Some(handle) = cx.global::<DrivesWindow>().handle
        && handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        cx.activate(true);
        return;
    }
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1280.), px(760.)),
            cx,
        ))),
        window_min_size: Some(size(px(900.), px(600.))),
        titlebar: Some(gpui_kit::TitlebarOptions {
            title: Some("DriX · Órbita".into()),
            appears_transparent: true,
            traffic_light_position: Some(gpui_kit::point(px(18.), px(18.))),
        }),
        ..Default::default()
    };
    match gpui_kit::open_window(options, cx, |window, cx| {
        crate::state::ThemeState::observe(window);
        #[cfg(target_os = "macos")]
        crate::configure_native_window(window);
        cx.new(|cx| DrivesView::new(window, cx))
    }) {
        Ok((handle, _)) => {
            cx.global_mut::<DrivesWindow>().handle = Some(handle);
            cx.activate(true);
        }
        Err(error) => eprintln!("Não foi possível abrir o DriX: {error}"),
    }
}
