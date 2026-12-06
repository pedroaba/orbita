use gpui_kit::{
    App, ElementId, SharedString, Window,
    component::{Disableable, switch::Switch},
    prelude::*,
};

use crate::{
    state::use_theme,
    theme::{RgbExt, control_tokens, spacing},
};

/// The kit owns focus, keyboard activation and the thumb animation.
pub(crate) fn switch(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    checked: bool,
    enabled: bool,
    on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    super::row()
        .w(spacing::S11)
        .h(control_tokens::BUTTON_DEFAULT)
        .flex_none()
        .items_center()
        .justify_center()
        .child(
            Switch::new(id)
                .accessibility_label(label)
                .checked(checked)
                .disabled(!enabled)
                .color(use_theme().foreground.rgb())
                .on_change(move |checked, window, cx| on_change(*checked, window, cx)),
        )
}
