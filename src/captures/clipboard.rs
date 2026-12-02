#[cfg(target_os = "macos")]
use objc2_app_kit::{NSPasteboard, NSPasteboardTypePNG};

#[cfg(target_os = "macos")]
pub(super) fn copy(bytes: &[u8]) -> Result<(), String> {
    copy_to(&NSPasteboard::generalPasteboard(), bytes)
}

#[cfg(not(target_os = "macos"))]
pub(super) fn copy(_: &[u8]) -> Result<(), String> {
    Err("A exportação para a área de transferência está disponível no macOS.".into())
}

#[cfg(target_os = "macos")]
pub(super) fn copy_to(pasteboard: &NSPasteboard, bytes: &[u8]) -> Result<(), String> {
    let data = objc2_foundation::NSData::with_bytes(bytes);
    pasteboard.clearContents();
    if pasteboard.setData_forType(Some(&data), unsafe { NSPasteboardTypePNG }) {
        Ok(())
    } else {
        Err("Não foi possível copiar o PNG para a área de transferência.".into())
    }
}
