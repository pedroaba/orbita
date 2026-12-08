mod macos;
mod settings;

use global_hotkey::{GlobalHotKeyEvent, HotKeyState, hotkey::HotKey};
use gpui_kit::{AnyWindowHandle, App, Global};

use crate::captures::{self, CaptureMode, preferences};

use macos::{Registration, canonical, validate_pair};
pub(crate) use settings::open_settings;

const FILE_NAME: &str = "rsx-shortcuts";
const MODES: [CaptureMode; 2] = [CaptureMode::Screen, CaptureMode::Region];

#[derive(Default)]
struct Shortcuts {
    configured: Option<[HotKey; 2]>,
    registration: Option<Registration>,
    error: Option<String>,
    window: Option<AnyWindowHandle>,
    recording: bool,
}
impl Global for Shortcuts {}

pub(crate) fn init(cx: &mut App) {
    let (configured, error) = match preferences::read(FILE_NAME) {
        Ok(content) if content.is_empty() => (None, None),
        Ok(content) => match content.lines().collect::<Vec<_>>().as_slice() {
            [screen, region] => match validate_pair(screen, region) {
                Ok(pair) => (Some(pair), None),
                Err(error) => (None, Some(error)),
            },
            _ => (
                None,
                Some("A configuração de atalhos do RSX é inválida.".into()),
            ),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (None, None),
        Err(error) => (
            None,
            Some(format!("Não foi possível ler os atalhos: {error}")),
        ),
    };
    cx.set_global(Shortcuts {
        configured,
        error,
        ..Default::default()
    });
    set_enabled(captures::enabled(cx), cx);
    cx.on_window_closed(|cx, id| {
        if cx
            .global::<Shortcuts>()
            .window
            .is_some_and(|window| window.window_id() == id)
        {
            cx.global_mut::<Shortcuts>().window = None;
            set_recording(false, cx);
        }
    })
    .detach();

    let (sender, receiver) = async_channel::bounded(4);
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            let _ = sender.try_send(event.id);
        }
    }));
    cx.spawn(async move |cx| {
        while let Ok(id) = receiver.recv().await {
            cx.update(|cx| {
                if crate::clipboard::handle_hotkey(id, cx) {
                    return;
                }

                let active = cx
                    .global::<Shortcuts>()
                    .registration
                    .as_ref()
                    .and_then(Registration::active);
                if let Some(mode) = active
                    .and_then(|active| active.iter().position(|key| key.id() == id))
                    .map(|index| MODES[index])
                {
                    captures::start_capture(mode, cx);
                }
            });
        }
    })
    .detach();
}

pub(crate) fn set_enabled(enabled: bool, cx: &mut App) {
    let state = cx.global_mut::<Shortcuts>();
    if !enabled || state.recording {
        state.registration = None;
    } else if let Some(pair) = state.configured {
        match register(pair) {
            Ok(registration) => {
                state.registration = Some(registration);
                state.error = None;
            }
            Err(error) => state.error = Some(error),
        }
    }
}

pub(crate) fn set_recording(recording: bool, cx: &mut App) {
    if cx.global::<Shortcuts>().recording != recording {
        cx.global_mut::<Shortcuts>().recording = recording;
        set_enabled(captures::enabled(cx), cx);
    }
}

fn configure(text: Option<[&str; 2]>, cx: &mut App) -> Result<(), String> {
    let next = text
        .map(|[screen, region]| validate_pair(screen.trim(), region.trim()))
        .transpose()?;
    let enabled = captures::enabled(cx);
    let state = cx.global_mut::<Shortcuts>();
    let previous = state.configured;
    if let Some(next) = next.filter(|_| enabled) {
        if let Some(registration) = &mut state.registration {
            let result = registration.apply(next);
            if registration.active().is_none() {
                state.registration = None;
            }
            result?;
        } else {
            state.registration = Some(register(next)?);
        }
    }
    let contents = next
        .map(|pair| pair.map(canonical).join("\n"))
        .unwrap_or_default();
    if let Err(error) = preferences::write(FILE_NAME, &contents) {
        if let (Some(previous), Some(registration)) = (previous, &mut state.registration) {
            if registration.apply(previous).is_err() {
                state.registration = None;
                state.error = Some("Não foi possível restaurar os atalhos anteriores. Aplique a configuração novamente.".into());
            }
        } else {
            state.registration = None;
        }
        return Err(format!("Não foi possível salvar os atalhos: {error}"));
    }
    if next.is_none() || !enabled {
        state.registration = None;
    }
    state.configured = next;
    state.error = None;
    Ok(())
}

fn register(pair: [HotKey; 2]) -> Result<Registration, String> {
    let mut registration = Registration::new()?;
    registration.apply(pair)?;
    Ok(registration)
}

/// The ClipX editor validates against Spix even while recording pauses registration.
pub(crate) fn validate_external_hotkey(key: HotKey, cx: &App) -> Result<(), String> {
    if cx
        .global::<Shortcuts>()
        .configured
        .is_some_and(|pair| pair.contains(&key))
    {
        return Err("Essa combinação já está associada ao Spix.".into());
    }
    if macos::system_conflict(key)? {
        return Err("Essa combinação está ativa nos Ajustes de Teclado do macOS.".into());
    }
    Ok(())
}
