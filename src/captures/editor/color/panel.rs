use gpui::{
    ClipboardItem, Context, Window,
    component::{
        Selectable, Sizable,
        button::{Button, ButtonVariants},
        input::Input,
        slider::Slider,
    },
    div,
    prelude::*,
    px,
};

use super::{
    picker::{ColorEvent, Mode, Picker},
    to_color,
};
use crate::{
    captures::color_math,
    components::{TextRole, column, grid, row, text},
    state::use_theme,
    theme::{RgbExt, spacing},
};

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();
        let feedback = self.errors.iter().flatten().next().cloned();
        let colors = self.palette.colors();
        column()
            .w(px(335.))
            .gap_2()
            .p(spacing::S1)
            .child(
                div()
                    .h(px(36.))
                    .bg(to_color(self.rgba))
                    .rounded(spacing::S1)
                    .border_1()
                    .border_color(theme.border.rgb()),
            )
            .child(
                row()
                    .items_center()
                    .gap_1()
                    .child(Input::new(&self.hex).small().w(px(104.)))
                    .child(
                        Button::new("copy-color-hex")
                            .label("Copiar HEX")
                            .ghost()
                            .small()
                            .tab_index(0)
                            .on_click(cx.listener(|picker, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(format!(
                                    "#{}",
                                    color_math::hex(picker.rgba, false)
                                )));
                                picker.message = Some("HEX copiado.".into());
                                cx.notify();
                            })),
                    )
                    .when(cfg!(target_os = "macos"), |row| {
                        row.child(
                            Button::new("sample-color")
                                .label("Conta-gotas")
                                .ghost()
                                .small()
                                .tab_index(0)
                                .on_click(cx.listener(|_, _, window, cx| {
                                    cx.emit(ColorEvent::Open(false));
                                    super::sample(cx.entity().downgrade(), window, cx);
                                })),
                        )
                    }),
            )
            .child(
                row()
                    .gap_1()
                    .children([(Mode::Hsb, "HSB"), (Mode::Rgb, "RGB")].into_iter().map(
                        |(mode, label)| {
                            Button::new(label)
                                .label(label)
                                .secondary()
                                .small()
                                .selected(mode == self.mode)
                                .tab_index(0)
                                .on_click(cx.listener(move |picker, _, window, cx| {
                                    picker.change_mode(mode, window, cx)
                                }))
                        },
                    )),
            )
            .children(self.labels().into_iter().enumerate().map(|(i, label)| {
                row()
                    .items_center()
                    .gap_2()
                    .child(text(TextRole::SmallLabel, label).w(px(72.)).flex_none())
                    .child(
                        Slider::new(&self.sliders[i])
                            .flex_1()
                            .accessibility_label(label),
                    )
                    .child(Input::new(&self.inputs[i]).small().w(px(54.)).flex_none())
            }))
            .children(
                feedback.map(|message| {
                    text(TextRole::SmallLabel, message).text_color(theme.error.rgb())
                }),
            )
            .child(
                row()
                    .justify_between()
                    .items_center()
                    .child(text(TextRole::Label, "Minha coleção"))
                    .child(
                        Button::new("add-color")
                            .ghost()
                            .small()
                            .label("+")
                            .tab_index(0)
                            .accessibility_label("Salvar cor na coleção")
                            .on_click(cx.listener(|picker, _, _, cx| {
                                picker.message =
                                    Some(match picker.palette.save_color(picker.rgba) {
                                        Ok(()) => "Cor salva na coleção.".into(),
                                        Err(error) => error,
                                    });
                                cx.notify();
                            })),
                    ),
            )
            .child(
                column()
                    .id("color-collection")
                    .h(px(26. * colors.len().div_ceil(5).clamp(1, 3) as f32))
                    .overflow_y_scroll()
                    .child(
                        grid(5)
                            .gap_1()
                            .children(colors.iter().copied().enumerate().map(|(index, color)| {
                                Button::new(("saved-color", index))
                                    .ghost()
                                    .small()
                                    .tab_index(0)
                                    .accessibility_label(format!(
                                        "Selecionar #{}",
                                        color_math::hex(color, true)
                                    ))
                                    .child(
                                        div()
                                            .size(px(16.))
                                            .rounded(spacing::S1)
                                            .bg(to_color(color))
                                            .border_1()
                                            .border_color(theme.input_border.rgb()),
                                    )
                                    .on_click(cx.listener(move |picker, _, window, cx| {
                                        picker.apply(color, window, cx)
                                    }))
                            })),
                    ),
            )
            .children(
                self.message
                    .clone()
                    .map(|message| text(TextRole::Metadata, message)),
            )
    }
}
