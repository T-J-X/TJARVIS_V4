use std::collections::BTreeMap;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Serialize, Serializer};

pub const PACKAGE_NAME: &str = "telemetry";

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Component {
    Api,
    Bot,
    Worker,
}

impl Component {
    fn as_str(self) -> &'static str {
        match self {
            Self::Api => "api",
            Self::Bot => "bot",
            Self::Worker => "worker",
        }
    }
}

impl Serialize for Component {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    Trace,
    Info,
    Warn,
    Error,
    Critical,
}

impl Severity {
    fn as_str(self) -> &'static str {
        match self {
            Self::Trace => "trace",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
            Self::Critical => "critical",
        }
    }
}

impl Serialize for Severity {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TelemetryEventName {
    ApiBootstrapCompleted,
    ApiBootstrapStarted,
    BotBootstrapCompleted,
    BotBootstrapStarted,
    GatewayBootstrapCompleted,
    GatewayBootstrapStarted,
    ModuleEnabled,
    SystemHealthCheck,
    SystemShutdown,
    SystemStartup,
    WorkerBootstrapCompleted,
    WorkerBootstrapStarted,
    WebhookAliasUsed,
    ConfigPublished,
    DiscordDeliveryFailed,
}

impl TelemetryEventName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ApiBootstrapCompleted => "api.bootstrap_completed",
            Self::ApiBootstrapStarted => "api.bootstrap_started",
            Self::BotBootstrapCompleted => "bot.bootstrap_completed",
            Self::BotBootstrapStarted => "bot.bootstrap_started",
            Self::GatewayBootstrapCompleted => "gateway.bootstrap_completed",
            Self::GatewayBootstrapStarted => "gateway.bootstrap_started",
            Self::WorkerBootstrapCompleted => "worker.bootstrap_completed",
            Self::WorkerBootstrapStarted => "worker.bootstrap_started",
            Self::ModuleEnabled => "module.enabled",
            Self::SystemHealthCheck => "system.health_check",
            Self::SystemShutdown => "system.shutdown",
            Self::SystemStartup => "system.startup",
            Self::WebhookAliasUsed => "webhook.alias_used",
            Self::ConfigPublished => "config.published",
            Self::DiscordDeliveryFailed => "discord.delivery_failed",
        }
    }
}

impl Serialize for TelemetryEventName {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

/// Optional context for an event. Sinks receive all fields even when
/// `sensitive` is true. Supply only data safe for the sink.
#[derive(Debug, Default)]
pub struct TelemetryMetadata {
    pub guild_id: Option<String>,
    pub module_id: Option<String>,
    pub actor_user_id: Option<String>,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub metadata: serde_json::Value,
    pub sensitive: bool,
}

#[derive(Debug)]
pub struct TelemetryEvent {
    pub event_name: TelemetryEventName,
    pub component: Component,
    pub guild_id: Option<String>,
    pub module_id: Option<String>,
    pub actor_user_id: Option<String>,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub severity: Severity,
    pub sensitive: bool,
    pub metadata: serde_json::Value,
    pub created_at_unix_millis: u128,
}

impl TelemetryEvent {
    pub fn new(event_name: TelemetryEventName, component: Component, severity: Severity) -> Self {
        Self {
            event_name,
            component,
            guild_id: None,
            module_id: None,
            actor_user_id: None,
            target_type: None,
            target_id: None,
            severity,
            sensitive: false,
            metadata: serde_json::Value::Null,
            created_at_unix_millis: now_millis(),
        }
    }

