use gpui::{
    App, Application, Bounds, Context, KeyBinding, Menu, MenuItem, ObjectFit, StyledImage, Window,
    WindowBounds, WindowOptions, actions, div, img, point, prelude::*, px, size,
};

use crate::state::{RouteEnum, ThemeEnum, ThemeState, use_theme};
use crate::theme::RgbExt;

mod about;
mod assets;
mod components;
mod header;
mod screens;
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

        let background = match ThemeState::current() {
            ThemeEnum::Light => "background/light.svg",
            ThemeEnum::Dark => "background/dark.svg",
        };
        let content = div()
            .relative()
            .flex_1()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(
                img(background)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Fill),
            )
            .child(match self.route {
                RouteEnum::Home => screens::home_screen(),
                RouteEnum::Settings => screens::settings_screen(),
            });

        let main = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(header::header_component(self.route))
            .child(content);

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

actions!(orbita, [Quit, Hide, About]);

fn main() {
    Application::new()
        .with_assets(assets::AppAssets)
        .run(|cx: &mut App| {
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.on_action(|_: &Hide, cx| cx.hide());

            cx.on_action(|_: &About, cx| about::open(cx));

            cx.bind_keys([
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("cmd-h", Hide, None),
            ]);

            cx.set_menus(vec![Menu {
                name: "Órbita".into(),
                items: vec![
                    MenuItem::action("Ocultar Órbita", Hide),
                    MenuItem::separator(),
                    #[cfg(target_os = "macos")]
                    MenuItem::action("Sobre o Órbita", About),
                    MenuItem::action("Sair do Órbita", Quit),
                ],
            }]);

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
            cx.activate(true);
        });
}
