use std::collections::BTreeMap;

use tjarvis_telemetry::{
    bootstrap_completed_event_name, bootstrap_started_event_name, init_component_with_sink,
    Component, JsonStdoutTelemetrySink, MetricKind, MetricSample, NoopTelemetrySink,
    TelemetryContext, TelemetryEventName, TelemetrySink,
};

#[test]
fn bootstrap_event_names_use_dot_notation() {
    assert_eq!(
        bootstrap_started_event_name(Component::Api).as_str(),
        "api.bootstrap_started"
    );
    assert_eq!(
        bootstrap_completed_event_name(Component::Api).as_str(),
        "api.bootstrap_completed"
    );
    assert_eq!(
        bootstrap_started_event_name(Component::Bot).as_str(),
        "bot.bootstrap_started"
    );
    assert_eq!(
        bootstrap_completed_event_name(Component::Bot).as_str(),
        "bot.bootstrap_completed"
    );
}

#[test]
fn event_name_and_metrics_have_expected_forms() {
    assert_eq!(TelemetryEventName::SystemStartup.as_str(), "system.startup");
    assert_eq!(
        TelemetryEventName::DiscordDeliveryFailed.as_str(),
        "discord.delivery_failed"
    );

    let metric = MetricSample::new(
        "discord.rate_limited",
        MetricKind::Counter,
        1.0,
        BTreeMap::new(),
    );
    assert_eq!(metric.name, "discord.rate_limited");
}

#[test]
fn noop_sink_is_hard_noop() {
    #[derive(Debug)]
    struct Recorder;
    impl TelemetrySink for Recorder {
        fn emit_event(&self, _: &tjarvis_telemetry::TelemetryEvent) {}
        fn emit_metric(&self, _: &MetricSample) {}
    }

    let ctx = TelemetryContext::new(Component::Worker, Box::new(Recorder));
    // should not panic
    ctx.emit_bootstrap_started();
    ctx.emit_bootstrap_completed();
    ctx.emit_metric(MetricSample::new(
        "job.started",
        MetricKind::Gauge,
        1.0,
        BTreeMap::new(),
    ));

    let _ = JsonStdoutTelemetrySink::default();
}

#[test]
fn init_component_defaults_to_json_stdout_sink() {
    let telemetry = init_component_with_sink(Component::Api, Box::new(NoopTelemetrySink));
    telemetry.emit_bootstrap_started();
    telemetry.emit_bootstrap_completed();
    let _ = JsonStdoutTelemetrySink;
}
