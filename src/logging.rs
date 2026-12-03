//! JSON logs on stdout: one object per line with `time`, `level`, `service`,
//! `message`, and the event's other fields, matching the other sandboxes.
//!
//! Set the minimum level with `LOG_LEVEL` (`error`, `warn`, `info`, `debug`,
//! `trace`; default `info`).

use std::fmt;

use serde_json::{Map, Value};
use toasty::stmt::Timestamp;
use tracing::{
    Event, Subscriber,
    field::{Field, Visit},
};
use tracing_subscriber::{
    filter::LevelFilter,
    fmt::{FmtContext, FormatEvent, FormatFields, format::Writer},
    registry::LookupSpan,
};

/// The `service` field of every line.
pub const SERVICE: &str = "sandbox-topcoat";

/// Installs the JSON logger as the global `tracing` subscriber.
pub fn init() {
    let level = std::env::var("LOG_LEVEL")
        .ok()
        // An empty value would parse as `error`; Compose passes one when the
        // host has no LOG_LEVEL.
        .filter(|level| !level.trim().is_empty())
        .and_then(|level| level.trim().parse::<LevelFilter>().ok())
        .unwrap_or(LevelFilter::INFO);
    tracing_subscriber::fmt()
        .with_max_level(level)
        .event_format(JsonFormat)
        .init();
}

/// Formats an event as one JSON object.
struct JsonFormat;

impl<S, N> FormatEvent<S, N> for JsonFormat
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        _cx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        writeln!(writer, "{}", Value::Object(event_fields(event)))
    }
}

fn event_fields(event: &Event<'_>) -> Map<String, Value> {
    let mut fields = Map::new();
    fields.insert(
        "time".into(),
        Timestamp::now()
            .strftime("%Y-%m-%dT%H:%M:%S%.3fZ")
            .to_string()
            .into(),
    );
    fields.insert(
        "level".into(),
        event.metadata().level().as_str().to_lowercase().into(),
    );
    fields.insert("service".into(), SERVICE.into());
    event.record(&mut FieldVisitor(&mut fields));
    fields
}

/// Copies an event's fields into a JSON object, keeping numbers and booleans
/// as JSON values.
struct FieldVisitor<'a>(&'a mut Map<String, Value>);

impl Visit for FieldVisitor<'_> {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().into(), value.into());
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.0.insert(field.name().into(), value.into());
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.0.insert(field.name().into(), value.into());
    }

    fn record_f64(&mut self, field: &Field, value: f64) {
        self.0.insert(field.name().into(), value.into());
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.0.insert(field.name().into(), value.into());
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        // `message` arrives as `format_args!`, whose Debug output is the text.
        self.0
            .insert(field.name().into(), format!("{value:?}").into());
    }
}
