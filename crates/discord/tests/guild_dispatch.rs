use std::cell::Cell;

use serde_json::{json, Value};
use tjarvis_discord::gateway::{
    dispatch_with_noop, event::RawGatewayEvent, Capability, DispatchContext, DispatchResult,
    Dispatcher, NormalizedGatewayEvent,
};

const GUILD: &str = "tenant-alpha";
const OTHER: &str = "tenant-beta";
const GUILD_EVENTS: [&str; 3] = ["GUILD_CREATE", "GUILD_UPDATE", "GUILD_DELETE"];

struct Recorder(Cell<usize>);

impl Dispatcher for Recorder {
    fn module_id(&self) -> &'static str {
        "fixture"
    }

    fn required_capabilities(&self) -> &[Capability] {
        static REQUIRED: [Capability; 1] = [Capability::DiscordMessagesSend];
        &REQUIRED
    }

    fn dispatch(&self, _: &NormalizedGatewayEvent, _: &DispatchContext) -> DispatchResult {
        self.0.set(self.0.get() + 1);
        DispatchResult::Dispatched
    }
}

fn normalize(kind: &str, payload: Value) -> NormalizedGatewayEvent {
    let frame = json!({"op": 0, "t": kind, "s": 17, "d": payload});
    let raw = RawGatewayEvent::from_json_str(&frame.to_string()).unwrap();
    NormalizedGatewayEvent::from_raw(raw).unwrap()
}

fn probe(
    event: &NormalizedGatewayEvent,
    guild: Option<&str>,
    capable: bool,
) -> (DispatchResult, usize) {
    let recorder = Recorder(Cell::new(0));
    let context = DispatchContext {
        guild_id: guild.map(str::to_owned),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: if capable {
            vec![Capability::DiscordMessagesSend]
        } else {
            vec![]
        },
    };
    let result = dispatch_with_noop(&recorder, event, &context);
    (result, recorder.0.get())
}

fn rejected(event: &NormalizedGatewayEvent, guild: Option<&str>) -> String {
    match probe(event, guild, true) {
        (DispatchResult::Error(reason), 0) => {
            assert!(!reason.is_empty() && !reason.contains(GUILD) && !reason.contains(OTHER));
            reason
        }
        outcome => panic!("expected rejection before dispatch for {event:?}, got {outcome:?}"),
    }
}

#[test]
fn resource_ids_are_distinct_from_guild_scope_and_capabilities_still_apply() {
    for kind in [
        "MESSAGE_CREATE",
        "INTERACTION_CREATE",
        "CHANNEL_UPDATE",
        "GUILD_SCHEDULED_EVENT_CREATE",
    ] {
        let event = normalize(kind, json!({"id": OTHER, "guild_id": GUILD}));
        assert!(matches!(
            probe(&event, Some(GUILD), true),
            (DispatchResult::Dispatched, 1)
        ));
        assert!(matches!(
            probe(&event, Some(GUILD), false),
            (DispatchResult::BlockedByCapability, 0)
        ));
        assert_eq!(rejected(&event, Some(OTHER)), rejected(&event, None));
    }
}

#[test]
fn guild_events_accept_either_key_but_require_agreement_when_both_are_present() {
    for kind in GUILD_EVENTS {
        for payload in [
            json!({"id": GUILD}),
            json!({"guild_id": GUILD}),
            json!({"id": GUILD, "guild_id": GUILD}),
        ] {
            let event = normalize(kind, payload);
            assert!(matches!(
                probe(&event, Some(GUILD), true),
                (DispatchResult::Dispatched, 1)
            ));
        }
        let reason = rejected(
            &normalize(kind, json!({"id": GUILD, "guild_id": OTHER})),
            Some(GUILD),
        );
        for invalid in [Value::Null, json!(17)] {
            for payload in [
                json!({"id": GUILD, "guild_id": invalid}),
                json!({"id": invalid, "guild_id": GUILD}),
            ] {
                assert_eq!(rejected(&normalize(kind, payload), Some(GUILD)), reason);
            }
        }
    }
}

