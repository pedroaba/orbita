use gpui_kit::{
    App, Bounds, Div, Window, WindowBounds, WindowOptions, point, prelude::*, px, size,
};

use super::column;
use crate::{
    state::{ThemeState, use_theme},
    theme::{BAR_HEIGHT, RgbExt},
};

/// Match the existing RSX editor: native controls over the application's background.
fn transparent_window_options(title: &str) -> WindowOptions {
    WindowOptions {
        titlebar: Some(gpui_kit::TitlebarOptions {
            title: Some(title.to_owned().into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(18.), px(18.))),
        }),
        ..Default::default()
    }
}

pub(crate) fn window_options(title: &str, width: f32, height: f32, cx: &mut App) -> WindowOptions {
    #[cfg(target_os = "macos")]
    cx.set_activation_policy(gpui_kit::ActivationPolicy::Regular);
    cx.activate(true);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(width), px(height)),
            cx,
        ))),
        ..transparent_window_options(title)
    }
}

pub(crate) fn prepare_window(title: &str, window: &mut Window) {
    window.set_window_title(title);
    ThemeState::observe(window);
}

/// Paint behind native controls and reserve their existing space, without
/// adding a separate visual titlebar or duplicating the content's heading.
pub(crate) fn window_frame(content: impl IntoElement + Styled) -> Div {
    column()
        .size_full()
        .min_h_0()
        .pt(BAR_HEIGHT)
        .bg(use_theme().background.rgb())
        .child(content.flex_1().min_h_0())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auxiliary_windows_match_the_existing_editor_titlebar() {
        let options = transparent_window_options("Aviso");
        let titlebar = options.titlebar.expect("native window controls");
        assert_eq!(titlebar.title.as_deref(), Some("Aviso"));
        assert!(titlebar.appears_transparent);
        assert_eq!(
            titlebar.traffic_light_position,
            Some(point(px(18.), px(18.)))
        );
        assert!(!options.app_owns_titlebar_drag);
        assert!(options.is_resizable);
        assert!(options.is_minimizable);
    }
}
