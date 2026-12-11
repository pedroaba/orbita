//! Tokens do Onix Desktop usados no Órbita.
#![allow(
    dead_code,
    reason = "Os componentes adotam os tokens conforme são implementados"
)]

use gpui_kit::{FontWeight, Pixels, Rgba, px};
use std::time::Duration;

pub trait RgbExt {
    fn rgb(self) -> gpui_kit::Rgba;
}

impl RgbExt for u32 {
    fn rgb(self) -> gpui_kit::Rgba {
        gpui_kit::rgb(self)
    }
}

pub struct Theme {
    pub background: u32,
    pub foreground: u32,
    pub muted_foreground: u32,
    pub sidebar: u32,
    pub card: u32,
    pub preview: u32,
    pub border: u32,
    pub input_border: u32,
    pub hover: u32,
    pub selection: u32,
    pub primary: u32,
    pub primary_hover: u32,
    pub primary_pressed: u32,
    pub primary_foreground: u32,
    pub focus: u32,
    pub accent: u32,
    pub brand: u32,
    pub onedrive: u32,
    pub google_drive: u32,
    pub dropbox: u32,
    pub error: u32,
    pub overlay: Rgba,
    pub error_ring_opacity: f32,
    pub icon_box: u32,
}

pub const LIGHT: Theme = Theme {
    background: 0xffffff,
    foreground: 0x202128,
    muted_foreground: 0x5f6572,
    sidebar: 0xf3f4f6,
    card: 0xf7f8fa,
    preview: 0xeceef3,
    border: 0xe4e6eb,
    input_border: 0xd5d8e0,
    hover: 0xe6e8ef,
    selection: 0xebedff,
    primary: 0x515bc0,
    primary_hover: 0x4852b2,
    primary_pressed: 0x40499f,
    primary_foreground: 0xffffff,
    focus: 0x545ec5,
    accent: 0x515bc0,
    brand: 0xe7e9fc,
    onedrive: 0x535ec5,
    google_drive: 0x55703f,
    dropbox: 0x496581,
    error: 0xa3262e,
    overlay: Rgba {
        r: 26.0 / 255.0,
        g: 28.0 / 255.0,
        b: 37.0 / 255.0,
        a: 0.25,
    },
    error_ring_opacity: 0.20,
    icon_box: 0xEAF0F7,
};

pub const DARK: Theme = Theme {
    background: 0x141516,
    foreground: 0xf7f8f8,
    muted_foreground: 0x8a8f98,
    sidebar: 0x0f1011,
    card: 0x191a1b,
    preview: 0x111214,
    border: 0x25262a,
    input_border: 0x34343a,
    hover: 0x202126,
    selection: 0x222437,
    primary: 0x5e6ad2,
    primary_hover: 0x5762c3,
    primary_pressed: 0x4e58b5,
    primary_foreground: 0xffffff,
    focus: 0x828fff,
    accent: 0xa8aef6,
    brand: 0x24263a,
    onedrive: 0x98a4ef,
    google_drive: 0xb4bca2,
    dropbox: 0xa3b5cc,
    error: 0xffa1a8,
    overlay: Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.52,
    },
    error_ring_opacity: 0.40,
    icon_box: 0x263445,
};

/// Escala de espaçamento do Tailwind: 1 unidade equivale a 4 px.
pub const fn space(units: f32) -> Pixels {
    px(units * 4.0)
}

/// Compatibilidade com a API original, que nomeava este token em pixels.
pub const SPACE_16: Pixels = space(4.0);

pub mod spacing {
    use super::{Pixels, space};

    pub const S0: Pixels = space(0.0);
    pub const S0_5: Pixels = space(0.5);
    pub const S1: Pixels = space(1.0);
    pub const S1_5: Pixels = space(1.5);
    pub const S2: Pixels = space(2.0);
    pub const S2_5: Pixels = space(2.5);
    pub const S3: Pixels = space(3.0);
    pub const S3_5: Pixels = space(3.5);
    pub const S4: Pixels = space(4.0);
    pub const S5: Pixels = space(5.0);
    pub const S6: Pixels = space(6.0);
    pub const S7: Pixels = space(7.0);
    pub const S8: Pixels = space(8.0);
    pub const S9: Pixels = space(9.0);
    pub const S10: Pixels = space(10.0);
    pub const S11: Pixels = space(11.0);
    pub const S12: Pixels = space(12.0);
    pub const S14: Pixels = space(14.0);
    pub const S16: Pixels = space(16.0);
    pub const S20: Pixels = space(20.0);
    pub const S24: Pixels = space(24.0);
    pub const S28: Pixels = space(28.0);
    pub const S32: Pixels = space(32.0);
}

pub const BODY_SIZE: Pixels = px(13.0);
pub const SIDEBAR_WIDTH: Pixels = px(212.0);
pub const INSPECTOR_MAX_WIDTH: Pixels = px(308.0);
pub const BAR_HEIGHT: Pixels = px(48.0);
pub const CONTROL_HEIGHT: Pixels = px(30.0);
pub const ROW_HEIGHT: Pixels = px(39.0);
pub const PREVIEW_HEIGHT: Pixels = px(145.0);
pub const CONTROL_RADIUS: Pixels = px(6.0);
pub const CARD_RADIUS: Pixels = px(8.0);

