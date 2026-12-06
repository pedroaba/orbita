use std::time::Duration;

use gpui_kit::{AnyWindowHandle, App, AppContext as _, Global, Window};
use objc2::rc::Retained;
use objc2_app_kit::{NSView, NSWindow};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::telemetry;

use super::{
    capture::{self, CaptureMode},
    clipboard,
    editor::Capture,
    permission, tray,
};

#[derive(Default)]
struct Session {
    running: bool,
    discard: bool,
}

impl Global for Session {}

#[derive(Default)]
struct CaptureStorage(Option<capture::Storage>);
impl Global for CaptureStorage {}

pub(super) fn init(cx: &mut App) {
    cx.set_global(Session::default());
    cx.set_global(CaptureStorage::default());
}

pub(super) fn is_busy(cx: &App) -> bool {
    capture_in_progress(cx) || super::termination::confirming()
}

fn capture_in_progress(cx: &App) -> bool {
    cx.global::<Session>().running || permission::request_in_progress(cx)
}

pub(super) fn sync_activity(cx: &App) {
    super::termination::set_capture_busy(capture_in_progress(cx));
    tray::sync(cx);
}

pub(super) fn discard_result(cx: &mut App) {
    cx.global_mut::<Session>().discard = true;
}

pub(crate) fn start(mode: CaptureMode, cx: &mut App) {
    if !super::enabled(cx) || is_busy(cx) {
        return;
    }
    tracing::info!(?mode, "capture.requested");
    permission::authorize_capture(cx, move |cx| start_authorized(mode, cx));
}

fn start_authorized(mode: CaptureMode, cx: &mut App) {
    if !super::enabled(cx) || is_busy(cx) {
        return;
    }
    // Acquire only when capturing. A preview must not reserve the real app's
    // storage; a transient conflict must be retryable after the owner exits.
    let storage = &mut cx.global_mut::<CaptureStorage>().0;
    if storage.is_none() {
        match capture::Storage::open() {
            Ok(opened) => *storage = Some(opened),
            Err(error) => {
                alert("Não foi possível iniciar a captura", &error, cx);
                return;
            }
        }
    }
    if let Some((handle, editor)) = super::editor_window(cx)
        && handle
            .update(cx, |_, window, cx| {
                editor.update(cx, |editor, cx| {
                    editor.request_replacement(window, cx, move |editor, window, cx| {
                        if super::enabled(cx) && !is_busy(cx) {
                            editor.capture_started(cx);
                            hide(window);
                            run(mode, Some(handle), cx);
                        }
                    });
                })
            })
            .is_ok_and(|result| result.is_ok())
    {
        return;
    }
    run(mode, None, cx);
}

fn run(mode: CaptureMode, previous: Option<AnyWindowHandle>, cx: &mut App) {
    let Some(storage) = &cx.global::<CaptureStorage>().0 else {
        return;
    };
    let root = storage.root.clone();
    let _operation = telemetry::Operation::start("capture.workflow");
    let context = telemetry::current_context();
    let completion_context = context.clone();
    *cx.global_mut::<Session>() = Session {
        running: true,
        ..Default::default()
    };
    sync_activity(cx);
    let timer = cx.background_executor().timer(Duration::from_millis(180));
    let task = cx.background_spawn(async move {
        timer.await;
        let _parent = context.attach();
        let _operation = telemetry::Operation::start("capture.native");
        capture::run(mode, &root)?.map(Capture::decode).transpose()
    });
    cx.spawn(async move |cx| {
        let result = task.await;
        let _parent = completion_context.attach();
        let _operation = telemetry::Operation::start("capture.finish");
        cx.update(|cx| finish(previous, result, cx));
    })
    .detach();
}

fn finish(
    previous: Option<AnyWindowHandle>,
    result: Result<Option<Capture>, String>,
    cx: &mut App,
) {
    let discarded = cx.global::<Session>().discard;
    *cx.global_mut::<Session>() = Session::default();
    sync_activity(cx);

    let (mut capture, error) = match result {
        Ok(Some(mut capture)) if !discarded => {
            tracing::info!("capture.succeeded");
            let copied = clipboard::copy(&capture.original).map(|()| {
                capture.document.mark_exported();
                "Captura copiada.".to_owned()
            });
            (Some((capture, copied)), None)
        }
        Err(error) if !discarded => (None, Some(error)),
        _ => {
            tracing::info!("capture.cancelled");
            (None, None)
        }
    };
    if let Some(previous) = previous
        && let Some((current, editor)) = super::editor_window(cx)
        && previous == current
    {
        let _ = current.update(cx, |_, window, cx| {
            let _ = editor.update(cx, |editor, cx| {
                editor.capture_finished(capture.take(), window, cx)
            });
        });
        super::show_editor(cx);
    }
    if let Some((capture, status)) = capture
        && let Err(error) = super::open_window(capture, Some(status), cx)
    {
        super::update_activation_policy(cx);
        alert("Não foi possível abrir a captura", &error.to_string(), cx);
    }
    if let Some(error) = error {
        alert("Falha na captura", &error, cx);
    }
}

pub(super) fn alert(title: &str, detail: &str, cx: &mut App) {
    telemetry::error(title, detail);
    super::notice::show(title, detail, cx);
}

fn native_window(window: &Window) -> Option<Retained<NSWindow>> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return None;
    };
    // GPUI owns this NSView while the window handle is borrowed.
    let view = unsafe { appkit.ns_view.cast::<NSView>().as_ref() };
    view.window()
}

fn hide(window: &Window) {
    if let Some(native) = native_window(window) {
        native.orderOut(None);
    }
}

pub(super) fn reveal(window: &Window) {
    if let Some(native) = native_window(window)
        && native.isMiniaturized()
    {
        native.deminiaturize(None);
    }
    window.activate_window();
}
