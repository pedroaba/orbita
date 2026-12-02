use gpui::{Context, Window};

use super::Editor;
use crate::captures::{clipboard, png};

impl Editor {
    pub(super) fn export(&mut self, save: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.confirming {
            return;
        }
        #[cfg(target_os = "macos")]
        tracing::info!(save, "export.requested");
        let original = self.capture.original.clone();
        let annotations: Vec<_> = self.capture.document.annotations().cloned().collect();
        #[cfg(target_os = "macos")]
        let chooser = save.then(super::save_dialog::select_png);
        #[cfg(not(target_os = "macos"))]
        let chooser = save.then(|| {
            let directory = dirs::picture_dir().unwrap_or_else(std::env::temp_dir);
            let selection = cx.prompt_for_new_path(&directory, Some("Captura.png"));
            async move {
                match selection.await {
                    Ok(result) => result.map_err(|error| error.to_string()),
                    Err(_) => Ok(None),
                }
            }
        });

        self.busy = true;
        self.draft = None;
        self.info("Exportando PNG…");
        cx.notify();

        let executor = cx.background_executor().clone();
        let view = cx.entity().downgrade();
        window
            .spawn(cx, async move |cx| {
                #[cfg(target_os = "macos")]
                let trace = {
                    let _operation = crate::captures::telemetry::Operation::start("export.png");
                    crate::captures::telemetry::current_context()
                };
                let result = async {
                    let path = match chooser {
                        Some(chooser) => match chooser.await? {
                            Some(path) => Some(path),
                            None => return Ok(Export::Cancelled),
                        },
                        None => None,
                    };
                    #[cfg(target_os = "macos")]
                    let worker_trace = trace.clone();
                    executor
                        .spawn(async move {
                            #[cfg(target_os = "macos")]
                            let _parent = worker_trace.attach();
                            #[cfg(target_os = "macos")]
                            let _operation =
                                crate::captures::telemetry::Operation::start("export.render");
                            let bytes = png::render(&original, &annotations)?;
                            match path {
                                Some(path) => {
                                    png::save(&path, &bytes)?;
                                    Ok(Export::Saved)
                                }
                                None => Ok(Export::Copy(bytes)),
                            }
                        })
                        .await
                }
                .await;
                #[cfg(target_os = "macos")]
                let _parent = trace.attach();
                #[cfg(target_os = "macos")]
                let _operation = crate::captures::telemetry::Operation::start("export.finish");
                let _ = cx.update(|_, cx| {
                    view.update(cx, |editor, cx| {
                        editor.busy = false;
                        match result.and_then(|export| match export {
                            Export::Cancelled => Ok(None),
                            Export::Saved => Ok(Some("PNG salvo.")),
                            Export::Copy(bytes) => {
                                clipboard::copy(&bytes).map(|()| Some("PNG copiado."))
                            }
                        }) {
                            Ok(None) => editor.status = None,
                            Ok(Some(message)) => {
                                editor.capture.document.mark_exported();
                                #[cfg(target_os = "macos")]
                                tracing::info!(message, "export.succeeded");
                                editor.info(message);
                            }
                            Err(error) => {
                                #[cfg(target_os = "macos")]
                                crate::captures::telemetry::error("Exportação do RSX", &error);
                                editor.error(error);
                            }
                        }
                        cx.notify();
                    })
                });
            })
            .detach();
    }
}

enum Export {
    Cancelled,
    Saved,
    Copy(Vec<u8>),
}