pub mod typography_tokens {
    use super::{FontWeight, Pixels, px};

    pub const FONT_STACK: &[&str] = &[
        "Inter",
        "Segoe UI",
        "Helvetica Neue",
        "system-ui",
        "sans-serif",
    ];
    pub const NORMAL: FontWeight = FontWeight::NORMAL;
    pub const MEDIUM: FontWeight = FontWeight::MEDIUM;
    pub const SEMIBOLD: FontWeight = FontWeight::SEMIBOLD;
    pub const BODY_LINE_HEIGHT_RATIO: f32 = 1.4;
    pub const BRAND_LINE_HEIGHT_RATIO: f32 = 1.1;
    pub const METADATA_SIZE: Pixels = px(11.0);
    pub const SECONDARY_SIZE: Pixels = px(12.0);
    pub const BRAND_SIZE: Pixels = px(14.0);
    pub const TITLE_SIZE: Pixels = px(17.0);
    pub const BRAND_LINE_HEIGHT: Pixels = px(15.4);
    pub const BODY_LINE_HEIGHT: Pixels = px(18.2);
    pub const XS_SIZE: Pixels = px(12.0);
    pub const XS_LINE_HEIGHT: Pixels = px(16.0);
    pub const SM_SIZE: Pixels = px(14.0);
    pub const SM_LINE_HEIGHT: Pixels = px(20.0);
    pub const BASE_SIZE: Pixels = px(16.0);
    pub const BASE_LINE_HEIGHT: Pixels = px(24.0);
    pub const LG_SIZE: Pixels = px(18.0);
    pub const LG_LINE_HEIGHT: Pixels = px(28.0);
    pub const PROVIDER_TITLE_SIZE: Pixels = px(24.0);
    pub const PROVIDER_TITLE_LINE_HEIGHT: Pixels = px(32.0);
}

pub mod radius {
    use super::{Pixels, px};

    pub const MD: Pixels = super::CONTROL_RADIUS;
    pub const LG: Pixels = super::CARD_RADIUS;
    pub const XS: Pixels = px(2.0);
    pub const SM: Pixels = px(4.0);
    pub const XL: Pixels = px(12.0);
}

pub mod sidebar_tokens {
    use super::{Pixels, px};

    pub const PADDING_TOP: Pixels = px(16.0);
    pub const MACOS_PADDING_TOP: Pixels = px(44.0);
    pub const PADDING_RIGHT: Pixels = px(12.0);
    pub const PADDING_BOTTOM: Pixels = px(14.0);
    pub const PADDING_LEFT: Pixels = px(10.0);
    pub const MACOS_DRAG_HEIGHT: Pixels = px(42.0);
    pub const BRAND_ICON_BOX: Pixels = px(26.0);
    pub const GROUP_GAP: Pixels = px(16.0);
    pub const ITEM_GAP: Pixels = px(2.0);
}

pub mod toolbar_tokens {
    use super::{Pixels, px};

    pub const GAP: Pixels = px(8.0);
    pub const PADDING_LEFT: Pixels = px(16.0);
    pub const PADDING_RIGHT: Pixels = px(12.0);
    pub const COMPACT_SEARCH_WIDTH: Pixels = px(420.0);
    pub const COMPACT_LABELS_WIDTH: Pixels = px(510.0);
}

pub mod table_tokens {
    use super::{Pixels, px};

    pub const SECONDARY_COLUMN_FRACTIONS: [f32; 3] = [0.22, 0.17, 0.30];
    pub const HEADER_HEIGHT: Pixels = px(33.0);
    pub const CELL_PADDING_LEFT: Pixels = px(16.0);
    pub const CELL_PADDING_RIGHT: Pixels = px(12.0);
    pub const ICON_GAP: Pixels = px(6.0);
    pub const SECONDARY_COLUMN_ONE_MAX: Pixels = px(179.0);
    pub const SECONDARY_COLUMN_TWO_MAX: Pixels = px(129.0);
    pub const SECONDARY_COLUMN_THREE_MAX: Pixels = px(150.0);
}

pub mod grid_tokens {
    use super::{Pixels, px};

    pub const THREE_COLUMN_MIN_WIDTH: Pixels = px(610.0);
    pub const FOUR_COLUMN_MIN_WIDTH: Pixels = px(880.0);
    pub const PADDING_X: Pixels = px(24.0);
    pub const GAP: Pixels = px(12.0);
    pub const PADDING_Y: Pixels = px(16.0);
    pub const GROUP_TITLE_ESTIMATE: Pixels = px(32.0);
    pub const FOLDER_ROW_ESTIMATE: Pixels = px(88.0);
    pub const FILE_ROW_ESTIMATE: Pixels = px(240.0);
}

pub mod file_card_tokens {
    use super::{Pixels, px};

