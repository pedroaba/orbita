use std::{io::Write, path::Path};

use gpui_kit::Result;
use objc2_app_kit::{NSPasteboard, NSPasteboardTypePNG};
use serde_json::{Value, json};

use super::{
    capture::{self, CaptureMode, Storage},
    clipboard,
    document::{Annotation, Document, Point, Style, Tool},
    permission, png,
};

pub(crate) fn run_flag(args: &[std::ffi::OsString]) -> Option<Result<()>> {
    let flag = args.get(1)?.to_str()?;
    match flag {
        "--rsx-permission-status" => {
            println!(
                "Gravação de Tela (Órbita): {}",
                if permission::preflight() {
                    "autorizada"
                } else {
                    "bloqueada"
                }
            );
            Some(Ok(()))
        }
        "--rsx-capture-access-diagnostics" => Some(
            args.get(2)
                .map(Path::new)
                .ok_or_else(|| std::io::Error::other("Informe o caminho do relatório JSON.").into())
                .and_then(access),
        ),
        "--rsx-diagnostics" => Some(
            args.get(2)
                .map(Path::new)
                .ok_or_else(|| {
                    std::io::Error::other("Informe a pasta para o diagnóstico sintético.").into()
                })
                .and_then(synthetic),
        ),
        _ => None,
    }
}

fn access(output: &Path) -> Result<()> {
    let granted = permission::preflight();
    let captures: Vec<Value> = if granted {
        let storage = Storage::open().map_err(std::io::Error::other)?;
        (0..2)
            .map(|_| match capture::run(CaptureMode::Screen, &storage.root) {
                Ok(Some(bytes)) => match png::preview(&bytes) {
                    Ok((_, (width, height))) => {
                        json!({"status": "success", "width": width, "height": height})
                    }
                    Err(error) => json!({"status": "error", "error": error}),
                },
                Ok(None) => json!({"status": "cancelled"}),
                Err(error) => json!({"status": "error", "error": error}),
            })
            .collect()
    } else {
        Vec::new()
    };
    let executable = std::env::current_exe()?;
    let report = json!({ "granted": granted, "permission_requests": 0, "captures": captures, "bundle_identifier": permission::bundle_identifier(), "executable": executable });
    let directory = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer_pretty(file.as_file_mut(), &report)?;
    file.write_all(b"\n")?;
    file.persist(output)?;
    Ok(())
}

fn synthetic(output: &Path) -> Result<()> {
    std::fs::create_dir_all(output)?;
    let (width, height) = (3840, 2160);
    let base = image::RgbaImage::from_fn(width, height, |x, y| {
        let marker = match (x, y) {
            (0, 0) => [255, 0, 0, 255],
            (3839, 0) => [0, 255, 0, 255],
            (0, 2159) => [0, 0, 255, 255],
            (3839, 2159) => [0, 0, 0, 0],
            _ => [223, 230, 240, 255],
        };
        image::Rgba(marker)
    });
    let mut original = std::io::Cursor::new(Vec::new());
    base.write_to(&mut original, image::ImageFormat::Png)?;
    let original = original.into_inner();

    let mut doc = Document::new(width.into(), height.into());
    for (tool, points) in [
        (Tool::Arrow, [(330., 200.), (1300., 400.), (1800., 600.)]),
        (
            Tool::Rectangle,
            [(700., 650.), (1500., 800.), (2700., 1400.)],
        ),
        (
            Tool::Freehand,
            [(460., 1680.), (1100., 1800.), (2000., 1600.)],
        ),
    ] {
        let mut points = points.into_iter().map(|(x, y)| Point::new(x, y));
        let mut shape = Annotation::new(
            tool,
            Style {
                width: 12.,
                ..Default::default()
            },
            points.next().unwrap(),
        );
        for point in points {
            shape.update(point);
        }
        doc.push(shape);
    }
    doc.mark_exported();
    doc.undo();
    ensure(doc.needs_export(), "Estado de exportação após desfazer")?;
    doc.redo();
    ensure(!doc.needs_export(), "Estado de exportação após refazer")?;
    let annotations: Vec<_> = doc.annotations().cloned().collect();
    let output_png = png::render(&original, &annotations).map_err(std::io::Error::other)?;
    let exported = image::load_from_memory(&output_png)?.into_rgba8();
    ensure(
        exported.dimensions() == (width, height),
        "Resolução original",
    )?;
    for (x, y) in [(0, 0), (3839, 0), (0, 2159), (3839, 2159)] {
        ensure(
            exported.get_pixel(x, y) == base.get_pixel(x, y),
            "Orientação e transparência do PNG",
        )?;
    }
    ensure(
        exported.get_pixel(700, 900) != base.get_pixel(700, 900),
        "Posição do retângulo",
    )?;

    let board = NSPasteboard::pasteboardWithUniqueName();
    let copied = clipboard::copy_to(&board, &output_png).and_then(|()| {
        let data = board.dataForType(unsafe { NSPasteboardTypePNG });
        if data.is_some_and(|data| data.to_vec() == output_png) {
            Ok(())
        } else {
            Err("A área de transferência privada não devolveu o mesmo PNG.".into())
        }
    });
    // AppKit publishes this selector for releasing a uniquely named pasteboard.
    unsafe {
        let _: () = objc2::msg_send![&*board, releaseGlobally];
    }
    copied.map_err(std::io::Error::other)?;
    png::save(&output.join("annotated-4k.png"), &output_png).map_err(std::io::Error::other)?;
    println!(
        "RSX: PNG 4K, orientação, alfa, anotações, histórico e clipboard privado verificados."
    );
    Ok(())
}

fn ensure(condition: bool, check: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("Falha no diagnóstico: {check}")).into())
    }
}
