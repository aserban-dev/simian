//! JSON log layer that writes only the C-9 allowlisted fields.
//!
//! Log with `info!(event = "…", …)`. Any other field, including the free-text
//! `message`, is dropped so personal data, URLs and bodies cannot leak.

use std::fmt;
use std::io::Write;

use serde_json::{Map, Value};
use time::OffsetDateTime;
use time::macros::format_description;
use tracing::field::{Field, Visit};
use tracing::{Event, Subscriber};
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};
use tracing_subscriber::util::SubscriberInitExt;

/// Every key a log line may carry (C-9).
pub const ALLOWED_FIELDS: [&str; 16] = [
    "ts",
    "level",
    "target",
    "event",
    "request_id",
    "route",
    "method",
    "status",
    "duration_ms",
    "system",
    "attempt",
    "error_code",
    "job_kind",
    "job_id",
    "reason_code",
    "retry_at",
];

/// Fields taken from the event itself; `ts`, `level` and `target` come from metadata.
fn is_event_field(name: &str) -> bool {
    !matches!(name, "ts" | "level" | "target") && ALLOWED_FIELDS.contains(&name)
}

pub struct JsonLayer<W> {
    make_writer: W,
}

/// A layer writing one JSON object per event to `make_writer`.
pub fn json_layer<W>(make_writer: W) -> JsonLayer<W>
where
    W: for<'a> MakeWriter<'a> + 'static,
{
    JsonLayer { make_writer }
}

/// Level filter of the service: workspace crates at INFO, everything else at WARN.
pub fn filter() -> Targets {
    [
        "simian_api",
        "simian_store",
        "simian_integrations",
        "simian_domain",
        "simian_seed",
    ]
    .into_iter()
    .fold(Targets::new(), |t, crate_name| {
        t.with_target(crate_name, LevelFilter::INFO)
    })
    .with_default(LevelFilter::WARN)
}

/// Installs the global subscriber: JSON to stdout, filtered by [`filter`].
pub fn init() {
    tracing_subscriber::registry()
        .with(json_layer(std::io::stdout).with_filter(filter()))
        .init();
}

struct AllowlistVisitor(Map<String, Value>);

impl AllowlistVisitor {
    fn put(&mut self, field: &Field, value: Value) {
        if is_event_field(field.name()) {
            self.0.insert(field.name().to_owned(), value);
        }
    }
}

impl Visit for AllowlistVisitor {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.put(field, Value::from(value));
    }
    fn record_i64(&mut self, field: &Field, value: i64) {
        self.put(field, Value::from(value));
    }
    fn record_u64(&mut self, field: &Field, value: u64) {
        self.put(field, Value::from(value));
    }
    fn record_bool(&mut self, field: &Field, value: bool) {
        self.put(field, Value::from(value));
    }
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if is_event_field(field.name()) {
            self.put(field, Value::from(format!("{value:?}")));
        }
    }
}

fn now_ts() -> String {
    let fmt =
        format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]Z");
    OffsetDateTime::now_utc()
        .format(&fmt)
        .unwrap_or_else(|_| String::from("1970-01-01T00:00:00.000Z"))
}

impl<S, W> Layer<S> for JsonLayer<W>
where
    S: Subscriber,
    W: for<'a> MakeWriter<'a> + 'static,
{
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        let meta = event.metadata();
        let mut visitor = AllowlistVisitor(Map::new());
        event.record(&mut visitor);
        let mut line = visitor.0;
        line.insert("ts".into(), Value::from(now_ts()));
        line.insert("level".into(), Value::from(meta.level().as_str()));
        line.insert("target".into(), Value::from(meta.target()));
        let mut buf = Value::Object(line).to_string();
        buf.push('\n');
        let _ = self.make_writer.make_writer().write_all(buf.as_bytes());
    }
}
