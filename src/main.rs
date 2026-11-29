use gpui::{
    App, Application, Bounds, Context, Window, WindowBounds, WindowOptions, div, point, prelude::*,
    px, size,
};

use crate::state::use_theme;
use crate::theme::RgbExt;

mod assets;
mod components;
mod sidebar;
mod theme;

mod state;

struct Orbita;

impl Render for Orbita {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();

        let header = div()
            .h(theme::BAR_HEIGHT)
            .flex_none()
            .flex()
            .items_center()
            .pl(theme::toolbar_tokens::PADDING_LEFT)
            .border_b_1()
            .border_color(theme.border.rgb())
            .child("Início");

        let main = div()
            .flex_1()
            .flex()
            .flex_col()
            .child(header)
            .child(div().flex_1());

        div()
            .size_full()
            .flex()
            .bg(theme.background.rgb())
            .text_color(theme.foreground.rgb())
            .text_size(theme::BODY_SIZE)
            .child(sidebar::sidebar_component())
            .child(main)
    }
}

#[cfg(target_os = "macos")]
fn hide_zoom_button(window: &Window) {
    use objc2_app_kit::{NSView, NSWindowButton};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };

    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return;
    };

    // O handle do GPUI aponta para uma NSView válida durante esta chamada.
    let view = unsafe { appkit.ns_view.cast::<NSView>().as_ref() };
    if let Some(native_window) = view.window() {
        native_window.setHasShadow(true);

        if let Some(button) = native_window.standardWindowButton(NSWindowButton::ZoomButton) {
            button.setHidden(true);
        }
    }
}

fn main() {
    Application::new()
        .with_assets(assets::AppAssets)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1080.0), px(540.0)), cx);

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                is_resizable: false,
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Órbita".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(18.0), px(18.0))),
                }),
                ..Default::default()
            };

            cx.open_window(options, |window, cx| {
                #[cfg(target_os = "macos")]
                hide_zoom_button(window);

                cx.new(|_| Orbita)
            })
            .expect("Não foi possível abrir a janela do Órbita");

            // register events
            // #[warn(unused_must_use)]
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            cx.activate(true);
        });
}
