//! Reusable presentation and controls shared by settings sections.
use super::actions::{OnAction, PreferenceToggle, SettingsAction};
use crate::{
    components::{TextRole, button, column, row, switch, text},
    state::use_theme,
    theme::{CARD_RADIUS, RgbExt, spacing},
};
use gpui_kit::{
    Div,
    component::{Selectable, button::ButtonVariants},
    prelude::*,
    px,
};
use std::rc::Rc;

pub(super) fn action_button(
    id: &'static str,
    label: &'static str,
    action: SettingsAction,
    handler: &OnAction,
) -> gpui_kit::component::button::Button {
    let handler = Rc::clone(handler);
    button(id)
        .label(label)
        .on_click(move |_, window, cx| handler(action, window, cx))
}

pub(super) fn panel() -> Div {
    let theme = use_theme();
    column()
        .rounded(CARD_RADIUS)
        .border_1()
        .border_color(theme.border.rgb())
        .bg(theme.background.rgb())
}

pub(super) fn preference(
    title: &'static str,
    description: &'static str,
    control: impl IntoElement,
) -> impl IntoElement {
    row()
        .id(title)
        .min_h(px(76.))
        .items_center()
        .gap(spacing::S4)
        .p(spacing::S4)
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(text(TextRole::Label, title))
                .child(
                    text(TextRole::Body, description)
                        .text_size(px(12.))
                        .line_height(px(18.)),
                ),
        )
        .child(control)
}

pub(super) fn toggle(
    id: &'static str,
    label: &'static str,
    value: bool,
    kind: PreferenceToggle,
    handler: &OnAction,
) -> impl IntoElement {
    let handler = Rc::clone(handler);
    switch(id, label, value, true, move |value, window, cx| {
        handler(SettingsAction::Toggle(kind, value), window, cx)
    })
}

pub(super) fn options(
    id: &'static str,
    values: impl IntoIterator<Item = (&'static str, bool, SettingsAction)>,
    handler: &OnAction,
) -> Div {
    row()
        .gap_1()
        .flex_none()
        .children(
            values
                .into_iter()
                .enumerate()
                .map(|(index, (label, selected, action))| {
                    let handler = Rc::clone(handler);
                    button((id, index))
                        .label(label)
                        .secondary()
                        .when(selected, |button| button.primary())
                        .selected(selected)
                        .on_click(move |_, window, cx| handler(action, window, cx))
                }),
        )
}
