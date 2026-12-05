use std::path::PathBuf;

use async_channel::Sender;
use gpui::{App, AsyncApp, Task};

use super::{ClipboardHistory, event::ClipboardEvent, item::ClipItem, storage::Storage};

pub(super) fn start(cx: &mut App) -> (Sender<ClipboardEvent>, Task<()>) {
    let (sender, receiver) = async_channel::bounded(64);
    let (finished, completion) = async_channel::bounded::<()>(1);
    let executor = cx.background_executor().clone();

    let closing = sender.clone();

    cx.on_app_quit(move |_| {
        closing.close();

        let completion = completion.clone();

        async move {
            // O fechamento da fila permite terminar as gravações já recebidas.
            let _ = completion.recv().await;
        }
    })
    .detach();

    let worker = cx.spawn(async move |cx| {
        // Fechar este canal também sinaliza a conclusão em caso de erro inicial.
        let _finished = finished;

        let loaded = executor
            .spawn(async move {
                let path = database_path()?;
                let storage = Storage::open(&path)?;
                let items = storage.load_items()?;

                Ok::<_, String>((storage, items))
            })
            .await;

        let mut storage = match loaded {
            Ok((storage, items)) => {
                publish(items, cx);
                Some(storage)
            }
            Err(error) => {
                report_error(error, cx);
                None
            }
        };

        while let Ok(event) = receiver.recv().await {
            let undo = match &event {
                ClipboardEvent::Delete(item) => Some(Some(item.clone())),
                ClipboardEvent::Restore(_) => Some(None),
                _ => None,
            };

            let (next_storage, result) = executor
                .spawn(async move {
                    if storage.is_none() {
                        match database_path().and_then(|path| Storage::open(&path)) {
                            Ok(opened) => storage = Some(opened),
                            Err(error) => return (None, Err(error)),
                        }
                    }

                    let database = storage.as_mut().expect("storage was opened");

                    let result = match event {
                        ClipboardEvent::TextCaptured(text) => database.save_text(&text),
                        ClipboardEvent::TogglePin(id) => database.toggle_pin(id),
                        ClipboardEvent::Delete(item) => database.delete(item.id),
                        ClipboardEvent::Restore(item) => database.restore(&item),
                        ClipboardEvent::Touch(id) => database.touch(id),
                        ClipboardEvent::Reload => Ok(()),
                    }
                    .and_then(|()| database.load_items());

                    (storage, result)
                })
                .await;

            storage = next_storage;

            match result {
                Ok(items) => {
                    publish(items, cx);

                    if let Some(deleted) = undo {
                        cx.update(|cx| cx.global_mut::<ClipboardHistory>().deleted = deleted);
                    }
                }
                Err(error) => report_error(error, cx),
            }
        }
    });

    (sender, worker)
}

fn database_path() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("ORBITA_CLIPBOARD_DB") {
        return Ok(PathBuf::from(path));
    }

    let data =
        dirs::data_dir().ok_or_else(|| "Diretório de dados do usuário indisponível.".to_owned())?;

    Ok(data.join("Orbita").join("clipx").join("history.db"))
}

fn publish(items: Vec<ClipItem>, cx: &mut AsyncApp) {
    cx.update(|cx| {
        let history = cx.global_mut::<ClipboardHistory>();

        history.replace(items);
    });
}

fn report_error(error: String, cx: &mut AsyncApp) {
    eprintln!("Não foi possível atualizar o histórico da clipboard: {error}");

    cx.update(|cx| {
        let history = cx.global_mut::<ClipboardHistory>();

        history.loading = false;
        history.error = Some("Não foi possível acessar o histórico. Tente novamente.".to_owned());
    });
}
