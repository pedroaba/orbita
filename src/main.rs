use gpui::{
    App, Application, Bounds, Context, Window, WindowBounds, WindowOptions, div, point, prelude::*,
    px, size,
};

use crate::state::{RouteEnum, use_theme};
use crate::theme::RgbExt;

mod assets;
mod components;
mod header;
mod sidebar;
mod state;
mod theme;

#[derive(Default)]
struct Orbita {
    route: RouteEnum,
}

impl Orbita {
    fn set_route(&mut self, route: RouteEnum) -> bool {
        if self.route == route {
            return false;
        }

        self.route = route;
        true
    }
}

impl Render for Orbita {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();
        let on_navigate = cx.listener(|orbita, &route, _window, cx| {
            if orbita.set_route(route) {
                cx.notify();
            }
        });

        let main = div()
            .flex_1()
            .flex()
            .flex_col()
            .child(header::header_component(self.route))
            .child(div().flex_1());

        div()
            .size_full()
            .flex()
            .bg(theme.background.rgb())
            .text_color(theme.foreground.rgb())
            .text_size(theme::BODY_SIZE)
            .child(sidebar::sidebar_component(self.route, on_navigate))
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

                cx.new(|_| Orbita::default())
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
