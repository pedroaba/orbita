use std::{io::Write, path::Path, sync::Arc};

use gpui_kit::RenderImage;
use tiny_skia::{Color, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

use super::{
    document::Annotation,
    geometry::{Segment, trace},
};

pub(super) fn preview(bytes: &[u8]) -> Result<(Arc<RenderImage>, (u32, u32)), String> {
    let mut pixels = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|error| format!("Não foi possível decodificar a captura: {error}"))?
        .into_rgba8();
    let dimensions = pixels.dimensions();
    // O GPUI envia os pixels de RenderImage à GPU como BGRA.
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    let image = RenderImage::new([image::Frame::new(pixels)]);
    Ok((Arc::new(image), dimensions))
}

pub(super) fn render(original: &[u8], annotations: &[Annotation]) -> Result<Vec<u8>, String> {
    if annotations.is_empty() {
        return Ok(original.to_vec());
    }
    let mut pixmap = Pixmap::decode_png(original)
        .map_err(|error| format!("Não foi possível decodificar a captura: {error}"))?;
    for annotation in annotations {
        let mut path = PathBuilder::new();
        trace(annotation, |segment| match segment {
            Segment::Move(p) => path.move_to(p.x as f32, p.y as f32),
            Segment::Line(p) => path.line_to(p.x as f32, p.y as f32),
            Segment::Close => path.close(),
        });
        if let Some(path) = path.finish() {
            let [r, g, b, a] = annotation.style.color.map(|channel| channel as f32);
            let mut paint = Paint::default();
            paint.set_color(Color::from_rgba(r, g, b, a).expect("cor da anotação válida"));
            let stroke = Stroke {
                width: annotation.style.width as f32,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }
    pixmap
        .encode_png()
        .map_err(|error| format!("Não foi possível codificar o PNG: {error}"))
}

pub(super) fn save(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let save = || -> std::io::Result<()> {
        let parent = path.parent().ok_or(std::io::ErrorKind::InvalidInput)?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        file.write_all(bytes)?;
        file.as_file().sync_all()?;
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
        {
            file.persist(path)?;
        } else {
            let mut name = path.as_os_str().to_os_string();
            name.push(".png");
            // O seletor só autorizou substituir o caminho que ele retornou.
            file.persist_noclobber(name)?;
        }
        Ok(())
    };
    save().map_err(|error| format!("Não foi possível salvar o PNG: {error}"))
}

pub(super) fn demo() -> Result<Vec<u8>, String> {
    let (width, height) = (960, 540);
    let image = image::RgbaImage::from_fn(width, height, |x, y| {
        let corner = x % (width - 24) < 24 && y % (height - 24) < 24;
        let grid = x % 60 < 2 || y % 60 < 2;
        let pixel = if corner {
            [81, 91, 192, 255]
        } else if grid {
            [196, 201, 218, 255]
        } else {
            [238, 240, 247, 255]
        };
        image::Rgba(pixel)
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    Ok(bytes.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::captures::document::{Document, Point, Style, Tool};

    #[test]
    fn renders_pixels_in_top_left_coordinates_at_original_resolution() {
        let mut source = image::RgbaImage::new(32, 24);
        source.put_pixel(0, 0, image::Rgba([0, 0, 255, 255]));
        let mut bytes = std::io::Cursor::new(Vec::new());
        source
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        let original = bytes.into_inner();
        let (preview, dimensions) = preview(&original).unwrap();
        assert_eq!(dimensions, (32, 24));
        assert_eq!(&preview.as_bytes(0).unwrap()[..4], &[255, 0, 0, 255]);
        let mut doc = Document::new(32., 24.);
        let mut line = Annotation::new(Tool::Arrow, Style::default(), Point::new(4., 5.));
        line.update(Point::new(24., 5.));
        doc.push(line);

        let annotations: Vec<_> = doc.annotations().cloned().collect();
        let png = render(&original, &annotations).unwrap();
        let result = image::load_from_memory(&png).unwrap().into_rgba8();
        assert_eq!(result.dimensions(), (32, 24));
        assert_eq!(result.get_pixel(0, 0).0, [0, 0, 255, 255]);
        assert!(result.get_pixel(8, 5)[0] > 200);
        assert_eq!(result.get_pixel(8, 19)[3], 0);
        doc.undo();
        let annotations: Vec<_> = doc.annotations().cloned().collect();
        assert_eq!(render(&original, &annotations).unwrap(), original);
    }

    #[test]
    fn adding_png_extension_never_overwrites_another_file() {
        let dir = tempfile::tempdir().unwrap();
        let without_extension = dir.path().join("captura");
        let existing = without_extension.with_extension("png");
        std::fs::write(&existing, b"original").unwrap();

        assert!(save(&without_extension, b"replacement").is_err());
        assert_eq!(std::fs::read(&existing).unwrap(), b"original");
    }
}
