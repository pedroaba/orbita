use gpui::{
    Context, Div, ParentElement, Styled,
    component::{
        Disableable, Selectable, Sizable,
        button::{Button, ButtonVariants},
    },
    px,
};

use super::{Editor, Zoom};
use crate::{
    captures::document::Tool,
    components::{IconName, TextRole, icon, row, text},
    state::use_theme,
    theme::{BAR_HEIGHT, CONTROL_RADIUS, RgbExt, spacing},
};

impl Editor {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let ready = !self.busy && !self.confirming;
        row()
            .h(BAR_HEIGHT)
            .flex_none()
            .items_center()
            .justify_between()
            .pl(if cfg!(target_os = "macos") {
                px(94.)
            } else {
                spacing::S4
            })
            .pr(spacing::S4)
            .border_b_1()
            .border_color(theme.border.rgb())
            .child(
                row()
                    .items_center()
                    .gap_2()
                    .child(icon(IconName::Screenshot).text_color(theme.foreground.rgb()))
                    .child(text(TextRole::Label, "Editar captura")),
            )
            .child(
                row()
                    .items_center()
                    .gap_2()
                    .child(button("Copiar PNG").outline().disabled(!ready).on_click(
                        cx.listener(|editor, _, window, cx| editor.export(false, window, cx)),
                    ))
                    .child(button("Salvar PNG…").primary().disabled(!ready).on_click(
                        cx.listener(|editor, _, window, cx| editor.export(true, window, cx)),
                    )),
            )
    }

    pub(super) fn toolbar(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let ready = !self.busy && !self.confirming;
        let doc = &self.capture.document;
        self.annotation_controls(ready, cx)
            .flex_none()
            .px(spacing::S4)
            .py(spacing::S3)
            .border_b_1()
            .border_color(theme.border.rgb())
            .child(
                toolbar_group()
                    .gap_1()
                    .child(
                        button("Desfazer")
                            .ghost()
                            .disabled(!ready || !doc.can_undo())
                            .on_click(cx.listener(|editor, _, _, cx| editor.undo(cx))),
                    )
                    .child(
                        button("Refazer")
                            .ghost()
                            .disabled(!ready || !doc.can_redo())
                            .on_click(cx.listener(|editor, _, _, cx| editor.redo(cx))),
                    ),
            )
            .child(self.zoom_controls(cx))
    }

    fn annotation_controls(&self, ready: bool, cx: &mut Context<Self>) -> Div {
        let tools = [
            (Tool::Arrow, "Seta"),
            (Tool::Rectangle, "Retângulo"),
            (Tool::Freehand, "Livre"),
        ];
        row()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap_x(spacing::S3)
            .gap_y(spacing::S1)
            .child(
                toolbar_group()
                    .gap_1()
                    .children(tools.into_iter().map(|(tool, label)| {
                        button(label)
                            .ghost()
                            .selected(self.tool == tool)
                            .disabled(!ready)
                            .on_click(cx.listener(move |editor, _, _, cx| {
                                editor.tool = tool;
                                cx.notify();
                            }))
                    })),
            )
            .child(
                toolbar_group()
                    .items_center()
                    .gap_1()
                    .child(self.color_controls(cx))
                    .child(text(TextRole::Metadata, "Traço"))
                    .children(
                        [(2., "2"), (4., "4"), (8., "8"), (12., "12")]
                            .into_iter()
                            .map(|(width, label)| {
                                button(label)
                                    .ghost()
                                    .selected(self.style.width == width)
                                    .disabled(!ready)
                                    .on_click(cx.listener(move |editor, _, _, cx| {
                                        editor.style.width = width;
                                        cx.notify();
                                    }))
                            }),
                    ),
            )
    }

    fn zoom_controls(&self, cx: &mut Context<Self>) -> Div {
        toolbar_group()
            .gap_1()
            .child(
                button("Ajustar")
                    .ghost()
                    .selected(matches!(self.zoom, Zoom::Fit))
                    .on_click(cx.listener(|editor, _, _, cx| editor.set_zoom(Zoom::Fit, cx))),
            )
            .child(
                button("100%")
                    .ghost()
                    .selected(matches!(self.zoom, Zoom::Scale(1.)))
                    .on_click(cx.listener(|editor, _, _, cx| editor.set_zoom(Zoom::Scale(1.), cx))),
            )
            .child(
                button("−")
                    .ghost()
                    .accessibility_label("Diminuir zoom")
                    .on_click(cx.listener(|editor, _, _, cx| editor.zoom_by(0.8, cx))),
            )
            .child(
                button("+")
                    .ghost()
                    .accessibility_label("Aumentar zoom")
                    .on_click(cx.listener(|editor, _, _, cx| editor.zoom_by(1.25, cx))),
            )
    }
}

fn toolbar_group() -> Div {
    let theme = use_theme();
    row()
        .items_center()
        .p(spacing::S0_5)
        .rounded(CONTROL_RADIUS)
        .border_1()
        .border_color(theme.border.rgb())
        .bg(theme.card.rgb())
}

pub(super) fn button(label: &'static str) -> Button {
    Button::new(label)
        .label(label)
        .small()
        .rounded(CONTROL_RADIUS)
        .tab_index(0)
}
