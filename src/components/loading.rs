//! Native loading primitives: no GIF decoding, timers, or per-frame UI state.
use super::{TextRole, column, row, text};
use crate::{
    state::use_theme,
    theme::{RgbExt, motion_tokens},
};
use gpui_kit::{
    Animation, AnimationExt, AnyElement, Div, ElementId, PathBuilder, Stateful, canvas,
    component::Icon, point, prelude::*, px,
};
use std::time::Duration;

/// Draw a themed loading ring around an Onix icon. AnimationExt handles reduced
/// motion and stops requesting frames when this element leaves the view.
pub(crate) fn loading_indicator(
    id: impl Into<ElementId>,
    glyph: &'static str,
    size: f32,
    cycle_ms: u64,
) -> AnyElement {
    let theme = use_theme();
    column()
        .relative()
        .size(px(size))
        .flex_none()
        .items_center()
        .justify_center()
        .child(
            Icon::default()
                .path(glyph)
                .size(px(size * 0.34))
                .text_color(theme.accent.rgb()),
        )
        .with_animation(
            id,
            Animation::new(Duration::from_millis(cycle_ms))
                .repeat_synced()
                .with_max_fps(30.),
            move |el, phase| {
                el.child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let center = bounds.center();
                            let radius = size * 0.43;
                            let sweep = std::f32::consts::TAU * (0.12 + phase * 0.85);
                            // A quiet track and two strokes create the glow without image filters.
                            for (width, alpha, arc) in [
                                (1., 0.08, std::f32::consts::TAU),
                                (size * 0.12, 0.07, sweep),
                                (2., 0.95, sweep),
                            ] {
                                let mut path = PathBuilder::stroke(px(width));
                                for step in 0..=64 {
                                    let angle = -std::f32::consts::FRAC_PI_2
                                        + phase * std::f32::consts::TAU
                                        + arc * step as f32 / 64.;
                                    let p = point(
                                        center.x + px(angle.cos() * radius),
                                        center.y + px(angle.sin() * radius),
                                    );
                                    if step == 0 {
                                        path.move_to(p);
                                    } else {
                                        path.line_to(p);
                                    }
                                }
                                if let Ok(path) = path.build() {
                                    let mut color = theme.accent.rgb();
                                    color.a = alpha;
                                    window.paint_path(path, color);
                                }
                            }
                        },
                    )
                    .absolute()
                    .inset_0()
                    .size_full(),
                )
            },
        )
        .into_any_element()
}

/// Fill a relative parent while loading, leaving surrounding navigation available.
/// The caller owns the loading state; unmount this element as soon as it resolves.
pub(crate) fn loading_overlay(id: impl Into<ElementId>, label: &str) -> Stateful<Div> {
    let theme = use_theme();
    let mut scrim = theme.background.rgb();
    scrim.a = 0.82;
    column()
        .id(id)
        .absolute()
        .inset_0()
        .occlude()
        .items_center()
        .justify_center()
        .gap(px(14.))
        .bg(scrim)
        .aria_label(label.to_owned())
        .role(gpui_kit::Role::Status)
        .child(loading_indicator(
            "global-loading-indicator",
            "cloud.svg",
            128.,
            motion_tokens::CLOUD_LOADING_MS,
        ))
        .child(
            text(TextRole::Label, label.to_owned())
                .text_size(px(15.))
                .line_height(px(22.))
                .text_color(theme.foreground.rgb()),
        )
}

/// Layout placeholders for the initial page, independent of the loading animation.
pub(crate) fn loading_placeholder(cards: bool, columns: usize) -> Div {
    let theme = use_theme();
    column()
        .size_full()
        .min_h_0()
        .overflow_hidden()
        .p(px(16.))
        .gap(px(12.))
        .children((0..if cards { 3 } else { 10 }).map(|_| {
            row()
                .w_full()
                .gap(px(12.))
                .children((0..if cards { columns.max(1) } else { 1 }).map(|_| {
                    column()
                        .flex_1()
                        .min_w_0()
                        .gap(px(8.))
                        .child(
                            column()
                                .h(px(if cards { 104. } else { 24. }))
                                .w_full()
                                .rounded(px(8.))
                                .bg(theme.hover.rgb()),
                        )
                        .child(
                            column()
                                .h(px(6.))
                                .w_3_4()
                                .rounded(px(3.))
                                .bg(theme.hover.rgb()),
                        )
                        .when(cards, |el| {
                            el.child(
                                column()
                                    .h(px(5.))
                                    .w_1_2()
                                    .rounded(px(3.))
                                    .bg(theme.hover.rgb()),
                            )
                        })
                        .pb(px(if cards { 26. } else { 0. }))
                }))
        }))
}
