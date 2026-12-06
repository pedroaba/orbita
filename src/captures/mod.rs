#[cfg(target_os = "macos")]
mod appearance;
#[cfg(target_os = "macos")]
mod capture;
mod clipboard;
mod color_math;
mod document;
mod editor;
mod geometry;
#[cfg(target_os = "macos")]
pub(crate) mod menus;
#[cfg(target_os = "macos")]
mod notice;
#[cfg(target_os = "macos")]
mod onboarding;
mod palette;
#[cfg(target_os = "macos")]
mod permission;
#[cfg(target_os = "macos")]
mod permission_policy;
mod png;
pub(crate) mod preferences;
#[cfg(target_os = "macos")]
mod termination;
#[cfg(target_os = "macos")]
mod tray;
#[cfg(target_os = "macos")]
mod workflow;

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Global, WeakEntity, WindowBounds, WindowOptions,
    point, px, size,
};

#[cfg(target_os = "macos")]
pub(crate) use capture::CaptureMode;
#[cfg(target_os = "macos")]
pub(crate) use workflow::start as start_capture;

use self::editor::{Capture, Editor};
use crate::theme::window_tokens;

pub(crate) const AVAILABLE: bool = cfg!(target_os = "macos");
pub(crate) const VERSION: &str = "0.3.0";
const ENABLED_PREFERENCE: &str = "rsx-enabled";

#[derive(Default)]
struct CapturesWindow(Option<(AnyWindowHandle, WeakEntity<Editor>)>);

impl Global for CapturesWindow {}

struct CapturesEnabled(bool);
impl Global for CapturesEnabled {}

pub(crate) fn set_enabled(enabled: bool, cx: &mut App) -> Result<(), String> {
    if cx.global::<CapturesEnabled>().0 == enabled {
        return Ok(());
    }
    let value = if enabled { "enabled" } else { "disabled" };
    preferences::write(ENABLED_PREFERENCE, value)
        .map_err(|error| format!("Não foi possível salvar a configuração de Capturas: {error}"))?;
    cx.set_global(CapturesEnabled(enabled));
    #[cfg(target_os = "macos")]
    {
        crate::shortcuts::set_enabled(enabled, cx);
        if !enabled {
            workflow::discard_result(cx);
        }
        tray::sync(cx);
        update_activation_policy(cx);
    }
    cx.refresh_windows();
    Ok(())
}

pub(crate) fn enabled(cx: &App) -> bool {
    AVAILABLE && cx.global::<CapturesEnabled>().0
}

pub(crate) fn init(cx: &mut App, demo: bool) {
    cx.set_global(CapturesWindow::default());
    let enabled = !demo
        && !preferences::read(ENABLED_PREFERENCE).is_ok_and(|value| value.trim() == "disabled");
    cx.set_global(CapturesEnabled(enabled));
    editor::bind_keys(cx);
    #[cfg(target_os = "macos")]
    {
        termination::install();
        workflow::init(cx);
        permission::init(cx);
        if !demo {
            tray::init(cx);
        }
        cx.on_window_closed(|cx, id| {
            appearance::on_closed(cx, id);
            if editor_window(cx).is_some_and(|(handle, _)| handle.window_id() == id) {
                cx.global_mut::<CapturesWindow>().0 = None;
                termination::set_editor(termination::EditorState::Ready);
                tray::sync(cx);
            }
            update_activation_policy(cx);
        })
        .detach();
    }
}

#[cfg(target_os = "macos")]
fn update_activation_policy(cx: &mut App) {
    if cx.windows().is_empty() {
        let policy = if enabled(cx) {
            gpui_kit::ActivationPolicy::Accessory
        } else {
            gpui_kit::ActivationPolicy::Regular
        };
        cx.set_activation_policy(policy);
    }
}

fn editor_window(cx: &App) -> Option<(AnyWindowHandle, WeakEntity<Editor>)> {
    cx.global::<CapturesWindow>().0.clone()
}

#[cfg(target_os = "macos")]
fn show_editor(cx: &mut App) {
    if workflow::is_busy(cx) {
        return;
    }
    if let Some((handle, _)) = editor_window(cx) {
        cx.set_activation_policy(gpui_kit::ActivationPolicy::Regular);
        if handle
            .update(cx, |_, window, _| workflow::reveal(window))
            .is_ok()
        {
            cx.activate(true);
        }
    }
}

fn open_demo(cx: &mut App) -> gpui_kit::Result<()> {
    let capture = png::demo()
        .and_then(Capture::decode)
        .map_err(std::io::Error::other)?;
    open_window(capture, Some(Ok("Imagem de demonstração".into())), cx)
}

pub(crate) fn finish_startup(demo: bool, cx: &mut App) {
    if demo {
        if let Err(error) = open_demo(cx) {
            eprintln!("Não foi possível abrir a demonstração do RSX: {error}");
        }
        return;
    }
    #[cfg(target_os = "macos")]
    if enabled(cx) {
        onboarding::show_once(cx);
    }
}

pub(crate) fn refresh_permission(cx: &mut App) {
    #[cfg(target_os = "macos")]
    permission::refresh(cx);
    #[cfg(not(target_os = "macos"))]
    let _ = cx;
}

fn open_window(
    capture: Capture,
    status: Option<Result<String, String>>,
    cx: &mut App,
) -> gpui_kit::Result<()> {
    #[cfg(target_os = "macos")]
    cx.set_activation_policy(gpui_kit::ActivationPolicy::Regular);

    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(window_tokens::INITIAL_WIDTH, window_tokens::INITIAL_HEIGHT),
            cx,
        ))),
        window_min_size: Some(size(px(770.), px(520.))),
        titlebar: Some(gpui_kit::TitlebarOptions {
            title: Some("RSX · Capturas".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(18.), px(18.))),
        }),
        ..Default::default()
    };
    let (window, view) = gpui_kit::open_window(options, cx, |window, cx| {
        crate::state::ThemeState::observe(window);
        cx.new(|cx| Editor::new(capture, status, window, cx))
    })?;
    cx.global_mut::<CapturesWindow>().0 = Some((window, view.downgrade()));
    #[cfg(target_os = "macos")]
    {
        termination::set_editor(view.read(cx).termination_state());
        cx.observe(&view, move |view, cx| {
            if editor_window(cx).is_some_and(|(active, _)| active == window) {
                termination::set_editor(view.read(cx).termination_state());
            }
        })
        .detach();
        tray::sync(cx);
    }
    cx.activate(true);
    Ok(())
}

pub(crate) fn quit(cx: &mut App) {
    #[cfg(target_os = "macos")]
    if workflow::is_busy(cx) {
        return;
    }
    #[cfg(target_os = "macos")]
    if termination::is_installed() {
        cx.quit();
        return;
    }
    if let Some((window, editor)) = editor_window(cx)
        && window
            .update(cx, |_, window, cx| {
                editor.update(cx, |editor, cx| editor.request_quit(window, cx))
            })
            .is_ok_and(|result| result.is_ok())
    {
        return;
    }
    cx.quit();
}

#[cfg(target_os = "macos")]
mod diagnostics;
#[cfg(target_os = "macos")]
pub(crate) use diagnostics::run_flag as run_diagnostic;