#[test]
fn normalized_scope_cannot_override_or_supply_payload_scope() {
    for payload in [
        json!({"id": OTHER, "guild_id": GUILD}),
        json!({"id": OTHER}),
        json!({"id": OTHER, "guild_id": null}),
    ] {
        let mut event = normalize("CHANNEL_UPDATE", payload);
        event.guild_id = Some(OTHER.into());
        rejected(&event, Some(OTHER));
    }
    let mut event = normalize("GUILD_CREATE", json!({"id": GUILD}));
    event.guild_id = None;
    rejected(&event, Some(GUILD));
}

#[test]
fn matching_invalid_scope_is_rejected_with_a_fixed_error() {
    let reason = rejected(
        &normalize("CHANNEL_UPDATE", json!({"guild_id": GUILD})),
        Some(OTHER),
    );
    for invalid in [
        "",
        "*",
        "  ",
        " tenant-alpha",
        "tenant-alpha ",
        "tenant-\0alpha",
        "tenant-\nalpha",
    ] {
        let event = normalize("MESSAGE_CREATE", json!({"guild_id": invalid}));
        assert_eq!(rejected(&event, Some(invalid)), reason);
    }
}

#[test]
fn session_and_unscoped_events_never_reach_modules() {
    let ready = normalize("READY", json!({"guilds": [{"id": GUILD}]}));
    let unknown = normalize("FUTURE_EVENT", json!({"id": GUILD}));
    for guild in [None, Some(GUILD)] {
        assert!(matches!(
            probe(&ready, guild, true),
            (DispatchResult::Ignored, 0)
        ));
        assert!(matches!(
            probe(&unknown, guild, true),
            (DispatchResult::Ignored | DispatchResult::Error(_), 0)
        ));
    }
}

struct NoAccess;

impl Dispatcher for NoAccess {
    fn module_id(&self) -> &'static str {
        panic!("invalid events must not access the module")
    }

    fn required_capabilities(&self) -> &[Capability] {
        panic!("invalid events must not look up permissions")
    }

    fn dispatch(&self, _: &NormalizedGatewayEvent, _: &DispatchContext) -> DispatchResult {
        panic!("invalid events must not be dispatched")
    }
}

