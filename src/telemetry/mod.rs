//! Telemetria local compartilhada do Órbita, adaptada do RSX.
//! Consulte ../captures/LICENSE-RSX.
mod exporter;

#[cfg(test)]
pub(crate) use exporter::collect_test_records;
mod logs;
mod window;

use opentelemetry::{
    Context, KeyValue,
    trace::{TraceContextExt, Tracer},
};
use opentelemetry_sdk::{Resource, logs::SdkLoggerProvider, trace::SdkTracerProvider};
use tracing_subscriber::prelude::*;

pub(crate) use window::{OpenLogs, open};

pub(crate) fn init_ui(cx: &mut gpui_kit::App) {
    cx.on_action(|_: &OpenLogs, cx| open(cx));
}

pub(crate) struct Telemetry {
    logs: SdkLoggerProvider,
    traces: SdkTracerProvider,
}
impl Drop for Telemetry {
    fn drop(&mut self) {
        tracing::info!("application.stopped");
        if let Err(e) = self.logs.shutdown() {
            eprintln!("Órbita: falha ao encerrar logs: {e}");
        }
        if let Err(e) = self.traces.shutdown() {
            eprintln!("Órbita: falha ao encerrar traces: {e}");
        }
    }
}

pub(crate) fn init() -> Result<Telemetry, Box<dyn std::error::Error>> {
    let directory = logs::directories()?.remove(0);
    let exporter = exporter::LocalExporter::open(&directory)?;
    let resource = Resource::builder_empty()
        .with_attributes([
            KeyValue::new("service.name", "orbita"),
            KeyValue::new("service.version", env!("CARGO_PKG_VERSION")),
        ])
        .build();
    let logs = SdkLoggerProvider::builder()
        .with_resource(resource.clone())
        .with_simple_exporter(exporter.clone())
        .build();
    let traces = SdkTracerProvider::builder()
        .with_sampler(opentelemetry_sdk::trace::Sampler::AlwaysOn)
        .with_resource(resource)
        .with_simple_exporter(exporter)
        .build();
    tracing_subscriber::registry()
        .with(opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge::new(&logs))
        .try_init()?;
    opentelemetry::global::set_tracer_provider(traces.clone());
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(panic = %info, backtrace = %std::backtrace::Backtrace::force_capture(), "application.panic");
        previous(info);
    }));
    tracing::info!("application.started");
    Ok(Telemetry { logs, traces })
}

/// Attach an OTEL span to the current thread; propagation across threads is explicit.
#[must_use]
pub(crate) struct Operation {
    _guard: opentelemetry::context::ContextGuard,
    context: Context,
}
impl Operation {
    pub(crate) fn start(name: &'static str) -> Self {
        let span = opentelemetry::global::tracer("orbita").start(name);
        let context = Context::current_with_span(span);
        Self {
            _guard: context.clone().attach(),
            context,
        }
    }
}
pub(crate) fn current_context() -> Context {
    Context::current()
}

impl Drop for Operation {
    fn drop(&mut self) {
        self.context.span().end();
    }
}

pub(crate) fn error(title: &str, message: &str) {
    Context::current()
        .span()
        .set_status(opentelemetry::trace::Status::error(message.to_owned()));
    tracing::error!(
        error.title = title,
        error.message = message,
        "operation.failed"
    );
}
