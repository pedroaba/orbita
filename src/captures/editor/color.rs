mod panel;
mod picker;

use gpui::{
    Anchor, Context, Div, ParentElement, Styled, Window,
    component::{button::ButtonVariants, popover::Popover},
    div, px,
};

use super::Editor;
use crate::{
    components::{TextRole, row, text, toolbar_button},
    state::use_theme,
    theme::{RgbExt, spacing},
};
pub(super) use picker::{ColorEvent, Picker};

impl Editor {
    pub(super) fn color_controls(&self, cx: &mut Context<Self>) -> Div {
        let picker = self.color_picker.clone();
        let theme = use_theme();
        row()
            .items_center()
            .gap_1()
            .child(text(TextRole::Metadata, "Cor"))
            .child(
                Popover::new("rsx-color-picker")
                    .anchor(Anchor::TopLeft)
                    .open(self.color_open)
                    .on_open_change(cx.listener(|editor, &open, _, cx| {
                        editor.color_open = open;
                        cx.notify();
                    }))
                    .trigger(
                        toolbar_button("stroke-color", "Cor do traço")
                            .ghost()
                            .label("")
                            .accessibility_label("Cor do traço")
                            .child(
                                div()
                                    .size(px(16.))
                                    .rounded(spacing::S1)
                                    .border_1()
                                    .border_color(theme.input_border.rgb())
                                    .bg(to_color(self.style.color)),
                            ),
                    )
                    .content(move |_, _, _| picker.clone()),
            )
    }
}

pub(super) fn to_color(rgba: [f64; 4]) -> gpui::Rgba {
    let [r, g, b, a] = rgba.map(|channel| channel as f32);
    gpui::Rgba { r, g, b, a }
}

pub(super) fn sample(
    #[allow(unused_variables)] picker: gpui::WeakEntity<Picker>,
    #[allow(unused_variables)] window: &mut Window,
    #[allow(unused_variables)] cx: &mut Context<Picker>,
) {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSColor, NSColorSampler, NSColorSpace};
        let window = window.to_async(cx);
        let handler = block2::RcBlock::new(move |color: *mut NSColor| {
            // AppKit passes a borrowed color or null on cancellation.
            let rgb = unsafe { color.as_ref() }
                .and_then(|color| color.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace()))
                .map(|color| {
                    [
                        color.redComponent(),
                        color.greenComponent(),
                        color.blueComponent(),
                    ]
                });
            let picker = picker.clone();
            window
                .spawn(async move |cx| {
                    let _ = cx.update(|window, cx| {
                        let _ = picker.update(cx, |state, cx| {
                            if let Some([r, g, b]) = rgb {
                                state.apply([r, g, b, state.rgba[3]], window, cx);
                            }
                            cx.emit(ColorEvent::Open(true));
                        });
                    });
                })
                .detach();
        });
        // AppKit copies this callback and calls it on the main thread.
        unsafe { NSColorSampler::new().showSamplerWithSelectionHandler(&handler) };
    }
}
