use std::borrow::Cow;

use gpui::{AssetSource, SharedString};
use rust_embed::RustEmbed;

pub(crate) const ORBITA_LOGO: &str = "brand/orbita.png";
pub(crate) const ORBITA_LOGO_BYTES: &[u8] = include_bytes!("../assets/brand/orbita.png");

#[derive(RustEmbed)]
#[folder = "assets/onix/icons/fluent/16/regular/"]
pub(crate) struct AppAssets;

#[derive(RustEmbed)]
#[folder = "assets/background/"]
#[prefix = "background/"]
struct BackgroundAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path == ORBITA_LOGO {
            return Ok(Some(Cow::Borrowed(ORBITA_LOGO_BYTES)));
        }
        Ok(Self::get(path)
            .or_else(|| BackgroundAssets::get(path))
            .map(|asset| asset.data))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Self::iter()
            .chain(BackgroundAssets::iter())
            .chain([Cow::Borrowed(ORBITA_LOGO)])
            .filter(|name| name.starts_with(path))
            .map(|name| SharedString::from(name.into_owned()))
            .collect())
    }
}
