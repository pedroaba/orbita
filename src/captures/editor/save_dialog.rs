use std::{path::PathBuf, time::SystemTime};

use block2::RcBlock;
use objc2::{MainThreadMarker, class, msg_send, rc::Retained};
use objc2_app_kit::{NSModalResponse, NSModalResponseCancel, NSModalResponseOK, NSSavePanel};
use objc2_foundation::{NSArray, NSString};
use objc2_uniform_type_identifiers::UTTypePNG;

pub(super) async fn select_png() -> Result<Option<PathBuf>, String> {
    let _main_thread =
        MainThreadMarker::new().ok_or("O seletor de arquivos precisa da thread principal.")?;
    // Early AppKit failures can return nil despite the savePanel binding's
    // non-null annotation. Keep the optional return type at the FFI boundary.
    let panel: Option<Retained<NSSavePanel>> = unsafe { msg_send![class!(NSSavePanel), savePanel] };
    let panel = panel.ok_or("O macOS não conseguiu abrir o seletor de arquivos.")?;
    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    panel.setTitle(Some(&NSString::from_str("Salvar captura anotada")));
    panel.setNameFieldStringValue(&NSString::from_str(&format!("RSX-{timestamp}.png")));
    panel.setAllowedContentTypes(&NSArray::from_slice(&[unsafe { UTTypePNG }]));
    panel.setAllowsOtherFileTypes(false);
    panel.setCanCreateDirectories(true);

    let (sender, receiver) = async_channel::bounded(1);
    let handler = RcBlock::new({
        let panel = panel.clone();
        move |response: NSModalResponse| {
            let result = if response == NSModalResponseOK {
                panel
                    .URL()
                    .and_then(|url| url.to_file_path())
                    .map(Some)
                    .ok_or_else(|| "Selecione um destino local para o PNG.".to_owned())
            } else if response == NSModalResponseCancel {
                Ok(None)
            } else {
                Err("O macOS não conseguiu exibir o seletor de arquivos.".to_owned())
            };
            let _ = sender.try_send(result);
        }
    });
    panel.beginWithCompletionHandler(&handler);
    receiver
        .recv()
        .await
        .map_err(|_| "O seletor de arquivos foi interrompido.".to_owned())?
}
