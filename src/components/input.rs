use gpui_kit::{
    Entity,
    base::FocusableExt,
    component::{
        Sizable,
        input::{Input, InputState},
    },
    prelude::*,
};

use crate::{state::use_theme, theme::RgbExt};

pub(crate) enum InputStyle {
    Default,
    Compact,
    Search,
}

/// Shared input presentation. State, validation and subscriptions stay in the view.
pub(crate) fn input(state: &Entity<InputState>, style: InputStyle) -> Input {
    let input = Input::new(state);
    match style {
        InputStyle::Default => input,
        InputStyle::Compact => input.small(),
        InputStyle::Search => input
            .cleanable(true)
            .border_0()
            .focus_bordered(false)
            .focus_ring(false)
            .bg(use_theme().background.rgb()),
    }
}
