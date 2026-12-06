use gpui_kit::{SharedString, Styled, component::label::Label as KitLabel, px};

use crate::{
    state::use_theme,
    theme::{RgbExt, typography_tokens as typography},
};

pub(crate) enum TextRole {
    PageTitle,
    PageSubtitle,
    SectionTitle,
    CardTitle,
    Body,
    Label,
    MutedLabel,
    SmallLabel,
    Metadata,
    Monospace,
}

#[track_caller]
pub(crate) fn text(role: TextRole, content: impl Into<SharedString>) -> KitLabel {
    use TextRole::*;

    let theme = use_theme();
    let (size, line_height, weight, color) = match role {
        PageTitle => (px(32.0), px(40.0), typography::SEMIBOLD, theme.foreground),
        PageSubtitle => (
            typography::BASE_SIZE,
            px(22.0),
            typography::NORMAL,
            theme.muted_foreground,
        ),
        SectionTitle => (px(20.0), px(26.0), typography::SEMIBOLD, theme.foreground),
        CardTitle => (
            typography::BASE_SIZE,
            px(22.0),
            typography::MEDIUM,
            theme.foreground,
        ),
        Body | MutedLabel => (
            typography::SM_SIZE,
            typography::SM_LINE_HEIGHT,
            typography::NORMAL,
            theme.muted_foreground,
        ),
        Label => (
            typography::SM_SIZE,
            typography::SM_LINE_HEIGHT,
            typography::MEDIUM,
            theme.foreground,
        ),
        SmallLabel => (px(13.0), px(18.0), typography::MEDIUM, theme.foreground),
        Metadata | Monospace => (
            typography::XS_SIZE,
            px(18.0),
            typography::NORMAL,
            theme.muted_foreground,
        ),
    };

    let element = KitLabel::new(content)
        .text_size(size)
        .line_height(line_height)
        .font_weight(weight)
        .text_color(color.rgb());

    let element = match role {
        Monospace => element.font_family(monospace_font()),
        _ => element,
    };

    element
}

pub(super) fn monospace_font() -> &'static str {
    if cfg!(target_os = "macos") {
        "Menlo"
    } else if cfg!(target_os = "windows") {
        "Consolas"
    } else {
        "monospace"
    }
}
