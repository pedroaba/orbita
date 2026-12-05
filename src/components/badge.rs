use gpui::{Div, SharedString, prelude::*};

use crate::{
    state::use_theme,
    theme::{RgbExt, spacing},
};

use super::{TextRole, text};

/// A compact metadata label. Callers can override colors and corner radius.
pub(crate) fn badge(content: impl Into<SharedString>) -> Div {
    let theme = use_theme();
    text(TextRole::Metadata, content)
        .px(spacing::S2)
        .py(spacing::S0_5)
        .rounded(spacing::S1)
        .bg(theme.hover.rgb())
}
