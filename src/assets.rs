use std::borrow::Cow;

use gpui::{AssetSource, SharedString};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "assets/onix/icons/fluent/16/regular/"]
pub(crate) struct AppAssets;

#[derive(RustEmbed)]
#[folder = "assets/background/"]
#[prefix = "background/"]
struct BackgroundAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(Self::get(path)
            .or_else(|| BackgroundAssets::get(path))
            .map(|asset| asset.data))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Self::iter()
            .chain(BackgroundAssets::iter())
            .filter(|name| name.starts_with(path))
            .map(|name| SharedString::from(name.into_owned()))
            .collect())
    }
}
