use tjarvis_discord::gateway::event::{NormalizedGatewayEvent, RawGatewayEvent};
use tjarvis_discord::gateway::sync::sync_targets_for_event;

#[test]
fn ready_event_normalizes_to_no_guild_scope() {
    let input = include_str!("fixtures/gateway_events/ready.json");
    let raw: RawGatewayEvent = RawGatewayEvent::from_json_str(input).expect("valid ready fixture");
    let normalized = NormalizedGatewayEvent::from_raw(raw).expect("normalize ready");

    assert_eq!(normalized.source_op, 10);
    assert_eq!(normalized.source_shard, Some(0));
    assert_eq!(normalized.event_type.as_str(), "READY");
    assert_eq!(normalized.guild_id, None);
    assert_eq!(normalized.sequence, Some(42));
    assert!(normalized.dedupe_key.starts_with("READY:"));
}

#[test]
fn guild_create_extracts_guild_id_and_dedupe() {
    let input = include_str!("fixtures/gateway_events/guild_create.json");
    let raw: RawGatewayEvent =
        RawGatewayEvent::from_json_str(input).expect("valid guild_create fixture");
    let normalized = NormalizedGatewayEvent::from_raw(raw).expect("normalize guild_create");

    assert_eq!(normalized.event_type.as_str(), "GUILD_CREATE");
    assert_eq!(normalized.guild_id.as_deref(), Some("1111"));
    assert_eq!(normalized.sequence, Some(43));
    assert_eq!(normalized.dedupe_key, "GUILD_CREATE:1111:43");
}

#[test]
fn guild_update_targets_guild_metadata_role_and_channel_sync() {
    let input = include_str!("fixtures/gateway_events/guild_update.json");
    let raw: RawGatewayEvent =
        RawGatewayEvent::from_json_str(input).expect("valid guild_update fixture");
    let normalized = NormalizedGatewayEvent::from_raw(raw).expect("normalize guild_update");

    let targets = sync_targets_for_event(&normalized.event_type);

    assert_eq!(normalized.event_type.as_str(), "GUILD_UPDATE");
    assert_eq!(normalized.guild_id.as_deref(), Some("1111"));
    assert_eq!(
        targets
            .iter()
            .map(|target| target.as_str())
            .collect::<Vec<_>>(),
        vec![
            "guild_metadata",
            "roles",
            "channels",
            "scheduled_events",
            "webhooks",
            "permission_health"
        ]
    );
}
