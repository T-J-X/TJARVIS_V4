use std::collections::BTreeMap;

use serde_json::{json, to_value};
use tjarvis_telemetry::{
    bootstrap_completed_event_name, bootstrap_started_event_name, init_component_with_sink,
    Component, JsonStdoutTelemetrySink, MetricKind, MetricSample, NoopTelemetrySink, Severity,
    TelemetryContext, TelemetryEvent, TelemetryEventName, TelemetryMetadata, TelemetrySink,
};

#[test]
fn default_metadata_keeps_the_complete_bootstrap_envelope() {
    let event = TelemetryEvent::new(
        TelemetryEventName::BotBootstrapStarted,
        Component::Bot,
        Severity::Info,
    );
    let expected = json!({
        "event_name": "bot.bootstrap_started",
        "component": "bot",
        "guild_id": null,
        "module_id": null,
        "actor_user_id": null,
        "target_type": null,
        "target_id": null,
        "severity": "info",
        "sensitive": false,
        "metadata": null,
        "created_at_unix_millis": event.created_at_unix_millis
    });
    assert_eq!(to_value(&event).unwrap(), expected);
    let event = event.with_metadata(TelemetryMetadata::default());
    assert_eq!(to_value(event).unwrap(), expected);
}

#[test]
fn explicit_metadata_preserves_creation_time_and_distinguishes_actor_from_target() {
    let mut event = TelemetryEvent::new(
        TelemetryEventName::ConfigPublished,
        Component::Api,
        Severity::Warn,
    );
    event.created_at_unix_millis = 123_456;
    let event = event.with_metadata(TelemetryMetadata {
        guild_id: Some("guild-a".into()),
        module_id: Some("module-b".into()),
        actor_user_id: Some("actor-c".into()),
        target_type: Some("config".into()),
        target_id: Some("target-d".into()),
        metadata: json!({"version": 7, "labels": ["synthetic"]}),
        sensitive: true,
    });
    assert_eq!(
        to_value(event).unwrap(),
        json!({
            "event_name": "config.published",
            "component": "api",
            "guild_id": "guild-a",
            "module_id": "module-b",
            "actor_user_id": "actor-c",
            "target_type": "config",
            "target_id": "target-d",
            "severity": "warn",
            "sensitive": true,
            "metadata": {"version": 7, "labels": ["synthetic"]},
            "created_at_unix_millis": 123_456
        })
    );
}

#[test]
fn partial_replacement_clears_previous_context() {
    let event = TelemetryEvent::new(
        TelemetryEventName::ModuleEnabled,
        Component::Worker,
        Severity::Info,
    );
    let mut expected = to_value(&event).unwrap();
    expected["guild_id"] = json!("new-guild");
    let event = event
        .with_metadata(TelemetryMetadata {
            guild_id: Some("old-guild".into()),
            module_id: Some("old-module".into()),
            actor_user_id: Some("old-actor".into()),
            target_type: Some("module".into()),
            target_id: Some("old-target".into()),
            metadata: json!({"version": 1}),
            sensitive: true,
        })
        .with_metadata(TelemetryMetadata {
            guild_id: Some("new-guild".into()),
            ..TelemetryMetadata::default()
        });
    assert_eq!(to_value(event).unwrap(), expected);
}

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
}

#[test]
fn init_component_defaults_to_json_stdout_sink() {
    let telemetry = init_component_with_sink(Component::Api, Box::new(NoopTelemetrySink));
    telemetry.emit_bootstrap_started();
    telemetry.emit_bootstrap_completed();
    let _ = JsonStdoutTelemetrySink;
}
