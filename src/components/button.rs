use gpui_kit::{
    ElementId, SharedString,
    component::{
        Icon, Sizable,
        button::{Button, ButtonVariants},
    },
};

/// Compact action with keyboard navigation enabled.
/// The caller supplies the label, variant and action.
pub(crate) fn small_button(id: impl Into<ElementId>) -> Button {
    button(id).small()
}

/// Standard action with keyboard navigation enabled.
pub(crate) fn button(id: impl Into<ElementId>) -> Button {
    Button::new(id).tab_index(0)
}

/// Compact toolbar action; tooltips and callbacks belong to the caller.
pub(crate) fn icon_button(id: impl Into<ElementId>, path: impl Into<SharedString>) -> Button {
    small_button(id).ghost().icon(Icon::default().path(path))
}
