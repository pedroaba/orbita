//! Thumbnail URLs come from Graph; CDN downloads never receive the bearer token.
use super::{Failure, Service, http};
use gpui_kit::RenderImage;
use serde::Deserialize;
use std::sync::Arc;

#[derive(Deserialize)]
struct Thumbnails {
    value: Vec<ThumbnailSet>,
}
#[derive(Deserialize)]
struct ThumbnailSet {
    large: Option<Thumbnail>,
    medium: Option<Thumbnail>,
}
#[derive(Deserialize)]
struct Thumbnail {
    url: String,
}

const PREVIEW_ERROR: &str = "Não foi possível carregar a prévia. Tente novamente.";
const MAX_BYTES: usize = 8 * 1024 * 1024;

impl Service {
    pub fn preview(
        self: &Arc<Self>,
        item: String,
    ) -> async_channel::Receiver<Result<Option<Arc<RenderImage>>, Failure>> {
        let (sender, receiver) = async_channel::bounded(1);
        let service = self.clone();
        self.runtime.spawn(async move {
            let Ok(_permit) = service.preview_slots.acquire().await else {
                return;
            };
            if sender.is_closed() {
                return;
            }
            let result = tokio::select! {
                _ = sender.closed() => return,
                result = service.fetch_preview(&item) => result,
            };
            let _ = sender.send(result).await;
        });
        receiver
    }
    async fn fetch_preview(&self, item: &str) -> Result<Option<Arc<RenderImage>>, Failure> {
        let client = http::client().map_err(super::graph_failure)?;
        let (token, endpoint) = {
            let mut state = self.state.lock().await;
            let token = Self::token(&mut state, false).await?;
            let drive = state.drive.as_deref().ok_or(PREVIEW_ERROR.to_owned())?;
            let mut endpoint =
                url::Url::parse(http::GRAPH).map_err(|_| PREVIEW_ERROR.to_owned())?;
            endpoint
                .path_segments_mut()
                .map_err(|_| PREVIEW_ERROR.to_owned())?
                .extend(["drives", drive, "items", item, "thumbnails"]);
            (token, endpoint)
        };
        // Do not hold the session lock during thumbnail network requests.
        let thumbnails: Thumbnails = match http::get(&client, &token, endpoint.as_str()).await {
            Err(http::GraphError::Unauthorized) => {
                let token = {
                    let mut state = self.state.lock().await;
                    Self::token(&mut state, true).await?
                };
                let result = http::get(&client, &token, endpoint.as_str()).await;
                if matches!(result, Err(http::GraphError::Unauthorized)) {
                    let mut state = self.state.lock().await;
                    state.session = None;
                    state.drive = None;
                    let _ = super::credentials::remove().await;
                }
                result.map_err(super::graph_failure)?
            }
            result => result.map_err(super::graph_failure)?,
        };
        let Some(url) = thumbnails
            .value
            .into_iter()
            .find_map(|set| set.large.or(set.medium).map(|thumb| thumb.url))
        else {
            return Ok(None);
        };
        let bytes = download(&client, &url)
            .await
            .map_err(|_| PREVIEW_ERROR.to_owned())?;
        let image = tokio::task::spawn_blocking(move || decode(&bytes))
            .await
            .map_err(|_| PREVIEW_ERROR.to_owned())?
            .map_err(|_| PREVIEW_ERROR.to_owned())?;
        Ok(Some(image))
    }
}

fn preview_url(value: &str) -> Result<url::Url, ()> {
    let url = url::Url::parse(value).map_err(|_| ())?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || !matches!(url.host(), Some(url::Host::Domain(host)) if host.contains('.') && !host.ends_with(".localhost"))
    {
        return Err(());
    }
    Ok(url)
}
async fn download(client: &reqwest::Client, value: &str) -> Result<Vec<u8>, ()> {
    let mut url = preview_url(value)?;
    for _ in 0..4 {
        // The Graph client has redirects disabled; validate every CDN hop.
        let mut response = client.get(url.clone()).send().await.map_err(|_| ())?;
        if response.status().is_redirection() {
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .ok_or(())?
                .to_str()
                .map_err(|_| ())?;
            url = preview_url(url.join(location).map_err(|_| ())?.as_str())?;
            continue;
        }
        if !response.status().is_success()
            || response
                .content_length()
                .is_some_and(|size| size > MAX_BYTES as u64)
        {
            return Err(());
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| ())? {
            if bytes.len() + chunk.len() > MAX_BYTES {
                return Err(());
            }
            bytes.extend_from_slice(&chunk);
        }
        return Ok(bytes);
    }
    Err(())
}
fn decode(bytes: &[u8]) -> Result<Arc<RenderImage>, ()> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| ())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(32 * 1024 * 1024);
    reader.limits(limits);
    let mut pixels = reader
        .decode()
        .map_err(|_| ())?
        .thumbnail(800, 600)
        .into_rgba8();
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Ok(Arc::new(RenderImage::new([image::Frame::new(pixels)])))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cdn_urls_require_https_and_cannot_embed_credentials_or_local_addresses() {
        for url in [
            "http://files.1drv.com/thumbnail",
            "https://127.0.0.1/a",
            "https://localhost/a",
            "https://x.localhost/a",
            "https://user:secret@files.1drv.com/a",
        ] {
            assert!(preview_url(url).is_err());
        }
        assert!(preview_url("https://example.files.1drv.com/image.jpg?auth=opaque").is_ok());
    }
    #[test]
    fn corrupt_images_fail_without_reaching_the_ui() {
        assert!(decode(b"invalid image").is_err());
    }
    #[test]
    fn decodes_png_and_jpeg_thumbnails() {
        for format in [image::ImageFormat::Png, image::ImageFormat::Jpeg] {
            let image = image::DynamicImage::new_rgb8(16, 16);
            let mut bytes = std::io::Cursor::new(Vec::new());
            image.write_to(&mut bytes, format).unwrap();
            assert!(decode(bytes.get_ref()).is_ok());
        }
    }
}