    pub const PADDING: Pixels = px(9.0);
    pub const GAP: Pixels = px(6.0);
    pub const TITLE_PADDING_X: Pixels = px(4.0);
}

pub mod inspector_tokens {
    use super::{Pixels, px};

    pub const MAX_WIDTH_FRACTION: f32 = 0.36;
    pub const PADDING: Pixels = px(16.0);
    pub const PADDING_TOP: Pixels = px(20.0);
    pub const PROPERTY_GAP: Pixels = px(10.0);
}

pub mod footer_tokens {
    use super::{Pixels, px};

    pub const HEIGHT: Pixels = px(36.0);
    pub const PADDING_X: Pixels = px(16.0);
}

pub mod dialog_tokens {
    use super::{Pixels, px};

    pub const MAX_VIEWPORT_WIDTH_FRACTION: f32 = 0.90;
    pub const MAX_VIEWPORT_HEIGHT_FRACTION: f32 = 0.90;
    pub const MAX_WIDTH: Pixels = px(400.0);
    pub const PADDING: Pixels = px(16.0);
    pub const SEARCH_MAX_WIDTH: Pixels = px(500.0);
    pub const SEARCH_RESULTS_MIN_HEIGHT: Pixels = px(228.0);
    pub const SEARCH_ACTION_MIN_HEIGHT: Pixels = px(36.0);
    pub const FILTER_WIDTH: Pixels = px(238.0);
    pub const FILTER_SELECT_WIDTH: Pixels = px(118.0);
    pub const FILTER_PADDING: Pixels = px(12.0);
}

pub mod control_tokens {
    use super::{Pixels, px};

    pub const DISABLED_OPACITY: f32 = 0.50;
    pub const BUTTON_XS: Pixels = px(24.0);
    pub const BUTTON_SM: Pixels = px(32.0);
    pub const BUTTON_DEFAULT: Pixels = px(36.0);
    pub const BUTTON_LG: Pixels = px(40.0);
    pub const INPUT_HEIGHT: Pixels = px(36.0);
    pub const SELECT_SM: Pixels = px(32.0);
    pub const SELECT_DEFAULT: Pixels = px(36.0);
    pub const CHECKBOX_SIZE: Pixels = px(16.0);
}

pub mod focus_tokens {
    use super::{Pixels, px};

    pub const RING_OPACITY: f32 = 0.50;
    pub const OUTLINE_WIDTH: Pixels = px(2.0);
    pub const OUTLINE_OFFSET: Pixels = px(1.0);
    pub const RING_WIDTH: Pixels = px(3.0);
    pub const FILE_NAME_OUTLINE_OFFSET: Pixels = px(-3.0);
}

pub mod icon_tokens {
    use super::{Pixels, px};

    pub const SIZE: Pixels = px(16.0);
    pub const INSPECTOR_SIZE: Pixels = px(24.0);
}

pub mod window_tokens {
    //! Dimensões de referência da janela do Onix Desktop.
    use super::{Pixels, px};

    pub const INITIAL_WIDTH: Pixels = px(1280.0);
    pub const INITIAL_HEIGHT: Pixels = px(760.0);
    pub const MIN_WIDTH: Pixels = px(900.0);
    pub const MIN_HEIGHT: Pixels = px(600.0);
}

pub mod motion_tokens {
    /// Matches the supplied loading reference: a continuous 1.2 s cycle.
    pub const PREVIEW_LOADING_MS: u64 = 1200;
    /// Twelve 140 ms frames in the supplied cloud-loading reference.
    pub const CLOUD_LOADING_MS: u64 = 1680;
    pub const PREVIEW_REVEAL_MS: u64 = 200;
    use super::Duration;

    pub const DIALOG_DURATION: Duration = Duration::from_millis(200);
    pub const DIALOG_ENTER_SCALE: f32 = 0.95;
    pub const DIALOG_OPEN_SCALE: f32 = 1.0;
}

/// Presets de sombra do Tailwind 4 usados pelo Onix.
pub mod shadow_tokens {
    use gpui_kit::{BoxShadow, Hsla, point, px};

    pub const NONE: [BoxShadow; 0] = [];
    pub const XS: [BoxShadow; 1] = [layer(1.0, 2.0, 0.0, 0.05)];
    pub const SM: [BoxShadow; 2] = [layer(1.0, 3.0, 0.0, 0.1), layer(1.0, 2.0, -1.0, 0.1)];
    pub const MD: [BoxShadow; 2] = [layer(4.0, 6.0, -1.0, 0.1), layer(2.0, 4.0, -2.0, 0.1)];
    pub const LG: [BoxShadow; 2] = [layer(10.0, 15.0, -3.0, 0.1), layer(4.0, 6.0, -4.0, 0.1)];

    const fn layer(y: f32, blur: f32, spread: f32, opacity: f32) -> BoxShadow {
        BoxShadow {
            inset: false,
            color: Hsla {
                h: 0.0,
                s: 0.0,
                l: 0.0,
                a: opacity,
            },
            offset: point(px(0.0), px(y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
        }
    }
}
