use gpui::{Div, Styled, div};

/// A horizontal flex container.
pub(crate) fn row() -> Div {
    div().flex().flex_row()
}

/// A vertical flex container.
pub(crate) fn column() -> Div {
    div().flex().flex_col()
}

/// A grid with equal-width columns and a minimum of one column.
pub(crate) fn grid(columns: u16) -> Div {
    div().grid().grid_cols(columns.max(1))
}
