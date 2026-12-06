use gpui_kit::{SharedString, component::tag::Tag, prelude::*, px};

use crate::{
    state::use_theme,
    theme::{RgbExt, spacing},
};

/// Metadata tag with the application's existing spacing and typography.
#[track_caller]
pub(crate) fn badge(content: impl Into<SharedString>) -> Tag {
    let theme = use_theme();
    Tag::custom(
        theme.hover.rgb().into(),
        theme.muted_foreground.rgb().into(),
        theme.hover.rgb().into(),
    )
    .border_0()
    .px(spacing::S2)
    .py(spacing::S0_5)
    .rounded(spacing::S1)
    .text_size(px(12.))
    .line_height(px(18.))
    .child(content.into())
}
