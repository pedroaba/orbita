use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    App, Bounds, ClickEvent, Div, ElementId, FocusHandle, Hsla, MouseButton, Stateful, Window,
    canvas, ease_in_out, fill, point, prelude::*, size, transparent_black,
};

use crate::{
    components::row,
    state::use_theme,
    theme::{RgbExt, control_tokens, spacing},
};

const SLIDE_DURATION: Duration = Duration::from_millis(150);

pub(crate) struct SwitchState {
    focus: FocusHandle,
    pointer_focus: Rc<Cell<bool>>,
    slide: Rc<Cell<Option<Slide>>>,
}

impl SwitchState {
    pub(crate) fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            pointer_focus: Rc::default(),
            slide: Rc::default(),
        }
    }
}

#[derive(Clone, Copy)]
struct Slide {
    from: f32,
    checked: bool,
    started: Instant,
}

impl Slide {
    fn progress(self, now: Instant) -> f32 {
        (now.duration_since(self.started).as_secs_f32() / SLIDE_DURATION.as_secs_f32()).min(1.0)
    }

    fn position(self, progress: f32) -> f32 {
        let target = f32::from(self.checked);
        self.from + (target - self.from) * ease_in_out(progress)
    }
}

pub(crate) fn switch(
    id: impl Into<ElementId>,
    checked: bool,
    enabled: bool,
    state: &SwitchState,
    window: &Window,
    on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    if !state.focus.is_focused(window) {
        state.pointer_focus.set(false);
    }

    let now = Instant::now();
    let slide = state.slide.get().filter(|slide| slide.checked == checked);
    let progress = slide.map_or(1.0, |slide| slide.progress(now));
    let position = slide.map_or(f32::from(checked), |slide| slide.position(progress));
    let theme = use_theme();
    let knob_color = Hsla::from(theme.background.rgb());
    let off_color = knob_color.blend(Hsla::from(theme.muted_foreground.rgb()).opacity(0.62));
    let track_color = off_color.blend(Hsla::from(theme.foreground.rgb()).opacity(position));
    let track = row()
        .id("track")
        .w(spacing::S9)
        .h(spacing::S5)
        .rounded_full()
        .bg(track_color)
        .when(enabled, |track| {
            track
                .group_hover("switch", |style| style.bg(track_color.opacity(0.86)))
                .group_active("switch", |style| style.bg(track_color.opacity(0.72)))
        })
        .child(
            canvas(
                move |_, window, _| {
                    if progress < 1.0 {
                        window.request_animation_frame();
                    }
                },
                move |bounds, (), window, _| {
                    let diameter = spacing::S3_5;
                    let inset = (bounds.size.height - diameter) / 2.0;
                    let travel = bounds.size.width - diameter - inset * 2.0;
                    let origin = bounds.origin + point(inset + travel * position, inset);
                    let mut knob = fill(Bounds::new(origin, size(diameter, diameter)), knob_color);
                    knob.corner_radii = (diameter / 2.0).into();
                    window.paint_quad(knob);
                },
            )
            .size_full(),
        );

    row()
        .id(id)
        .group("switch")
        .w(spacing::S11)
        .h(control_tokens::BUTTON_DEFAULT)
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_2()
        .border_color(transparent_black())
        .when_else(
            enabled,
            |control| {
                let pointer_focus = Rc::clone(&state.pointer_focus);
                let click_focus = Rc::clone(&state.pointer_focus);
                let motion = Rc::clone(&state.slide);
                control
                    .track_focus(&state.focus)
                    .when(!state.pointer_focus.get(), |control| {
                        control.focus(|style| style.border_color(theme.muted_foreground.rgb()))
                    })
                    .on_mouse_down(MouseButton::Left, move |_, window, _| {
                        pointer_focus.set(true);
                        window.refresh();
                    })
                    .on_click(move |event, window, cx| {
                        let by_mouse = matches!(event, ClickEvent::Mouse(_));
                        click_focus.set(by_mouse);
                        let now = Instant::now();
                        motion.set((by_mouse && !reduce_motion()).then(|| Slide {
                            from: slide.map_or(f32::from(checked), |slide| {
                                slide.position(slide.progress(now))
                            }),
                            checked: !checked,
                            started: now,
                        }));
                        on_change(!checked, window, cx);
                    })
            },
            |control| control.opacity(control_tokens::DISABLED_OPACITY),
        )
        .child(track)
}

fn reduce_motion() -> bool {
    #[cfg(target_os = "macos")]
    {
        objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}
