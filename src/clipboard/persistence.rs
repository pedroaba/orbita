use std::path::PathBuf;

use async_channel::Sender;
use gpui_kit::{App, AsyncApp, Task};

use crate::telemetry;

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
                let _operation = telemetry::Operation::start("clipboard.initialize");
                load_initial(database_path())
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
                    let _operation = telemetry::Operation::start(operation_name(&event));
                    let result = execute(&mut storage, event);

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

// Only these static operation names and failure codes may enter telemetry.
// Never record the event, item, SQL error, copied text, or content hash.
fn operation_name(event: &ClipboardEvent) -> &'static str {
    match event {
        ClipboardEvent::TextCaptured(_) => "clipboard.save_text",
        ClipboardEvent::TogglePin(_) => "clipboard.toggle_pin",
        ClipboardEvent::Delete(_) => "clipboard.delete",
        ClipboardEvent::Restore(_) => "clipboard.restore",
        ClipboardEvent::Touch(_) => "clipboard.touch",
        ClipboardEvent::Reload => "clipboard.reload",
    }
}

fn observe<T>(
    operation: &'static str,
    code: &'static str,
    result: Result<T, String>,
) -> Result<T, String> {
    match &result {
        Ok(_) => tracing::info!(
            operation,
            outcome = "success",
            "clipboard.operation.completed"
        ),
        Err(_) => telemetry::error(operation, code),
    }
    result
}

fn load_initial(path: Result<PathBuf, String>) -> Result<(Storage, Vec<ClipItem>), String> {
    let result = (|| {
        let storage = Storage::open(&path?)?;
        let items = storage.load_items()?;
        Ok((storage, items))
    })();
    observe("clipboard.initialize", "initial_load_failed", result)
}

fn execute(storage: &mut Option<Storage>, event: ClipboardEvent) -> Result<Vec<ClipItem>, String> {
    let operation = operation_name(&event);
    let result = (|| {
        if storage.is_none() {
            *storage = Some(Storage::open(&database_path()?)?);
        }
        let database = storage.as_mut().expect("storage was opened");
        match event {
            ClipboardEvent::TextCaptured(text) => database.save_text(&text),
            ClipboardEvent::TogglePin(id) => database.toggle_pin(id),
            ClipboardEvent::Delete(item) => database.delete(item.id),
            ClipboardEvent::Restore(item) => database.restore(&item),
            ClipboardEvent::Touch(id) => database.touch(id),
            ClipboardEvent::Reload => Ok(()),
        }?;
        database.load_items()
    })();
    observe(operation, "persistence_failed", result)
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

fn report_error(_error: String, cx: &mut AsyncApp) {
    eprintln!("Não foi possível atualizar o histórico da clipboard.");

    cx.update(|cx| {
        let history = cx.global_mut::<ClipboardHistory>();

        history.loading = false;
        history.error = Some("Não foi possível acessar o histórico. Tente novamente.".to_owned());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use opentelemetry::{
        Context,
        trace::{TraceContextExt, Tracer, TracerProvider},
    };
    use opentelemetry_sdk::trace::SdkTracerProvider;
    use serde_json::Value;

    fn in_span<T>(provider: &SdkTracerProvider, name: &'static str, run: impl FnOnce() -> T) -> T {
        let context = Context::current_with_span(provider.tracer("orbita").start(name));
        let _guard = context.clone().attach();
        let result = run();
        context.span().end();
        result
    }

    fn assert_correlated(records: &[Value], name: &str, error: bool) {
        let log = records
            .iter()
            .find(|r| {
                r["kind"] == "log"
                    && (r["attributes"]["operation"] == name
                        || r["attributes"]["error.title"] == name)
            })
            .unwrap();
        let span = records
            .iter()
            .find(|r| r["kind"] == "span" && r["name"] == name)
            .unwrap();
        assert_eq!(log["trace_id"], span["trace_id"]);
        assert_eq!(log["span_id"], span["span_id"]);
        assert!(span["duration_ms"].as_f64().unwrap() >= 0.0);
        assert_eq!(log["severity"] == "ERROR", error);
        assert_eq!(span["status"].as_str().unwrap().starts_with("Error"), error);
    }

    #[test]
    fn persists_and_reports_each_command_without_copied_content() {
        let dir = tempfile::tempdir().unwrap();
        let private_text = "PRIVATE clipboard token 🪐";
        let records = telemetry::collect_test_records(|provider| {
            let (database, _) = in_span(provider, "clipboard.initialize", || {
                load_initial(Ok(dir.path().join("history.db")))
            })
            .unwrap();
            let mut storage = Some(database);
            let saved = in_span(provider, "clipboard.save_text", || {
                execute(
                    &mut storage,
                    ClipboardEvent::TextCaptured(private_text.into()),
                )
            })
            .unwrap();
            assert_eq!(saved[0].content, private_text);
            let item = saved[0].clone();
            for event in [
                ClipboardEvent::TogglePin(item.id),
                ClipboardEvent::Touch(item.id),
                ClipboardEvent::Delete(item.clone()),
                ClipboardEvent::Restore(item),
                ClipboardEvent::Reload,
            ] {
                in_span(provider, operation_name(&event), || {
                    execute(&mut storage, event)
                })
                .unwrap();
            }
        });
        for name in [
            "initialize",
            "save_text",
            "toggle_pin",
            "touch",
            "delete",
            "restore",
            "reload",
        ] {
            assert_correlated(&records, &format!("clipboard.{name}"), false);
        }
        let serialized = serde_json::to_string(&records).unwrap();
        assert!(!serialized.contains(private_text));
        assert!(!serialized.contains("content_hash"));
        assert!(
            records
                .iter()
                .all(|r| r["service.name"] == "orbita" && r["scope"] == "orbita")
        );
    }

    #[test]
    fn reports_initial_and_command_failures_with_only_static_codes() {
        let dir = tempfile::tempdir().unwrap();
        let private_error = "PRIVATE path or SQL payload";
        let records = telemetry::collect_test_records(|provider| {
            assert!(
                in_span(provider, "clipboard.initialize", || load_initial(Err(
                    private_error.into()
                )))
                .is_err()
            );
            let path = dir.path().join("history.db");
            let mut storage = Some(Storage::open(&path).unwrap());
            // Force a real SQL failure after initialization without touching user data.
            rusqlite::Connection::open(&path)
                .unwrap()
                .execute_batch("DROP TABLE clips")
                .unwrap();
            assert!(
                in_span(provider, "clipboard.save_text", || execute(
                    &mut storage,
                    ClipboardEvent::TextCaptured(private_error.into())
                ))
                .is_err()
            );
        });
        assert_correlated(&records, "clipboard.initialize", true);
        assert_correlated(&records, "clipboard.save_text", true);
        let serialized = serde_json::to_string(&records).unwrap();
        assert!(serialized.contains("initial_load_failed"));
        assert!(serialized.contains("persistence_failed"));
        assert!(!serialized.contains(private_error));
        assert!(!serialized.contains("no such table"));
    }
}
