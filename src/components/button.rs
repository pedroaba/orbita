use gpui_kit::{
    ElementId, SharedString, Styled,
    component::{
        Icon, Sizable,
        button::{Button, ButtonVariants},
    },
    px,
};

use crate::theme::{CONTROL_RADIUS, control_tokens, typography_tokens};

/// Shadcn default: filled primary action, 36px high, 14px medium text.
/// GPUI Kit calls the equivalent filled variant `Primary`.
pub(crate) fn button(id: impl Into<ElementId>) -> Button {
    Button::new(id)
        .primary()
        .tab_index(0)
        .h(control_tokens::BUTTON_DEFAULT)
        .px(px(16.))
        .py(px(8.))
        .rounded(CONTROL_RADIUS)
        .text_size(px(14.))
        .font_weight(typography_tokens::MEDIUM)
}

/// Shadcn small size: 32px high with 12px horizontal padding.
pub(crate) fn small_button(id: impl Into<ElementId>) -> Button {
    button(id)
        .small()
        .h(control_tokens::BUTTON_SM)
        .px(px(12.))
        .py(px(6.))
}

/// Icon-only action: transparent at rest, with the theme foreground color.
/// Keep a square hit target without text-button padding.
pub(crate) fn icon_button(id: impl Into<ElementId>, path: impl Into<SharedString>) -> Button {
    button(id)
        .ghost()
        .size(control_tokens::BUTTON_DEFAULT)
        .p_0()
        .icon(Icon::default().path(path))
}
