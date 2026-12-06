mod canvas;
mod color;
mod export;
mod lifecycle;
#[cfg(target_os = "macos")]
mod save_dialog;
mod toolbar;

use std::sync::Arc;

use gpui_kit::component::input::{Copy as CopyPng, Redo, Undo};
use gpui_kit::{
    App, Context, FocusHandle, IntoElement, KeyBinding, ParentElement, Render, Styled, Window,
    actions, div, prelude::*, px,
};

use super::document::{Annotation, Document, Style, Tool};
use crate::{
    components::{TextRole, column, text},
    state::use_theme,
    theme::{BODY_SIZE, CARD_RADIUS, RgbExt, spacing},
};

actions!(
    captures,
    [
        SavePng,
        Fit,
        ActualSize,
        CancelStroke,
        CloseCaptures,
        FocusNext,
        FocusPrevious
    ]
);

pub(super) fn bind_keys(cx: &mut App) {
    let context = Some("Captures");
    cx.bind_keys([
        KeyBinding::new("cmd-z", Undo, context),
        KeyBinding::new("cmd-shift-z", Redo, context),
        KeyBinding::new("cmd-c", CopyPng, context),
        KeyBinding::new("cmd-s", SavePng, context),
        KeyBinding::new("cmd-0", Fit, context),
        KeyBinding::new("cmd-1", ActualSize, context),
        KeyBinding::new("escape", CancelStroke, context),
        KeyBinding::new("cmd-w", CloseCaptures, context),
        KeyBinding::new("tab", FocusNext, context),
        KeyBinding::new("shift-tab", FocusPrevious, context),
    ]);
}

pub(super) struct Capture {
    pub(super) original: Arc<[u8]>,
    preview: Arc<gpui_kit::RenderImage>,
    pub(super) document: Document,
}

impl Capture {
    pub(super) fn decode(original: Vec<u8>) -> Result<Self, String> {
        let (preview, (width, height)) = super::png::preview(&original)?;
        Ok(Self {
            original: original.into(),
            preview,
            document: Document::new(f64::from(width), f64::from(height)),
        })
    }
}

#[derive(Clone, Copy)]
enum Zoom {
    Fit,
    Scale(f32),
}

struct Status {
    message: String,
    error: bool,
}

pub(super) struct Editor {
    focus: FocusHandle,
    capture: Capture,
    draft: Option<Annotation>,
    tool: Tool,
    style: Style,
    color_picker: gpui_kit::Entity<color::Picker>,
    color_open: bool,
    _color_subscription: gpui_kit::Subscription,
    zoom: Zoom,
    viewport: gpui_kit::Size<gpui_kit::Pixels>,
    scroll: gpui_kit::ScrollHandle,
    status: Option<Status>,
    busy: bool,
    confirming: bool,
}

