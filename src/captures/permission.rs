use gpui::{
    AnyWindowHandle, App, Context, Global, Window,
    component::{
        Disableable,
        button::{Button, ButtonVariants},
    },
    prelude::*,
};

use super::{
    notice,
    permission_policy::{Decision, PermissionFlow},
    preferences,
};
use crate::{
    components::{TextRole, column, row, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};

const ORBITA_BUNDLE_ID: &str = "com.pedroaba.orbita";
const REQUESTED: &str = "rsx-permission-requested";
const SCREEN_SETTINGS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

pub(super) fn preflight() -> bool {
    // Core Graphics reports the current process authorization without prompting.
    unsafe { CGPreflightScreenCaptureAccess() }
}

pub(super) fn bundle_identifier() -> Option<String> {
    objc2_foundation::NSBundle::mainBundle()
        .bundleIdentifier()
        .map(|identifier| identifier.to_string())
}

fn packaged() -> bool {
    bundle_identifier().as_deref() == Some(ORBITA_BUNDLE_ID)
}

fn development_bundle() -> Option<std::path::PathBuf> {
    let executable = std::env::current_exe().ok()?;
    let package = executable.parent()?.parent()?.join("macos/Orbita.app");
    package.is_dir().then_some(package)
}

struct Permission {
    granted: bool,
    requested: bool,
    requesting: bool,
    flow: PermissionFlow,
    window: Option<AnyWindowHandle>,
}

impl Global for Permission {}

pub(super) fn init(cx: &mut App) {
    cx.set_global(Permission {
        granted: preflight(),
        requested: preferences::read(REQUESTED).is_ok_and(|value| value == "1"),
        requesting: false,
        flow: PermissionFlow::default(),
        window: None,
    });
}

pub(super) fn status(cx: &App) -> bool {
    cx.global::<Permission>().granted
}

pub(super) fn request_in_progress(cx: &App) -> bool {
    cx.global::<Permission>().requesting
}

pub(super) fn refresh(cx: &mut App) -> bool {
    let granted = preflight();
    let permission = cx.global_mut::<Permission>();
    if permission.granted != granted {
        tracing::info!(granted, "capture.permission_status");
    }
    permission.granted = granted;
    super::workflow::sync_activity(cx);
    granted
}

pub(super) fn authorize_capture(cx: &mut App, proceed: impl FnOnce(&mut App) + 'static) {
    let granted = refresh(cx);
    if !granted && !packaged() {
        show(cx);
        return;
    }
    let permission = cx.global_mut::<Permission>();
    match permission.flow.decide(granted, permission.requested, false) {
        Decision::Capture => proceed(cx),
        Decision::Request => request(cx, |granted, cx| {
            if granted {
                proceed(cx);
            } else {
                show(cx);
            }
        }),
        Decision::Explain => {
            tracing::warn!("capture.permission_blocked");
            show(cx);
        }
        Decision::Block => {}
    }
}

fn request(cx: &mut App, done: impl FnOnce(bool, &mut App) + 'static) {
    let permission = cx.global_mut::<Permission>();
    if permission.requesting {
        return;
    }
    tracing::info!("capture.permission_requested");
    permission.requested = true;
    permission.requesting = true;
    if let Err(error) = preferences::write(REQUESTED, "1") {
        eprintln!("Não foi possível guardar a solicitação de captura: {error}");
    }
    super::workflow::sync_activity(cx);
    cx.refresh_windows();

    cx.spawn(async move |cx| {
        // The OS may run a nested event loop. Do not hold GPUI's App borrow.
        unsafe { CGRequestScreenCaptureAccess() };
        cx.update(|cx| {
            cx.global_mut::<Permission>().requesting = false;
            let granted = refresh(cx);
            cx.refresh_windows();
            tracing::info!(granted, "capture.permission_request_finished");
            done(granted, cx);
        });
    })
    .detach();
}

pub(super) fn show(cx: &mut App) {
    refresh(cx);
    if let Some(handle) = cx.global::<Permission>().window
        && handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        cx.activate(true);
        cx.refresh_windows();
        return;
    }
    let options = notice::options("Permissão de captura", 550., 345., cx);
    match gpui::open_window(options, cx, |window, cx| {
        cx.new(|cx| {
            cx.observe_window_activation(window, |_, window, cx| {
                if window.is_window_active() {
                    refresh(cx);
                    cx.notify();
                }
            })
            .detach();
            PermissionView
        })
    }) {
        Ok((handle, _)) => cx.global_mut::<Permission>().window = Some(handle),
        Err(error) => notice::show(
            "Não foi possível verificar a permissão",
            &error.to_string(),
            cx,
        ),
    }
}

struct PermissionView;
impl Render for PermissionView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let granted = status(cx);
        let bundled = packaged();
        let requesting = request_in_progress(cx);
        column().size_full().p(spacing::S5).gap_3().bg(use_theme().background.rgb())
            .child(text(TextRole::SectionTitle, "Permissão de captura"))
            .child(text(TextRole::Label, if requesting { "Aguardando resposta do macOS…" } else if granted { "Captura autorizada" } else { "Captura bloqueada" }))
            .child(text(TextRole::Body, if granted {
                "O Órbita já tem acesso à tela. Inicie a captura pela barra de menus ou pelos atalhos."
            } else if bundled {
                "Autorize o Órbita em Ajustes do Sistema › Privacidade e Segurança › Gravação de Tela e Áudio do Sistema. Se solicitado, encerre e reabra o Órbita."
            } else {
                "Abra o pacote Orbita.app para que o macOS atribua a permissão ao Órbita. Esta execução foi iniciada como binário de desenvolvimento."
            }))
            .children((!bundled && !granted).then(development_bundle).flatten().map(|path| {
                Button::new("reveal-orbita-bundle").secondary().tab_index(0)
                    .label("Mostrar Orbita.app no Finder")
                    .on_click(move |_, _, cx| cx.reveal_path(&path))
            }))
            .child(row().flex_wrap().gap_2().mt_auto()
                .child(Button::new("permission-settings").primary().label("Abrir Ajustes").tab_index(0)
                    .on_click(|_, _, cx| cx.open_url(SCREEN_SETTINGS)))
                .child(Button::new("permission-request").secondary().label("Solicitar acesso").tab_index(0)
                    .disabled(!bundled || granted || requesting).on_click(|_, _, cx| request(cx, |_, _| {})))
                .child(Button::new("permission-refresh").ghost().label("Verificar novamente").tab_index(0)
                    .disabled(requesting).on_click(|_, _, cx| { refresh(cx); cx.refresh_windows(); }))
                .child(Button::new("permission-close").ghost().label("Fechar").tab_index(0)
                    .on_click(|_, window, _| window.remove_window())))
    }
}
