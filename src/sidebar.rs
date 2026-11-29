use std::borrow::Cow;

use gpui::{AssetSource, SharedString, div, prelude::*, svg};

use crate::{
    components::divider,
    theme::{
        BAR_HEIGHT, BODY_SIZE, CONTROL_RADIUS, RgbExt, SIDEBAR_WIDTH, Theme, control_tokens,
        icon_tokens, spacing, typography_tokens,
    },
};

pub struct SidebarAssets;

impl AssetSource for SidebarAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            "home.svg" => include_bytes!("../assets/onix/icons/fluent/16/regular/home.svg"),
            "settings.svg" => include_bytes!("../assets/onix/icons/fluent/16/regular/settings.svg"),
            _ => return Ok(None),
        };

        Ok(Some(Cow::Borrowed(bytes)))
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(["apps.svg", "home.svg", "settings.svg"]
            .into_iter()
            .map(SharedString::from)
            .collect())
    }
}

pub fn sidebar_component(theme: &Theme) -> impl IntoElement {
    let navigation = div()
        .flex()
        .flex_col()
        .pt(BAR_HEIGHT)
        .px(spacing::S3)
        .gap(spacing::S1_5)
        .child(nav_item(theme, "Início", "home.svg", true))
        .child(nav_item(theme, "Configurações", "settings.svg", false));

    let footer = div()
        .pt(spacing::S2)
        .px(spacing::S3)
        .border_color(theme.border.rgb())
        .text_size(typography_tokens::METADATA_SIZE)
        .text_color(theme.muted_foreground.rgb())
        .child(
            div()
                .flex()
                .justify_between()
                .child("Versão")
                .child(env!("CARGO_PKG_VERSION")),
        )
        .child(div().mt(spacing::S1).child("Licença MIT"));

    div()
        .w(SIDEBAR_WIDTH)
        .flex_none()
        .flex()
        .flex_col()
        .bg(theme.sidebar.rgb())
        .border_r_1()
        .border_color(theme.border.rgb())
        .text_color(theme.foreground.rgb())
        .text_size(BODY_SIZE)
        .pb(spacing::S4)
        .child(navigation)
        .child(div().flex_1())
        .child(divider(theme))
        .child(footer)
}

fn nav_item(
    theme: &Theme,
    label: &'static str,
    icon_path: &'static str,
    active: bool,
) -> impl IntoElement {
    let color = if active {
        theme.foreground
    } else {
        theme.muted_foreground
    };

    div()
        .relative()
        .h(control_tokens::BUTTON_DEFAULT)
        .flex()
        .items_center()
        .gap(spacing::S2)
        .px(spacing::S2)
        .rounded(CONTROL_RADIUS)
        .text_color(color.rgb())
        .when(active, |item| {
            item.bg(theme.hover.rgb())
                .font_weight(typography_tokens::SEMIBOLD)
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top(spacing::S2)
                        .bottom(spacing::S2)
                        .w(spacing::S0_5)
                        .rounded(spacing::S0_5)
                        .bg(theme.accent.rgb()),
                )
        })
        .child(icon(icon_path, color))
        .child(label)
}

fn icon(path: &'static str, color: u32) -> impl IntoElement {
    svg()
        .path(path)
        .size(icon_tokens::SIZE)
        .flex_none()
        .text_color(color.rgb())
}
