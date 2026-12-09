mod detector;
mod event;
mod history;
mod hotkey;
mod item;
mod macos;
mod paste;
mod persistence;
mod storage;
mod ui;
mod window;

use std::time::Duration;

use async_channel::Sender;
use gpui_kit::{App, Global, Task};

pub(crate) use history::ClipboardHistory;
pub(crate) use hotkey::{
    active as active_shortcut, configure as configure_shortcuts, handle as handle_hotkey,
    set_recording as set_shortcut_recording,
};
pub(crate) use window::{OpenClipboard, open};

use macos::ClipboardReader;

const POLL_INTERVAL: Duration = Duration::from_millis(250);

struct Clipboard {
    sender: Sender<event::ClipboardEvent>,
    _listener: Task<()>,
    _persistence: Task<()>,
}

impl Global for Clipboard {}

pub(crate) fn init(cx: &mut App) {
    if cx.has_global::<Clipboard>() {
        return;
    }

    cx.set_global(ClipboardHistory::default());
    cx.set_global(ui::SearchSession::default());

    let (sender, persistence) = persistence::start(cx);
    let listener_sender = sender.clone();

    let executor = cx.background_executor().clone();
    let mut reader = ClipboardReader::new();

    let listener = cx.spawn(async move |_cx| {
        loop {
            executor.timer(POLL_INTERVAL).await;

            let Some(event) = reader.poll() else {
                continue;
            };

            if listener_sender.send(event).await.is_err() {
                break;
            }
        }
    });

    cx.set_global(Clipboard {
        sender,
        _listener: listener,
        _persistence: persistence,
    });

    window::init(cx);
    hotkey::init(cx);
    crate::captures::tray::sync(cx);
}

fn send(event: event::ClipboardEvent, cx: &mut App) -> Result<(), String> {
    cx.global::<Clipboard>()
        .sender
        .try_send(event)
        .map_err(|_| {
            crate::telemetry::error("clipboard.queue", "queue_unavailable");
            "O histórico está ocupado ou indisponível. Tente novamente.".to_owned()
        })
}
