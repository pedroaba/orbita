use std::{cell::OnceCell, rc::Rc};

use global_hotkey::GlobalHotKeyManager;

thread_local! {
    // O Carbon instala um único handler para os atalhos de todo o aplicativo.
    static MANAGER: OnceCell<Rc<GlobalHotKeyManager>> = const { OnceCell::new() };
}

pub(crate) fn manager() -> Result<Rc<GlobalHotKeyManager>, String> {
    MANAGER.with(|slot| {
        if let Some(manager) = slot.get() {
            return Ok(Rc::clone(manager));
        }

        let manager = Rc::new(GlobalHotKeyManager::new().map_err(|error| error.to_string())?);

        Ok(Rc::clone(slot.get_or_init(|| manager)))
    })
}
