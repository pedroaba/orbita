extern crate gpui_kit as gpui;

use gpui::{
    App, Bounds, Context, FocusHandle, KeyBinding, Menu, MenuItem, ObjectFit, StyledImage, Window,
    WindowBounds, WindowOptions, actions, img, point, prelude::*, px, size,
};

use crate::components::{column, row};
use crate::screens::SettingsState;
use crate::state::{RouteEnum, ThemeEnum, ThemeState, use_theme};
use crate::theme::RgbExt;

mod about;
mod assets;
mod captures;
mod components;
mod header;
mod kit_theme;
mod login_startup;
mod screens;
mod sidebar;
mod state;
mod theme;

#[cfg(target_os = "macos")]
mod clipboard;

#[cfg(target_os = "macos")]
mod hotkeys;

#[cfg(target_os = "macos")]
mod shortcuts;

#[cfg(target_os = "macos")]
mod telemetry;

struct Orbita {
    route: RouteEnum,
    focus: FocusHandle,
    settings: SettingsState,
}

impl Orbita {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(window, |_, window, cx| {
            if window.is_window_active() {
                captures::refresh_permission(cx);
            }
        })
        .detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            route: RouteEnum::default(),
            focus,
            settings: SettingsState::new(cx),
        }
    }

    fn set_route(&mut self, route: RouteEnum) -> bool {
        if self.route == route {
            return false;
        }

        self.route = route;
        if route == RouteEnum::Settings {
            self.settings.refresh_login_startup();
        }
        true
    }
}

impl Render for Orbita {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();
        let on_navigate = cx.listener(|orbita, &route, _window, cx| {
            if orbita.set_route(route) {
                cx.notify();
            }
        });

        let on_application_change = cx.listener(|orbita, &(index, enabled), _, cx| {
            orbita.settings.set_application_enabled(index, enabled, cx);
            cx.notify();
        });

        let on_automatic_updates_change = cx.listener(|orbita, &enabled, _, cx| {
            orbita.settings.automatic_updates_enabled = enabled;
            cx.notify();
        });

        let on_login_startup_change = cx.listener(|orbita, &enabled, _, cx| {
            orbita.settings.set_login_startup(enabled);
            cx.notify();
        });

        let background = match ThemeState::current() {
            ThemeEnum::Light => "background/light.svg",
            ThemeEnum::Dark => "background/dark.svg",
        };

        let content = column()
            .relative()
            .flex_1()
            .overflow_hidden()
            .child(
                img(background)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Fill),
            )
            .child(match self.route {
                RouteEnum::Home => screens::home_screen(self.settings.captures_enabled()),
                RouteEnum::Apps => screens::apps_screen(
                    &self.settings,
                    window,
                    move |index, enabled, window, cx| {
                        on_application_change(&(index, enabled), window, cx);
                    },
                ),
                RouteEnum::Settings => screens::settings_screen(
                    &self.settings,
                    window,
                    move |index, enabled, window, cx| {
                        on_application_change(&(index, enabled), window, cx);
                    },
                    move |enabled, window, cx| on_automatic_updates_change(&enabled, window, cx),
                    move |enabled, window, cx| on_login_startup_change(&enabled, window, cx),
                ),
            });

        let main = column()
            .flex_1()
            .min_w_0()
            .child(header::header_component(self.route))
            .child(content);

        row()
            .id("orbita")
            .key_context("Orbita")
            .track_focus(&self.focus)
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .size_full()
            .bg(theme.background.rgb())
            .text_color(theme.foreground.rgb())
            .text_size(theme::BODY_SIZE)
            .child(sidebar::sidebar_component(
                self.route,
                window.scale_factor(),
                on_navigate,
            ))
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

actions!(orbita, [Quit, Hide, About, FocusNext, FocusPrevious]);

fn main() {
    #[cfg(target_os = "macos")]
    if let Some(result) = captures::run_diagnostic(&std::env::args_os().collect::<Vec<_>>()) {
        if let Err(error) = result {
            eprintln!("Diagnóstico do RSX: {error}");
            std::process::exit(1);
        }
        return;
    }

    #[cfg(target_os = "macos")]
    let _telemetry = telemetry::init()
        .inspect_err(|error| {
            eprintln!("Os logs locais do Órbita estão indisponíveis: {error}");
        })
        .ok();

    let demo = std::env::args().any(|arg| arg == "--rsx-demo");
    let app = gpui::application().with_assets(assets::AppAssets);

    #[cfg(target_os = "macos")]
    if !demo {
        app.on_reopen(open_orbita);
    }
    app.run(move |cx: &mut App| {
        gpui::init(cx);
        ThemeState::init(cx);
        kit_theme::init(cx);
        #[cfg(target_os = "macos")]
        telemetry::init_ui(cx);
        captures::init(cx, demo);
        #[cfg(target_os = "macos")]
        shortcuts::init(cx);
        cx.on_action(|_: &Quit, cx| captures::quit(cx));
        cx.on_action(|_: &Hide, cx| cx.hide());

        cx.on_action(|_: &About, cx| about::open(cx));
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-h", Hide, None),
            KeyBinding::new("tab", FocusNext, Some("Orbita")),
            KeyBinding::new("shift-tab", FocusPrevious, Some("Orbita")),
        ]);

        let app_menu = Menu {
            disabled: false,
            name: "Órbita".into(),
            items: vec![
                #[cfg(target_os = "macos")]
                MenuItem::action("Abrir ClipX", clipboard::OpenClipboard),
                #[cfg(target_os = "macos")]
                MenuItem::action("Ver logs do Órbita…", telemetry::OpenLogs),
                #[cfg(target_os = "macos")]
                MenuItem::separator(),
                MenuItem::action("Ocultar Órbita", Hide),
                MenuItem::separator(),
                #[cfg(target_os = "macos")]
                MenuItem::action("Sobre o Órbita", About),
                MenuItem::action("Sair do Órbita", Quit),
            ],
        };

        #[cfg(target_os = "macos")]
        let menus = if demo {
            vec![app_menu]
        } else {
            captures::menus::build(app_menu, cx)
        };

        #[cfg(target_os = "macos")]
        if !demo {
            clipboard::init(cx);
        }

        #[cfg(not(target_os = "macos"))]
        let menus = vec![app_menu];
        cx.set_menus(menus);

        if !demo {
            open_orbita(cx);
        }
        captures::finish_startup(demo, cx);
    });
}

fn open_orbita(cx: &mut App) {
    #[cfg(target_os = "macos")]
    cx.set_activation_policy(gpui::ActivationPolicy::Regular);
    if let Some(handle) = cx
        .windows()
        .iter()
        .find_map(|window| window.downcast::<Orbita>())
        && handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        cx.activate(true);
        return;
    }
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
        ThemeState::observe(window);
        #[cfg(target_os = "macos")]
        hide_zoom_button(window);

        cx.new(|cx| Orbita::new(window, cx))
    })
    .expect("Não foi possível abrir a janela do Órbita");
    cx.activate(true);
}
