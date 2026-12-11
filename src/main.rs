use gpui_kit::{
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
mod clipx_shortcuts;
mod components;
mod drives;
mod header;
mod kit_theme;
mod login_startup;
mod preferences;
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
    _settings_keys: gpui_kit::Subscription,
}

#[derive(Clone)]
struct OrbitaWindow {
    handle: gpui_kit::AnyWindowHandle,
    view: gpui_kit::Entity<Orbita>,
}
impl gpui_kit::Global for OrbitaWindow {}

impl Orbita {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(window, |orbita, window, cx| {
            if window.is_window_active() {
                captures::refresh_permission(cx);
                if orbita.route == RouteEnum::Settings {
                    orbita.settings.refresh_login_startup();
                    cx.notify();
                }
            } else {
                orbita.settings.cancel_shortcut_recording(cx);
                cx.notify();
            }
        })
        .detach();
        #[cfg(target_os = "macos")]
        cx.observe_global::<clipboard::ClipboardHistory>(|orbita, cx| {
            if orbita.route == RouteEnum::Settings
                && orbita.settings.section == screens::SettingsSection::ClipX
            {
                cx.notify();
            }
        })
        .detach();
        let window_id = window.window_handle();
        let entity = cx.entity().downgrade();
        let settings_keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() == window_id
                && entity
                    .update(cx, |orbita, cx| {
                        let handled = orbita
                            .settings
                            .record_settings_shortcut(&event.keystroke, cx);
                        if handled {
                            cx.notify();
                        }
                        handled
                    })
                    .unwrap_or(false)
            {
                cx.stop_propagation();
            }
        });
        let entity = cx.entity().downgrade();
        window.on_window_should_close(cx, move |_, cx| {
            let _ = entity.update(cx, |orbita, cx| {
                orbita.settings.cancel_shortcut_recording(cx)
            });
            true
        });
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            route: RouteEnum::default(),
            focus,
            settings: SettingsState::new(cx),
            _settings_keys: settings_keys,
        }
    }

    fn set_route(&mut self, route: RouteEnum) -> bool {
        if self.route == route {
            return false;
        }

        self.route = route;
        if route == RouteEnum::Settings {
            self.settings.enter();
        }
        true
    }
}

impl Render for Orbita {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.settings.sync_theme();
        let theme = use_theme();
        let on_navigate = cx.listener(|orbita, &route, _, cx| {
            orbita.settings.cancel_shortcut_recording(cx);
            if orbita.set_route(route) {
                cx.notify();
            }
        });
        let on_settings = cx.listener(|orbita, &action, _, cx| {
            orbita.settings.handle(action, cx);
            cx.notify();
        });

        let on_application_change = cx.listener(|orbita, &(index, enabled), _, cx| {
            orbita.settings.set_application_enabled(index, enabled, cx);
            cx.notify();
        });

        let background = match ThemeState::current() {
            ThemeEnum::Light => "background/light.svg",
            ThemeEnum::Dark => "background/dark.svg",
        };

        let content = column()
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .child(
                img(background)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Fill),
            )
            .child(match self.route {
                RouteEnum::Home => screens::home_screen(self.settings.captures_enabled(), cx),
                RouteEnum::Apps => {
                    screens::apps_screen(&self.settings, move |index, enabled, window, cx| {
                        on_application_change(&(index, enabled), window, cx);
                    })
                }
                RouteEnum::Settings => screens::settings_screen(
                    &self.settings,
                    move |action, window, cx| on_settings(&action, window, cx),
                    cx,
                ),
            });

        let main = column()
            .flex_1()
            .min_w_0()
            .child(header::header_component(
                self.route,
                (self.route == RouteEnum::Settings).then_some(self.settings.section.label()),
            ))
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
                (self.route == RouteEnum::Settings).then_some(self.settings.section),
                cx.listener(|orbita, &section, _, cx| {
                    orbita
                        .settings
                        .handle(screens::SettingsAction::Section(section), cx);
                    cx.notify();
                }),
            ))
            .child(main)
    }
}

#[cfg(target_os = "macos")]
fn configure_native_window(window: &Window) {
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
            button.setHidden(false);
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
    let app = gpui_kit::application().with_assets(assets::AppAssets);

    #[cfg(target_os = "macos")]
    if !demo {
        app.on_reopen(open_orbita);
    }
    app.run(move |cx: &mut App| {
        gpui_kit::init(cx);
        ThemeState::init(cx);

        kit_theme::init(cx);
        preferences::Preferences::init(cx);
        clipx_shortcuts::ClipXShortcuts::init(cx);
        drives::init(cx);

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
                MenuItem::action("Abrir DriX", drives::OpenDrives),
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
    cx.set_activation_policy(gpui_kit::ActivationPolicy::Regular);
    if let Some(main) = cx.try_global::<OrbitaWindow>().cloned()
        && main
            .handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        cx.activate(true);
        return;
    }

    let window_size = size(px(1080.0), px(540.0));
    let bounds = Bounds::centered(None, window_size, cx);

    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        is_resizable: true,
        window_min_size: Some(window_size),
        titlebar: Some(gpui_kit::TitlebarOptions {
            title: Some("Órbita".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(18.0), px(18.0))),
        }),
        ..Default::default()
    };

    let (handle, view) = gpui_kit::open_window(options, cx, |window, cx| {
        ThemeState::observe(window);
        #[cfg(target_os = "macos")]
        configure_native_window(window);

        cx.new(|cx| Orbita::new(window, cx))
    })
    .expect("Não foi possível abrir a janela do Órbita");
    cx.set_global(OrbitaWindow { handle, view });
    cx.activate(true);
}

#[cfg(target_os = "macos")]
fn open_spix_settings(cx: &mut App) {
    open_settings_section(screens::SettingsSection::Spix, cx);
}

#[cfg(target_os = "macos")]
fn open_settings_section(section: screens::SettingsSection, cx: &mut App) {
    open_orbita(cx);
    if let Some(main) = cx.try_global::<OrbitaWindow>().cloned() {
        let _ = main.handle.update(cx, |_, window, cx| {
            main.view.update(cx, |orbita, cx| {
                orbita.settings.cancel_shortcut_recording(cx);
                orbita.set_route(RouteEnum::Settings);
                orbita
                    .settings
                    .handle(screens::SettingsAction::Section(section), cx);
                cx.notify();
            });
            window.activate_window();
        });
    }
}