#[test]
fn wildcard_guild_stops_before_subscription_and_incremental_sync() {
    use tjarvis_discord::gateway::{dispatch::dispatch_if_subscribed, incremental_plan};
    for event in [
        normalize("GUILD_UPDATE", json!({"id": "*"})),
        normalize("CHANNEL_UPDATE", json!({"id": "room", "guild_id": "*"})),
    ] {
        let context = DispatchContext {
            guild_id: Some("*".into()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![],
        };
        assert!(incremental_plan("*", &event).is_none());
        let result = dispatch_if_subscribed(&NoAccess, &event, &context, |_| {
            panic!("a wildcard guild reached subscription lookup")
        });
        assert!(matches!(result, DispatchResult::Error(_)));
    }
    let guild = "tenant*west";
    let event = normalize("GUILD_UPDATE", json!({"id": guild}));
    assert_eq!(incremental_plan(guild, &event).unwrap().guild_id, guild);
}

#[test]
fn absent_or_inconsistent_event_names_are_not_dispatchable() {
    use tjarvis_discord::gateway::NormalizedGatewayEventType as Kind;
    let context = DispatchContext {
        guild_id: Some(GUILD.into()),
        shard_id: None,
        event_sequence: None,
        capabilities: vec![],
    };
    for name in [None, Some(""), Some("  "), Some(" EVENT"), Some("NAME\0")] {
        let raw = RawGatewayEvent {
            op: 0,
            event_type: name.map(str::to_owned),
            sequence: None,
            d: json!({"guild_id": GUILD}),
            shard: None,
        };
        let event = NormalizedGatewayEvent::from_raw(raw).unwrap();
        assert!(matches!(
            dispatch_with_noop(&NoAccess, &event, &context),
            DispatchResult::Error(_)
        ));
    }
    let mut event = normalize("MESSAGE_CREATE", json!({"id": OTHER, "guild_id": GUILD}));
    for name in ["READY", "GUILD_UPDATE"] {
        event.event_type = Kind::Unknown(name.into());
        assert!(matches!(
            dispatch_with_noop(&NoAccess, &event, &context),
            DispatchResult::Error(_)
        ));
    }
    let other = normalize("MESSAGE_CREATE", json!({"guild_id": OTHER}));
    assert!(matches!(
        dispatch_with_noop(&NoAccess, &other, &context),
        DispatchResult::Error(_)
    ));
    assert!(matches!(
        dispatch_with_noop(&NoAccess, &NormalizedGatewayEvent::sample_ready(), &context),
        DispatchResult::Ignored
    ));
}

fn reject_envelope(op: i32, shard: u32, sequence: u64) -> DispatchResult {
    use tjarvis_discord::gateway::dispatch::dispatch_if_subscribed;

    let event = NormalizedGatewayEvent::from_raw(RawGatewayEvent {
        op,
        event_type: Some("MESSAGE_CREATE".into()),
        sequence: Some(17),
        shard: Some([1, 2]),
        d: json!({"guild_id": GUILD}),
    })
    .unwrap();
    let context = DispatchContext {
        guild_id: Some(GUILD.into()),
        shard_id: Some(shard),
        event_sequence: Some(sequence),
        capabilities: vec![Capability::DiscordMessagesSend],
    };
    dispatch_if_subscribed(&NoAccess, &event, &context, |_| {
        panic!("invalid envelope reached subscription lookup")
    })
}

#[test]
fn non_dispatch_opcodes_stop_before_subscription() {
    for op in [-1, 1, 10, 11] {
        assert!(matches!(
            reject_envelope(op, 1, 17),
            DispatchResult::Ignored
        ));
    }
}

#[test]
fn conflicting_source_metadata_stops_before_subscription() {
    for (shard, sequence) in [(0, 17), (1, 0), (1, 16), (1, 18), (1, (1_u64 << 32) + 17)] {
        assert!(matches!(
            reject_envelope(0, shard, sequence),
            DispatchResult::Error(_)
        ));
    }
}

#[test]
fn matching_zero_or_absent_metadata_preserves_guild_dispatch() {
    for (shard, sequence) in [(Some([0, 2]), Some(0)), (None, None)] {
        let event = NormalizedGatewayEvent::from_raw(RawGatewayEvent {
            op: 0,
            event_type: Some("MESSAGE_CREATE".into()),
            sequence,
            shard,
            d: json!({"guild_id": GUILD}),
        })
        .unwrap();
        assert!(matches!(
            probe(&event, Some(GUILD), true),
            (DispatchResult::Dispatched, 1)
        ));
    }
}

#[test]
fn malformed_custom_requirement_never_matches_an_equally_malformed_claim() {
    struct Requirement([Capability; 1]);
    impl Dispatcher for Requirement {
        fn module_id(&self) -> &'static str {
            "fixture"
        }

        fn required_capabilities(&self) -> &[Capability] {
            &self.0
        }

        fn dispatch(&self, _: &NormalizedGatewayEvent, _: &DispatchContext) -> DispatchResult {
            panic!("malformed requirement cannot be satisfied")
        }
    }

    let event = normalize("MESSAGE_CREATE", json!({"guild_id": GUILD}));
    for key in ["", " ", " padded", "custom ", "bad\nkey"] {
        let required = Requirement([Capability::Custom(key.into())]);
        let context = DispatchContext {
            guild_id: Some(GUILD.into()),
            shard_id: None,
            event_sequence: event.sequence,
            capabilities: required.0.to_vec(),
        };
        assert!(matches!(
            dispatch_with_noop(&required, &event, &context),
            DispatchResult::BlockedByCapability
        ));
    }
}
