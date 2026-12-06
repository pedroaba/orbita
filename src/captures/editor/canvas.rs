use gpui_kit::{
    AnyElement, Bounds, Context, CursorStyle, MouseButton, PathBuilder, Pixels, Rgba, Size, canvas,
    component::scroll::{ScrollableElement, ScrollbarAxis},
    div, img, point,
    prelude::*,
    px, size,
};

use super::{Editor, Zoom};
use crate::{
    captures::{
        document::{Annotation, Point},
        geometry::{Segment, trace},
    },
    state::use_theme,
    theme::{RgbExt, spacing},
};

impl Editor {
    pub(super) fn scale(&self) -> f32 {
        match self.zoom {
            Zoom::Fit => {
                let padding = spacing::S8;
                let doc = &self.capture.document;
                (f32::from(self.viewport.width - padding) / doc.width as f32)
                    .min(f32::from(self.viewport.height - padding) / doc.height as f32)
                    .clamp(0.01, 1.)
            }
            Zoom::Scale(scale) => scale,
        }
    }

    pub(super) fn zoom_by(&mut self, factor: f32, cx: &mut Context<Self>) {
        self.set_zoom(Zoom::Scale((self.scale() * factor).clamp(0.05, 4.0)), cx);
    }

    pub(super) fn surface(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = use_theme();
        let layer = cx.entity().downgrade();
        let previous_size = self.viewport;
        let measure = canvas(
            move |bounds, _, _| bounds.size,
            move |_, viewport, window, cx| {
                if viewport == previous_size {
                    return;
                }
                window.defer(cx, {
                    let layer = layer.clone();
                    move |_, cx| {
                        let _ = layer.update(cx, |editor, cx| {
                            if editor.viewport != viewport {
                                editor.viewport = viewport;
                                cx.notify();
                            }
                        });
                    }
                });
            },
        )
        .absolute()
        .inset_0();
        let body = {
            let scale = self.scale();
            let doc = &self.capture.document;
            let dimensions = size(px(doc.width as f32 * scale), px(doc.height as f32 * scale));
            let view = cx.entity().downgrade();
            let annotation_layer = canvas(
                |_, _, _| (),
                move |bounds, (), window, cx| {
                    if let Some(view) = view.upgrade() {
                        let editor = view.read(cx);
                        for annotation in editor
                            .capture
                            .document
                            .annotations()
                            .chain(editor.draft.iter())
                        {
                            if let Some(path) = annotation_path(annotation, bounds, scale) {
                                let [r, g, b, a] = annotation.style.color.map(|c| c as f32);
                                window.paint_path(path, Rgba { r, g, b, a });
                            }
                        }
                    }
                },
            )
            .absolute()
            .inset_0();
            let width = self.viewport.width.max(dimensions.width + spacing::S8);
            let height = self.viewport.height.max(dimensions.height + spacing::S8);
            div()
                .flex()
                .w(width)
                .h(height)
                .items_center()
                .justify_center()
                .child(
                    div()
                        .id("capture-image")
                        .relative()
                        .w(dimensions.width)
                        .h(dimensions.height)
                        .overflow_hidden()
                        .cursor(CursorStyle::Crosshair)
                        .child(
                            img(self.capture.preview.clone())
                                .size_full()
                                .object_fit(gpui_kit::ObjectFit::Fill),
                        )
                        .child(annotation_layer)
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(
                                move |editor, event: &gpui_kit::MouseDownEvent, window, cx| {
                                    if !editor.busy && !editor.confirming {
                                        window.focus(&editor.focus, cx);
                                        let point =
                                            editor.image_point(event.position, dimensions, scale);
                                        editor.draft =
                                            Some(Annotation::new(editor.tool, editor.style, point));
                                        cx.notify();
                                    }
                                },
                            ),
                        )
                        .on_mouse_move(cx.listener(
                            move |editor, event: &gpui_kit::MouseMoveEvent, _, cx| {
                                let point = editor.image_point(event.position, dimensions, scale);
                                if let Some(draft) = &mut editor.draft {
                                    draft.update(point);
                                    cx.notify();
                                }
                            },
                        ))
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(move |editor, event: &gpui_kit::MouseUpEvent, _, cx| {
                                editor.finish_stroke(
                                    editor.image_point(event.position, dimensions, scale),
                                    cx,
                                );
                            }),
                        )
                        .on_mouse_up_out(
                            MouseButton::Left,
                            cx.listener(move |editor, event: &gpui_kit::MouseUpEvent, _, cx| {
                                editor.finish_stroke(
                                    editor.image_point(event.position, dimensions, scale),
                                    cx,
                                );
                            }),
                        ),
                )
        };
        div()
            .id("captures-viewport")
            .relative()
            .flex_1()
            .min_h_0()
            .bg(theme.preview.rgb())
            .child(measure)
            .child(
                div()
                    .id("capture-scroll")
                    .size_full()
                    .overflow_scroll()
                    .track_scroll(&self.scroll)
                    .child(body),
            )
            .scrollbar(&self.scroll, ScrollbarAxis::Both)
            .into_any_element()
    }

    fn image_point(
        &self,
        position: gpui_kit::Point<Pixels>,
        dimensions: Size<Pixels>,
        scale: f32,
    ) -> Point {
        let inset = spacing::S4;
        let x = inset.max((self.viewport.width - dimensions.width) / 2.);
        let y = inset.max((self.viewport.height - dimensions.height) / 2.);
        let local = position - self.viewport_origin() - self.scroll.offset() - point(x, y);
        Point::new(f64::from(f32::from(local.x)), f64::from(f32::from(local.y))).to_image(
            f64::from(scale),
            self.capture.document.width,
            self.capture.document.height,
        )
    }

    fn viewport_origin(&self) -> gpui_kit::Point<Pixels> {
        self.scroll.bounds().origin
    }

    fn finish_stroke(&mut self, point: Point, cx: &mut Context<Self>) {
        if let Some(mut draft) = self.draft.take() {
            draft.update(point);
            self.capture.document.push(draft);
            self.status = None;
            cx.notify();
        }
    }
}

fn annotation_path(
    annotation: &Annotation,
    bounds: Bounds<Pixels>,
    scale: f32,
) -> Option<gpui_kit::Path> {
    let mut path =
        PathBuilder::default().with_style(gpui_kit::PathStyle::Stroke(gpui_kit::StrokeOptions {
            line_width: annotation.style.width as f32 * scale,
            line_cap: gpui_kit::LineCap::Round,
            line_join: gpui_kit::LineJoin::Round,
            ..Default::default()
        }));
    let position = |p: Point| bounds.origin + point(px(p.x as f32 * scale), px(p.y as f32 * scale));
    trace(annotation, |segment| match segment {
        Segment::Move(p) => path.move_to(position(p)),
        Segment::Line(p) => path.line_to(position(p)),
        Segment::Close => path.close(),
    });
    path.build().ok()
}
