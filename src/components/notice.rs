use gpui_kit::{App, Context, SharedString, Window, component::button::ButtonVariants, prelude::*};

use super::{TextRole, button, column, prepare_window, text, window_frame, window_options};
use crate::theme::spacing;

/// A generic app notice, with custom chrome and a scrollable message.
pub(crate) fn show_notice(
    title: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    cx: &mut App,
) -> gpui_kit::Result<()> {
    let title = title.into();
    let detail = detail.into();
    let options = window_options(&title, 500., 338., cx);
    gpui_kit::open_window(options, cx, |window, cx| {
        prepare_window(&title, window);
        cx.new(|_| Notice { title, detail })
    })?;
    Ok(())
}

struct Notice {
    title: SharedString,
    detail: SharedString,
}

impl Render for Notice {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        window_frame(
            column()
                .p(spacing::S5)
                .gap_3()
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
                    button("close-notice")
                        .primary()
                        .label("Fechar")
                        .on_click(|_, window, _| window.remove_window()),
                ),
        )
    }
}
