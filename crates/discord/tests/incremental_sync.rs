use serde_json::{json, Value};
use tjarvis_discord::gateway::{
    build_plan, event::RawGatewayEvent, incremental_plan, required_capabilities, Capability,
    GuildSyncTarget as Target, NormalizedGatewayEvent as Event, NormalizedGatewayEventType as Kind,
    SyncMode,
};

const GUILD: &str = "tenant-alpha";
const DELETE: &str = "GUILD_SCHEDULED_EVENT_DELETE";

fn frame(name: &str, data: Value) -> Event {
    let raw = json!({"op": 0, "t": name, "s": 29, "d": data});
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

#[test]
fn scheduled_deletion_refreshes_events_through_the_existing_planner() {
    let event = frame(DELETE, json!({"id": "event-id", "guild_id": GUILD}));
    let plan = build_plan(
        event.guild_id.unwrap(),
        &event.event_type,
        SyncMode::Incremental,
    );
    assert_eq!(plan.guild_id, GUILD);
    assert_eq!(plan.targets, [Target::ScheduledEvents]);
    assert_eq!(
        required_capabilities(&Target::ScheduledEvents),
        &[
            Capability::DiscordEventsCreate,
            Capability::DiscordEventsManage
        ]
    );
}

fn assert_plan(event: &Event, guild: &str, targets: &[Target]) {
    // Replaying a frame produces the same unique targets, without executing a sync.
    for _ in 0..2 {
        let plan = incremental_plan(guild, event).expect("scoped incremental plan");
        assert_eq!(plan.guild_id, guild);
        assert_eq!(plan.sync_mode, SyncMode::Incremental);
        assert_eq!(plan.targets, targets);
    }
}

#[test]
fn scheduled_event_lifecycle_uses_explicit_guild_instead_of_resource_id() {
    for (wire, kind) in [
        ("GUILD_SCHEDULED_EVENT_CREATE", Kind::ScheduledEventCreate),
        ("GUILD_SCHEDULED_EVENT_UPDATE", Kind::ScheduledEventUpdate),
        (DELETE, Kind::ScheduledEventDelete),
    ] {
        for guild in [GUILD, "tenant-beta"] {
            let event = frame(wire, json!({"id": "event-id", "guild_id": guild}));
            assert_eq!(event.event_type, kind);
            assert_eq!(event.event_type.as_str(), wire);
            assert_eq!(event.dedupe_key, format!("{wire}:{guild}:29"));
            assert_plan(&event, guild, &[Target::ScheduledEvents]);
            assert!(incremental_plan("other-tenant", &event).is_none());
            assert!(incremental_plan("", &event).is_none());
        }
        assert!(incremental_plan(GUILD, &frame(wire, json!({"id": GUILD}))).is_none());
    }
}

#[test]
fn guild_and_resource_sync_targets_remain_distinct() {
    let full = [
        Target::GuildMetadata,
        Target::Roles,
        Target::Channels,
        Target::ScheduledEvents,
        Target::Webhooks,
        Target::PermissionAudit,
    ];
    for wire in ["GUILD_CREATE", "GUILD_UPDATE", "GUILD_DELETE"] {
        for data in [
            json!({"id": GUILD}),
            json!({"guild_id": GUILD}),
            json!({"id": GUILD, "guild_id": GUILD}),
        ] {
            assert_plan(&frame(wire, data), GUILD, &full);
        }
        for invalid in [json!("tenant-beta"), Value::Null, json!(10)] {
            for data in [
                json!({"id": GUILD, "guild_id": invalid}),
                json!({"id": invalid, "guild_id": GUILD}),
            ] {
                assert!(incremental_plan(GUILD, &frame(wire, data)).is_none());
            }
        }
    }
    for (wire, target) in [
        ("GUILD_ROLE_CREATE", Target::Roles),
        ("GUILD_ROLE_UPDATE", Target::Roles),
        ("GUILD_ROLE_DELETE", Target::Roles),
        ("CHANNEL_CREATE", Target::Channels),
        ("CHANNEL_UPDATE", Target::Channels),
        ("CHANNEL_DELETE", Target::Channels),
        ("WEBHOOKS_UPDATE", Target::Webhooks),
    ] {
        let event = frame(wire, json!({"id": "resource", "guild_id": GUILD}));
        assert_plan(&event, GUILD, &[target]);
    }
}

#[test]
fn control_session_and_unrecognized_frames_never_trigger_a_sync() {
    for op in [-1, 1, 10, 11] {
        let mut event = frame(DELETE, json!({"id": "event-id", "guild_id": GUILD}));
        event.source_op = op;
        assert!(incremental_plan(GUILD, &event).is_none());
    }
    for wire in [
        "READY",
        "FUTURE_EVENT",
        "guild_scheduled_event_delete",
        "GUILD_SCHEDULED_EVENT_DELETE ",
        "GUILD_SCHEDULED_EVENT_DELETED",
        "",
    ] {
        let mut event = frame(wire, json!({"guild_id": GUILD}));
        event.guild_id = Some(GUILD.into());
        assert!(incremental_plan(GUILD, &event).is_none());
    }
    assert!(incremental_plan(GUILD, &Event::sample_ready()).is_none());
}

#[test]
fn invalid_or_forged_tenant_data_never_produces_a_fallback_plan() {
    for guild in [
        "",
        " ",
        " tenant",
        "tenant ",
        "tenant\nalpha",
        "tenant\0alpha",
    ] {
        let event = frame(DELETE, json!({"id": "event-id", "guild_id": guild}));
        assert!(incremental_plan(guild, &event).is_none());
    }
    for data in [
        json!({}),
        json!({"id": GUILD}),
        json!({"guild_id": "tenant-beta"}),
        json!({"guild_id": null}),
        json!({"guild_id": 123}),
        Value::Null,
    ] {
        let mut event = frame(DELETE, data);
        event.guild_id = Some(GUILD.into());
        assert!(incremental_plan(GUILD, &event).is_none());
    }
    let mut event = frame(
        "CHANNEL_DELETE",
        json!({"id": "resource", "guild_id": GUILD}),
    );
    event.guild_id = None;
    assert!(incremental_plan(GUILD, &event).is_none());
}

#[test]
fn role_and_webhook_frames_do_not_need_a_top_level_resource_id() {
    for (wire, mut data, target) in [
        (
            "GUILD_ROLE_CREATE",
            json!({"role": {"id": "role-a"}}),
            Target::Roles,
        ),
        (
            "GUILD_ROLE_UPDATE",
            json!({"role": {"id": "role-a"}}),
            Target::Roles,
        ),
        (
            "GUILD_ROLE_DELETE",
            json!({"role_id": "role-a"}),
            Target::Roles,
        ),
        (
            "WEBHOOKS_UPDATE",
            json!({"channel_id": "channel-a"}),
            Target::Webhooks,
        ),
    ] {
        assert!(
            incremental_plan(GUILD, &frame(wire, data.clone())).is_none(),
            "{wire}"
        );
        data["guild_id"] = json!(GUILD);
        assert_plan(&frame(wire, data), GUILD, &[target]);
    }
}

#[test]
fn normalized_guild_cannot_replace_the_guild_in_a_lifecycle_payload() {
    for wire in ["GUILD_CREATE", "GUILD_UPDATE", "GUILD_DELETE"] {
        let mut event = frame(wire, json!({"id": GUILD}));
        event.guild_id = Some("tenant-beta".into());
        assert!(incremental_plan("tenant-beta", &event).is_none(), "{wire}");
        // A normalized guild cannot supply a missing payload key either.
        event.payload = json!({});
        assert!(incremental_plan("tenant-beta", &event).is_none(), "{wire}");
    }
}

#[test]
fn scheduled_event_participants_and_unrelated_wires_do_not_request_sync() {
    let participant =
        json!({"guild_id": GUILD, "guild_scheduled_event_id": "event-a", "user_id": "u"});
    for (wire, data) in [
        ("GUILD_SCHEDULED_EVENT_USER_ADD", participant.clone()),
        ("GUILD_SCHEDULED_EVENT_USER_REMOVE", participant),
        (
            "MESSAGE_CREATE",
            json!({"guild_id": GUILD, "id": "message-a"}),
        ),
        ("TIMER_TICK", json!({"guild_id": GUILD})),
    ] {
        assert!(
            incremental_plan(GUILD, &frame(wire, data)).is_none(),
            "{wire}"
        );
    }
}

#[test]
fn an_unknown_variant_cannot_impersonate_scheduled_event_deletion() {
    use tjarvis_discord::gateway::{
        dispatch::dispatch_if_subscribed, DispatchContext, DispatchResult, NoopDispatcher,
    };

    let mut event = frame(DELETE, json!({"guild_id": GUILD, "id": "event-a"}));
    event.event_type = Kind::Unknown(DELETE.into());
    assert!(incremental_plan(GUILD, &event).is_none());
    let context = DispatchContext {
        guild_id: event.guild_id.clone(),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let result = dispatch_if_subscribed(&NoopDispatcher, &event, &context, |_| {
        panic!("a shadow event must be rejected before subscription lookup")
    });
    assert!(matches!(result, DispatchResult::Error(_)));
}
