use std::{cell::Cell, mem};

use objc2::{
    MainThreadMarker, ffi,
    runtime::{AnyObject, AnyProtocol, Bool, Imp, Sel},
    sel,
};
use objc2_app_kit::{
    NSAlert, NSAlertSecondButtonReturn, NSAlertStyle, NSApplication, NSApplicationTerminateReply,
};
use objc2_foundation::NSString;

type TerminationCallback = unsafe extern "C-unwind" fn(
    *const AnyObject,
    Sel,
    &NSApplication,
) -> NSApplicationTerminateReply;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum EditorState {
    #[default]
    Ready,
    Unsaved,
    Busy,
}

thread_local! {
    static INSTALLED: Cell<bool> = const { Cell::new(false) };
    static CAPTURE_BUSY: Cell<bool> = const { Cell::new(false) };
    static EDITOR: Cell<EditorState> = const { Cell::new(EditorState::Ready) };
    static CONFIRMING: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn install() {
    let installed = install_delegate_method();
    INSTALLED.set(installed);
    if !installed {
        tracing::warn!("Não foi possível instalar a confirmação de saída nativa.");
    }
}

fn install_delegate_method() -> bool {
    let Some(marker) = MainThreadMarker::new() else {
        return false;
    };
    let app = NSApplication::sharedApplication(marker);
    let Some(delegate) = app.delegate() else {
        return false;
    };
    let object: &AnyObject = delegate.as_ref();
    let class = object.class();
    let selector = sel!(applicationShouldTerminate:);
    let Some(protocol) = AnyProtocol::get(c"NSApplicationDelegate") else {
        return false;
    };
    // GPUI exposes a notification after AppKit has committed to quitting. Add
    // the optional decision method to its existing delegate so AppKit can ask
    // first. Preserve the delegate's identity and any implementation it has.
    if class.instance_method(selector).is_some() {
        return false;
    }
    let signature =
        unsafe { ffi::protocol_getMethodDescription(protocol, selector, Bool::NO, Bool::YES) };
    if signature.types.is_null() {
        return false;
    }
    // The callback uses the ABI declared by NSApplicationDelegate for this
    // selector. class_addMethod leaves existing implementations untouched.
    let implementation = unsafe { mem::transmute::<TerminationCallback, Imp>(should_terminate) };
    if !unsafe {
        ffi::class_addMethod(
            std::ptr::from_ref(class).cast_mut(),
            selector,
            implementation,
            signature.types,
        )
    }
    .as_bool()
    {
        return false;
    }
    // AppKit caches which optional delegate methods the current object has.
    app.setDelegate(None);
    app.setDelegate(Some(&delegate));
    true
}

unsafe extern "C-unwind" fn should_terminate(
    _: *const AnyObject,
    _: Sel,
    app: &NSApplication,
) -> NSApplicationTerminateReply {
    use NSApplicationTerminateReply as Reply;

    if CAPTURE_BUSY.get() || CONFIRMING.get() {
        return Reply::TerminateCancel;
    }
    match EDITOR.get() {
        EditorState::Busy => Reply::TerminateCancel,
        EditorState::Ready => Reply::TerminateNow,
        EditorState::Unsaved => {
            let Some(marker) = MainThreadMarker::new() else {
                return Reply::TerminateCancel;
            };
            CONFIRMING.set(true);
            app.activate();
            let alert = NSAlert::new(marker);
            alert.setAlertStyle(NSAlertStyle::Warning);
            alert.setMessageText(&NSString::from_str("Sair do Órbita?"));
            alert.setInformativeText(&NSString::from_str(
                "A versão atual da captura ainda não foi copiada nem salva.",
            ));
            alert.addButtonWithTitle(&NSString::from_str("Cancelar"));
            alert.addButtonWithTitle(&NSString::from_str("Descartar"));
            let discard = alert.runModal() == NSAlertSecondButtonReturn;
            CONFIRMING.set(false);
            if discard {
                Reply::TerminateNow
            } else {
                Reply::TerminateCancel
            }
        }
    }
}

pub(super) fn is_installed() -> bool {
    INSTALLED.get()
}

pub(super) fn set_capture_busy(busy: bool) {
    CAPTURE_BUSY.set(busy);
}

pub(super) fn confirming() -> bool {
    CONFIRMING.get()
}

pub(super) fn set_editor(state: EditorState) {
    EDITOR.set(state);
}
