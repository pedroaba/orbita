use std::{borrow::Cow, io::Cursor};

use gpui_kit::{AssetSource, SharedString};
use rust_embed::RustEmbed;

pub(crate) const ORBITA_LOGO: &str = "brand/orbita.png";
pub(crate) const THEME_LIGHT: &str = "images/theme-light.png";
pub(crate) const THEME_DARK: &str = "images/theme-dark.png";
pub(crate) const THEME_SYSTEM: &str = "images/theme-system.png";
pub(crate) const DRIX_EMPTY_LIGHT: &str = "images/drix-empty-light.svg";
pub(crate) const DRIX_EMPTY_DARK: &str = "images/drix-empty-dark.svg";

pub(crate) const ORBITA_LOGO_BYTES: &[u8] = include_bytes!("../assets/brand/orbita.png");

/// Use a prefiltered image at the display's physical resolution. Sampling the
/// full-size logo directly at 26 logical pixels aliases its curved edges.
pub(crate) fn sidebar_logo(scale_factor: f32) -> SharedString {
    let pixels = (26.0 * scale_factor).round().clamp(26.0, 208.0) as u32;
    format!("brand/orbita-sidebar-{pixels}.png").into()
}

#[derive(RustEmbed)]
#[folder = "assets/onix/icons/fluent/16/regular/"]
pub(crate) struct AppAssets;

#[derive(RustEmbed)]
#[folder = "assets/background/"]
#[prefix = "background/"]
struct BackgroundAssets;

#[derive(RustEmbed)]
#[folder = "assets/images/"]
#[prefix = "images/"]
#[include = "*.png"]
#[include = "drix-empty-*.svg"]
#[include = "drix-details-*.svg"]
struct ImageAssets;

#[derive(RustEmbed)]
#[folder = "assets/onix/icons/fluent/files/96/color/"]
#[prefix = "file-icons/"]
#[include = "pdf.svg"]
#[include = "docx.svg"]
#[include = "xlsx.svg"]
#[include = "zip.svg"]
#[include = "photo.svg"]
#[include = "video.svg"]
#[include = "txt.svg"]
struct FileIconAssets;

#[derive(RustEmbed)]
#[folder = "assets/onix/icons/brands/"]
#[prefix = "provider-icons/"]
#[include = "*.svg"]
#[include = "*.png"]
struct ProviderIconAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        if path == ORBITA_LOGO {
            return Ok(Some(Cow::Borrowed(ORBITA_LOGO_BYTES)));
        }
        if let Some(pixels) = path
            .strip_prefix("brand/orbita-sidebar-")
            .and_then(|name| name.strip_suffix(".png"))
            .and_then(|size| size.parse::<u32>().ok())
            .filter(|size| (26..=208).contains(size))
        {
            let logo =
                image::load_from_memory_with_format(ORBITA_LOGO_BYTES, image::ImageFormat::Png)?;
            let resized = logo.resize_exact(pixels, pixels, image::imageops::FilterType::Lanczos3);
            let mut png = Cursor::new(Vec::new());
            resized.write_to(&mut png, image::ImageFormat::Png)?;
            return Ok(Some(Cow::Owned(png.into_inner())));
        }
        Ok(Self::get(path)
            .or_else(|| BackgroundAssets::get(path))
            .or_else(|| FileIconAssets::get(path))
            .or_else(|| ProviderIconAssets::get(path))
            .or_else(|| match path {
                THEME_LIGHT
                | THEME_DARK
                | THEME_SYSTEM
                | DRIX_EMPTY_LIGHT
                | DRIX_EMPTY_DARK
                | "images/drix-details-dark.svg"
                | "images/drix-details-light.svg" => ImageAssets::get(path),
                _ => None,
            })
            .map(|asset| asset.data))
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        Ok(Self::iter()
            .chain(BackgroundAssets::iter())
            .chain(FileIconAssets::iter())
            .chain(ProviderIconAssets::iter())
            .chain(ImageAssets::iter())
            .chain([Cow::Borrowed(ORBITA_LOGO)])
            .filter(|name| name.starts_with(path))
            .map(|name| SharedString::from(name.into_owned()))
            .collect())
    }
}
