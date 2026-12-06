use gpui_kit::{
    App, Context, Div, FontWeight, ParentElement, Styled,
    component::{
        Disableable, Icon, Selectable,
        button::{Button, ButtonCustomVariant, ButtonVariants},
    },
    px,
};

use super::{Editor, Zoom};
use crate::{
    captures::document::Tool,
    components::{IconName, TextRole, icon, row, text, toolbar_button, toolbar_group},
    state::use_theme,
    theme::{RgbExt, spacing},
};

impl Editor {
    pub(super) fn header(&self, cx: &mut Context<Self>) -> Div {
        let theme = use_theme();
        let ready = !self.busy && !self.confirming;
        row()
            .h(px(56.))
            .flex_none()
            .items_center()
            .justify_between()
            .pl(if cfg!(target_os = "macos") {
                px(108.)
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
                    .child(text(TextRole::Label, "Editar captura").text_size(px(16.))),
            )
            .child(
                row()
                    .items_center()
                    .gap_2()
                    .child(
                        editor_button("Copiar PNG", "Copiar PNG")
                            .icon(Icon::default().path("copy.svg"))
                            .outline()
                            .disabled(!ready)
                            .on_click(cx.listener(|editor, _, window, cx| {
                                editor.export(false, window, cx)
                            })),
                    )
                    .child(
                        editor_button("Salvar PNG…", "Salvar PNG…")
                            .icon(Icon::default().path("arrow_download.svg"))
                            .primary()
                            .disabled(!ready)
                            .on_click(
                                cx.listener(|editor, _, window, cx| {
                                    editor.export(true, window, cx)
                                }),
                            ),
                    ),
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
                editor_group()
                    .gap_1()
                    .child(
                        editor_button("Desfazer", "Desfazer")
                            .icon(Icon::default().path("arrow_undo.svg"))
                            .custom(selection_style(cx))
                            .disabled(!ready || !doc.can_undo())
                            .on_click(cx.listener(|editor, _, _, cx| editor.undo(cx))),
                    )
                    .child(
                        editor_button("Refazer", "Refazer")
                            .icon(Icon::default().path("arrow_redo.svg"))
                            .custom(selection_style(cx))
                            .disabled(!ready || !doc.can_redo())
                            .on_click(cx.listener(|editor, _, _, cx| editor.redo(cx))),
                    ),
            )
            .child(self.zoom_controls(cx))
    }

    fn annotation_controls(&self, ready: bool, cx: &mut Context<Self>) -> Div {
        let tools = [
            (Tool::Arrow, "Seta", "cursor.svg"),
            (Tool::Rectangle, "Retângulo", "rectangle_landscape.svg"),
            (Tool::Freehand, "Livre", "pen.svg"),
        ];
        row()
            .items_center()
            .justify_between()
            .flex_wrap()
            .gap_x(spacing::S3)
            .gap_y(spacing::S1)
            .child(
                editor_group()
                    .gap_1()
                    .children(tools.into_iter().map(|(tool, label, path)| {
                        editor_button(label, label)
                            .icon(Icon::default().path(path))
                            .custom(selection_style(cx))
                            .selected(self.tool == tool)
                            .toggled(self.tool == tool)
                            .disabled(!ready)
                            .on_click(cx.listener(move |editor, _, _, cx| {
                                editor.tool = tool;
                                cx.notify();
                            }))
                    })),
            )
            .child(
                editor_group()
                    .items_center()
                    .gap_1()
                    .child(self.color_controls(cx))
                    .child(separator())
                    .child(text(TextRole::Body, "Traço"))
                    .children(
                        [(2., "2"), (4., "4"), (8., "8"), (12., "12")]
                            .into_iter()
                            .map(|(width, label)| {
                                editor_button(label, label)
                                    .custom(selection_style(cx))
                                    .selected(self.style.width == width)
                                    .toggled(self.style.width == width)
                                    .accessibility_label(format!(
                                        "Espessura do traço: {label} pixels"
                                    ))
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
        editor_group()
            .gap_1()
            .child(
                editor_button("Ajustar", "Ajustar")
                    .custom(selection_style(cx))
                    .selected(matches!(self.zoom, Zoom::Fit))
                    .on_click(cx.listener(|editor, _, _, cx| editor.set_zoom(Zoom::Fit, cx))),
            )
            .child(
                editor_button("100%", "100%")
                    .custom(selection_style(cx))
                    .selected(matches!(self.zoom, Zoom::Scale(1.)))
                    .on_click(cx.listener(|editor, _, _, cx| editor.set_zoom(Zoom::Scale(1.), cx))),
            )
            .child(separator())
            .child(
                editor_button("−", "")
                    .icon(Icon::default().path("subtract.svg"))
                    .custom(selection_style(cx))
                    .accessibility_label("Diminuir zoom")
                    .on_click(cx.listener(|editor, _, _, cx| editor.zoom_by(0.8, cx))),
            )
            .child(separator())
            .child(
                editor_button("+", "")
                    .icon(Icon::default().path("add.svg"))
                    .custom(selection_style(cx))
                    .accessibility_label("Aumentar zoom")
                    .on_click(cx.listener(|editor, _, _, cx| editor.zoom_by(1.25, cx))),
            )
    }
}

/// Keep each control family together when the toolbar wraps in a small window.
fn editor_group() -> Div {
    toolbar_group().flex_none().rounded(px(8.))
}

fn separator() -> gpui_kit::component::separator::Separator {
    gpui_kit::component::separator::Separator::vertical()
        .w(px(1.))
        .h(px(20.))
        .mx(spacing::S1)
        .flex_none()
        .color(use_theme().input_border.rgb())
}

pub(super) fn editor_button(id: &'static str, label: &'static str) -> Button {
    toolbar_button(id, label)
        .h(px(32.))
        .text_size(px(16.))
        .font_weight(FontWeight::NORMAL)
}

fn selection_style(cx: &App) -> ButtonCustomVariant {
    let theme = use_theme();
    ButtonCustomVariant::new(cx)
        .foreground(theme.foreground.rgb().into())
        .hover(theme.hover.rgb().into())
        .active(theme.input_border.rgb().into())
}
