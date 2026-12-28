//! One synthetic, caller-bounded batch at a time. No bodies, user IDs,
//! retention, export or inference of coverage from the number of frames.
use super::{
    dispatch_compiled, json, plan, rows, scoped, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_modules::analytics::{count_message_creates, Coverage, MessageCreate};

const MODULE: &str = "server-analytics-and-insights";
const CREATE: &str = "MESSAGE_CREATE";

struct Probe(Cell<bool>);

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // No Discord operations.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert!(!self.0.replace(true));
        assert!(event.guild_id == context.guild_id);
        if event.event_type.as_str() == CREATE {
            DispatchResult::Dispatched
        } else {
            DispatchResult::Ignored
        }
    }
}

fn create(guild: &str, id: &str, sequence: u64) -> Event {
    let raw = json!({"op":0,"t":CREATE,"s":sequence,"d":{"guild_id":guild,"id":id}});
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

fn dispatch(config: &CompiledRuntimeConfig, event: &Event) -> (DispatchResult, bool) {
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let probe = Probe(Cell::new(false));
    let result = dispatch_compiled(config, &probe, event, &context);
    (result, probe.0.get())
}

fn routed<'a>(config: &CompiledRuntimeConfig, event: &'a Event) -> MessageCreate<'a> {
    assert!(matches!(
        dispatch(config, event),
        (DispatchResult::Dispatched, true)
    ));
    MessageCreate {
        guild_id: event.guild_id.as_deref().unwrap(),
        message_id: event.payload["id"].as_str().unwrap_or_default(),
    }
}

fn complete<'a>(guild_id: &'a str, rows: &'a [MessageCreate<'a>]) -> Coverage<'a> {
    Coverage::Complete { guild_id, rows }
}

#[test]
fn one_complete_guild_batch_counts_distinct_messages_independently_of_sequence() {
    use Coverage::{IntentDisabled, Missing, Partial};
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let first = create("a", "first", 17);
    let second = create("a", "second", 17);
    let replay = create("a", "first", 18);
    let other = create("b", "third", 17);
    assert_eq!(first.sequence, other.sequence);
    assert_eq!(first.dedupe_key, second.dedupe_key);
    assert_ne!(first.dedupe_key, replay.dedupe_key);

    let batch = [&first, &second, &replay].map(|event| routed(&a, event));
    let local = routed(&b, &other);
    let complete_a = complete("a", &batch);
    assert_eq!(count_message_creates(&a.guild_id, complete_a), Some(2));
    assert_eq!(
        count_message_creates(&b.guild_id, complete("b", &[local])),
        Some(1)
    );
    // All rows belong to A, so only a check on the coverage itself can reject B's label.
    for coverage in [Partial, Missing, IntentDisabled, complete("b", &batch)] {
        assert_eq!(count_message_creates(&a.guild_id, coverage), None);
    }
    assert_eq!(
        count_message_creates(&a.guild_id, complete("a", &[batch[0], local])),
        None
    );
    let malformed = create("a", "", 19);
    let invalid = [batch[0], routed(&a, &malformed)];
    assert_eq!(
        count_message_creates(&a.guild_id, complete("a", &invalid)),
        None
    );

    // These are separate observations. Never sum overlapping batches.
    let replay_only = complete("a", &batch[2..]);
    let empty = complete("a", &[]);
    assert_eq!(count_message_creates(&a.guild_id, empty), Some(0));
    assert_eq!(count_message_creates(&b.guild_id, empty), None);
    assert_eq!(count_message_creates(&a.guild_id, replay_only), Some(1));
    assert_eq!(count_message_creates(&a.guild_id, complete_a), Some(2));
}

#[test]
fn a_repeated_message_id_cannot_hide_a_foreign_routed_row() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let first = create("a", "shared", 17);
    let second = create("b", "shared", 17);
    let local = routed(&a, &first);
    let foreign = routed(&b, &second);
    for mixed in [[local, foreign], [foreign, local]] {
        assert_eq!(
            count_message_creates(&a.guild_id, complete("a", &mixed)),
            None
        );
    }
    assert_eq!(
        count_message_creates(&a.guild_id, complete("a", &[local])),
        Some(1)
    );
    assert_eq!(
        count_message_creates(&b.guild_id, complete("b", &[foreign])),
        Some(1)
    );
}

#[test]
fn rejected_frames_and_other_analytics_wires_cannot_supply_message_rows() {
    use DispatchResult::{Error, Ignored};
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows("a", 1, "disabled", &["active"]));
    let mut event = create("a", "first", 17);
    for config in [&locked, &disabled] {
        assert!(matches!(dispatch(config, &event), (Ignored, false)));
    }
    event.payload["guild_id"] = json!("b");
    assert!(matches!(dispatch(&active, &event), (Error(_), false)));
    for wire in ["GUILD_UPDATE", "GUILD_MEMBER_ADD"] {
        assert!(matches!(
            dispatch(&active, &scoped(wire, "a")),
            (Ignored, true)
        ));
    }
    for wire in [
        "INVITE_CREATE",
        "PRESENCE_UPDATE",
        "MESSAGE_UPDATE",
        "INTERACTION_CREATE",
    ] {
        assert!(matches!(
            dispatch(&active, &scoped(wire, "a")),
            (Ignored, false)
        ));
    }
}

#[test]
fn a_departure_in_both_plan_views_cannot_manufacture_a_subscription() {
    const DEPARTURE: &str = "GUILD_MEMBER_REMOVE";
    // The shared fixture requests every wire. Ensure both views actually
    // include the request once, so only the manifest can block this route.
    let config = plan(rows("a", 1, "live", &["active"]));
    let entry = config
        .compiled_modules
        .iter()
        .find(|entry| entry.module_id == MODULE)
        .unwrap();
    let key = format!("{MODULE}.route:{DEPARTURE}");
    assert_eq!(
        entry
            .event_routes
            .iter()
            .filter(|wire| *wire == DEPARTURE)
            .count(),
        1
    );
    assert_eq!(
        config.event_routes[DEPARTURE]
            .iter()
            .filter(|id| *id == MODULE)
            .count(),
        1
    );
    assert_eq!(entry.feature_flags.get(&key), Some(&true));
    assert_eq!(config.feature_flags.get(&key), Some(&true));
    assert!(matches!(
        dispatch(&config, &scoped(DEPARTURE, "a")),
        (DispatchResult::Ignored, false)
    ));
    assert!(matches!(
        dispatch(&config, &create("a", "local", 7)),
        (DispatchResult::Dispatched, true)
    ));
}
