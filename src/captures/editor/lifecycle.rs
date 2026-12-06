use gpui_kit::{Context, PromptLevel, Window};

use super::Editor;

impl Editor {
    #[cfg(target_os = "macos")]
    pub(in crate::captures) fn termination_state(
        &self,
    ) -> crate::captures::termination::EditorState {
        use crate::captures::termination::EditorState;

        if self.busy || self.confirming {
            EditorState::Busy
        } else if self.capture.document.needs_export() {
            EditorState::Unsaved
        } else {
            EditorState::Ready
        }
    }

    pub(in crate::captures) fn request_quit(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.confirm("Sair do Órbita?", window, cx, |_, _, cx| cx.quit()) {
            cx.quit();
        }
    }

    pub(super) fn request_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.confirm("Fechar a janela do RSX?", window, cx, |_, window, _| {
            window.remove_window()
        })
    }

    fn confirm(
        &mut self,
        title: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
        proceed: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> bool {
        if self.busy || self.confirming {
            return false;
        }
        if !self.capture.document.needs_export() {
            return true;
        }
        window.activate_window();
        cx.activate(true);
        self.confirming = true;
        cx.notify();
        let choice = window.prompt(
            PromptLevel::Warning,
            title,
            Some("A versão atual da captura ainda não foi copiada nem salva."),
            &["Cancelar", "Descartar"],
            cx,
        );
        let view = cx.entity().downgrade();
        window
            .spawn(cx, async move |cx| {
                let discard = choice.await == Ok(1);
                let _ = cx.update(|window, cx| {
                    view.update(cx, |editor, cx| {
                        editor.confirming = false;
                        cx.notify();
                        if discard {
                            proceed(editor, window, cx);
                        }
                    })
                });
            })
            .detach();
        false
    }

    #[cfg(target_os = "macos")]
    pub(in crate::captures) fn request_replacement(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        start: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + Copy + 'static,
    ) {
        if self.confirm("Substituir a captura atual?", window, cx, start) {
            start(self, window, cx);
        }
    }

    #[cfg(target_os = "macos")]
    pub(in crate::captures) fn capture_started(&mut self, cx: &mut Context<Self>) {
        self.busy = true;
        self.draft = None;
        cx.notify();
    }

    #[cfg(target_os = "macos")]
    pub(in crate::captures) fn capture_finished(
        &mut self,
        result: Option<(super::Capture, Result<String, String>)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = false;
        if let Some((capture, copied)) = result {
            let previous = std::mem::replace(&mut self.capture, capture);
            self.style = super::Style::default();
            self.tool = super::Tool::Arrow;
            self.color_open = false;
            let color = self.style.color;
            self.color_picker
                .update(cx, |picker, cx| picker.reset(color, window, cx));
            let _ = window.drop_image(previous.preview);
            self.set_zoom(super::Zoom::Fit, cx);
            match copied {
                Ok(message) => self.info(message),
                Err(error) => self.error(error),
            }
        }
        cx.notify();
    }
}