    /// Replace all seven context fields, preserving the original event name,
    /// component, severity and creation time.
    pub fn with_metadata(self, fields: TelemetryMetadata) -> Self {
        Self {
            guild_id: fields.guild_id,
            module_id: fields.module_id,
            actor_user_id: fields.actor_user_id,
            target_type: fields.target_type,
            target_id: fields.target_id,
            metadata: fields.metadata,
            sensitive: fields.sensitive,
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetricKind {
    Counter,
    Gauge,
    Histogram,
}

impl MetricKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Counter => "counter",
            Self::Gauge => "gauge",
            Self::Histogram => "histogram",
        }
    }
}

impl Serialize for MetricKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

#[derive(Debug)]
pub struct MetricSample {
    pub name: &'static str,
    pub kind: MetricKind,
    pub value: f64,
    pub labels: BTreeMap<String, String>,
}

impl MetricSample {
    pub fn new(
        name: &'static str,
        kind: MetricKind,
        value: f64,
        labels: BTreeMap<String, String>,
    ) -> Self {
        Self {
            name,
            kind,
            value,
            labels,
        }
    }
}

pub trait TelemetrySink: Send + Sync + fmt::Debug {
    fn emit_event(&self, event: &TelemetryEvent);
    fn emit_metric(&self, metric: &MetricSample);
}

#[derive(Debug, Default)]
pub struct NoopTelemetrySink;

impl TelemetrySink for NoopTelemetrySink {
    fn emit_event(&self, _event: &TelemetryEvent) {}
    fn emit_metric(&self, _metric: &MetricSample) {}
}

#[derive(Debug, Default)]
pub struct JsonStdoutTelemetrySink;

impl TelemetrySink for JsonStdoutTelemetrySink {
    fn emit_event(&self, event: &TelemetryEvent) {
        match serde_json::to_string(event) {
            Ok(payload) => println!("{}", payload),
            Err(error) => {
                eprintln!(
                    "{{\"type\":\"telemetry_error\",\"message\":\"failed_to_serialize_event\",\"error\":\"{}\"}}",
                    error
                )
            }
        }
    }

    fn emit_metric(&self, metric: &MetricSample) {
        match serde_json::to_string(metric) {
            Ok(payload) => println!("{}", payload),
            Err(error) => {
                eprintln!(
                    "{{\"type\":\"telemetry_error\",\"message\":\"failed_to_serialize_metric\",\"error\":\"{}\"}}",
                    error
                )
            }
        }
    }
}

#[derive(Debug)]
pub struct TelemetryContext {
    component: Component,
    sink: Box<dyn TelemetrySink>,
}

impl TelemetryContext {
    pub fn new(component: Component, sink: Box<dyn TelemetrySink>) -> Self {
        Self { component, sink }
    }

    pub fn emit(&self, event: TelemetryEvent) {
        self.sink.emit_event(&event);
    }

    pub fn emit_metric(&self, metric: MetricSample) {
        self.sink.emit_metric(&metric);
    }

    pub fn emit_bootstrap_started(&self) {
        self.emit(TelemetryEvent::new(
            bootstrap_started_event_name(self.component),
            self.component,
            Severity::Info,
        ));
    }

    pub fn emit_bootstrap_completed(&self) {
        self.emit(TelemetryEvent::new(
            bootstrap_completed_event_name(self.component),
            self.component,
            Severity::Info,
        ));
    }
}

pub fn init_component(component: Component) -> TelemetryContext {
    init_component_with_sink(component, Box::new(JsonStdoutTelemetrySink))
}

pub fn init_component_with_sink(
    component: Component,
    sink: Box<dyn TelemetrySink>,
) -> TelemetryContext {
    TelemetryContext::new(component, sink)
}

pub fn bootstrap_started_event_name(component: Component) -> TelemetryEventName {
    match component {
        Component::Api => TelemetryEventName::ApiBootstrapStarted,
        Component::Bot => TelemetryEventName::BotBootstrapStarted,
        Component::Worker => TelemetryEventName::WorkerBootstrapStarted,
    }
}

pub fn bootstrap_completed_event_name(component: Component) -> TelemetryEventName {
    match component {
        Component::Api => TelemetryEventName::ApiBootstrapCompleted,
        Component::Bot => TelemetryEventName::BotBootstrapCompleted,
        Component::Worker => TelemetryEventName::WorkerBootstrapCompleted,
    }
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis())
}

impl Serialize for TelemetryEvent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeStruct;

        let mut st = serializer.serialize_struct("TelemetryEvent", 11)?;
        st.serialize_field("event_name", &self.event_name)?;
        st.serialize_field("component", &self.component)?;
        st.serialize_field("guild_id", &self.guild_id)?;
        st.serialize_field("module_id", &self.module_id)?;
        st.serialize_field("actor_user_id", &self.actor_user_id)?;
        st.serialize_field("target_type", &self.target_type)?;
        st.serialize_field("target_id", &self.target_id)?;
        st.serialize_field("severity", &self.severity)?;
        st.serialize_field("sensitive", &self.sensitive)?;
        st.serialize_field("metadata", &self.metadata)?;
        st.serialize_field("created_at_unix_millis", &self.created_at_unix_millis)?;
        st.end()
    }
}

impl Serialize for MetricSample {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeStruct;

        let mut st = serializer.serialize_struct("MetricSample", 4)?;
        st.serialize_field("name", &self.name)?;
        st.serialize_field("kind", &self.kind)?;
        st.serialize_field("value", &self.value)?;
        st.serialize_field("labels", &self.labels)?;
        st.end()
    }
}
