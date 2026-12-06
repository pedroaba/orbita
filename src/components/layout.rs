use gpui_kit::{
    Div, Styled,
    component::{h_flex, v_flex},
    div,
};

/// A horizontal flex container.
pub(crate) fn row() -> Div {
    h_flex().items_stretch()
}

/// A vertical flex container.
pub(crate) fn column() -> Div {
    v_flex()
}

/// A grid with equal-width columns and a minimum of one column.
pub(crate) fn grid(columns: u16) -> Div {
    div().grid().grid_cols(columns.max(1))
}