impl Editor {
    pub(super) fn new(
        capture: Capture,
        status: Option<Result<String, String>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_window_activation(window, |_, window, cx| {
            if window.is_window_active() {
                crate::captures::refresh_permission(cx);
            }
        })
        .detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let view = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            view.update(cx, |editor, cx| editor.request_close(window, cx))
                .unwrap_or(true)
        });
        let style = Style::default();
        let color_picker = cx.new(|cx| color::Picker::new(style.color, window, cx));
        let color_subscription = cx.subscribe(&color_picker, |editor, _, event, cx| {
            match *event {
                color::ColorEvent::Changed(rgba) => editor.style.color = rgba,
                color::ColorEvent::Open(open) => editor.color_open = open,
            }
            cx.notify();
        });
        Self {
            focus,
            capture,
            draft: None,
            tool: Tool::Arrow,
            style,
            color_picker,
            _color_subscription: color_subscription,
            color_open: false,
            zoom: Zoom::Fit,
            viewport: gpui_kit::size(px(0.), px(0.)),
            scroll: gpui_kit::ScrollHandle::new(),
            status: status.map(|status| match status {
                Ok(message) => Status {
                    message,
                    error: false,
                },
                Err(message) => Status {
                    message,
                    error: true,
                },
            }),
            busy: false,
            confirming: false,
        }
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        if !self.busy && !self.confirming {
            self.draft = None;
            self.capture.document.undo();
            self.status = None;
            cx.notify();
        }
    }

    fn redo(&mut self, cx: &mut Context<Self>) {
        if !self.busy && !self.confirming {
            self.draft = None;
            self.capture.document.redo();
            self.status = None;
            cx.notify();
        }
    }

    fn set_zoom(&mut self, zoom: Zoom, cx: &mut Context<Self>) {
        self.zoom = zoom;
        self.draft = None;
        if matches!(zoom, Zoom::Fit) {
            self.scroll.set_offset(gpui_kit::point(px(0.), px(0.)));
        }
        cx.notify();
    }

    fn error(&mut self, message: impl Into<String>) {
        self.status = Some(Status {
            message: message.into(),
            error: true,
        });
    }

    fn info(&mut self, message: impl Into<String>) {
        self.status = Some(Status {
            message: message.into(),
            error: false,
        });
    }

    fn footer(&self) -> gpui_kit::Div {
        let theme = use_theme();
        let dimensions = {
            let doc = &self.capture.document;
            format!(
                "{} × {} px  ·  {}%{}",
                doc.width,
                doc.height,
                (self.scale() * 100.).round(),
                if doc.needs_export() {
                    "  ·  Exportação pendente"
                } else {
                    ""
                }
            )
        };
        div()
            .flex()
            .h(px(38.))
            .flex_none()
            .items_center()
            .justify_between()
            .px(spacing::S4)
            .gap_4()
            .border_t_1()
            .border_color(theme.border.rgb())
            .bg(theme.sidebar.rgb())
            .child(text(TextRole::Monospace, dimensions))
            .children(self.status.as_ref().map(|status| {
                text(TextRole::SmallLabel, status.message.clone()).text_color(
                    if status.error {
                        theme.error
                    } else {
                        theme.muted_foreground
                    }
                    .rgb(),
                )
            }))
    }
}

impl Render for Editor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme();
        column()
            .id("captures-editor")
            .key_context("Captures")
            .track_focus(&self.focus)
            .on_action(cx.listener(|editor, _: &Undo, _, cx| editor.undo(cx)))
            .on_action(cx.listener(|editor, _: &Redo, _, cx| editor.redo(cx)))
            .on_action(
                cx.listener(|editor, _: &CopyPng, window, cx| editor.export(false, window, cx)),
            )
            .on_action(
                cx.listener(|editor, _: &SavePng, window, cx| editor.export(true, window, cx)),
            )
            .on_action(cx.listener(|editor, _: &Fit, _, cx| editor.set_zoom(Zoom::Fit, cx)))
            .on_action(
                cx.listener(|editor, _: &ActualSize, _, cx| editor.set_zoom(Zoom::Scale(1.), cx)),
            )
            .on_action(cx.listener(|editor, _: &CancelStroke, _, cx| {
                if editor.draft.take().is_some() {
                    cx.notify();
                } else {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|editor, _: &CloseCaptures, window, cx| {
                if editor.request_close(window, cx) {
                    window.remove_window();
                }
            }))
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .size_full()
            .bg(theme.background.rgb())
            .text_color(theme.foreground.rgb())
            .text_size(BODY_SIZE)
            .child(self.header(cx))
            .child(self.toolbar(cx))
            .child(
                column()
                    .flex_1()
                    .min_h_0()
                    .p(spacing::S3)
                    .bg(theme.sidebar.rgb())
                    .child(
                        column()
                            .flex_1()
                            .min_h_0()
                            .rounded(CARD_RADIUS)
                            .border_1()
                            .border_color(theme.border.rgb())
                            .overflow_hidden()
                            .child(self.surface(cx)),
                    ),
            )
            .child(self.footer())
    }
}
