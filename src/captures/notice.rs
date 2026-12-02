use gpui::{
    App, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions,
    component::button::{Button, ButtonVariants},
    prelude::*,
    px, size,
};

use crate::{
    components::{TextRole, column, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};

pub(super) fn show(title: &str, detail: &str, cx: &mut App) {
    let title = SharedString::from(title.to_owned());
    let detail = SharedString::from(detail.to_owned());
    let options = options(&title, 500., 290., cx);
    let result = gpui::open_window(options, cx, |_, cx| cx.new(|_| Notice { title, detail }));
    if let Err(error) = result {
        eprintln!("Não foi possível abrir o aviso do RSX: {error}");
        super::update_activation_policy(cx);
    }
}

pub(super) fn options(title: &str, width: f32, height: f32, cx: &mut App) -> WindowOptions {
    cx.set_activation_policy(gpui::ActivationPolicy::Regular);
    cx.activate(true);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(width), px(height)),
            cx,
        ))),
        titlebar: Some(gpui::TitlebarOptions {
            title: Some(title.to_owned().into()),
            ..Default::default()
        }),
        ..Default::default()
    }
}

struct Notice {
    title: SharedString,
    detail: SharedString,
}

impl Render for Notice {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        column()
            .size_full()
            .p(spacing::S5)
            .gap_3()
            .bg(use_theme().background.rgb())
            .child(text(TextRole::SectionTitle, self.title.clone()))
            .child(
                column()
                    .id("notice-detail")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(text(TextRole::Body, self.detail.clone())),
            )
            .child(
                Button::new("close-notice")
                    .primary()
                    .label("Fechar")
                    .tab_index(0)
                    .on_click(|_, window, _| window.remove_window()),
            )
    }
}
