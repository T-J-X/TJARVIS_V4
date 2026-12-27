//! Synthetic, caller-ordered observations only. A change cannot authorize
//! channel cleanup, a voice connection or any other Discord operation.
use super::{
    dispatch_compiled, json, plan, rows, scoped, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent, Value,
};
use tjarvis_bot::voice::{
    observe_voice,
    PriorChannel::{Connected, Disconnected, Unknown},
    VoiceChange, VoiceEvidence,
};
use tjarvis_discord::gateway::SyncState;

const MODULE: &str = "voice-features";
const GUILD: &str = "fixture-guild";
const USER: &str = "fixture-member";
const SESSION: &str = "fixture-voice";

fn evidence() -> VoiceEvidence<'static> {
    VoiceEvidence {
        guild_id: GUILD,
        user_id: USER,
        session_id: SESSION,
        guild_voice_states_intent: Some(true),
        sync_state: SyncState::Healthy,
        prior: Disconnected,
        previous_sequence: 16,
        ordered_sequence: Some(17),
        shard_id: 1,
    }
}

fn update(sequence: u64, channel: Option<Value>) -> Event {
    scoped_update(GUILD, SESSION, sequence, channel)
}

fn scoped_update(guild: &str, session: &str, sequence: u64, channel: Option<Value>) -> Event {
    let mut payload = json!({"guild_id":guild,"user_id":USER,"session_id":session});
    if let Some(value) = channel {
        payload["channel_id"] = value;
    }
    let raw = json!({"op":0,"t":"VOICE_STATE_UPDATE","shard":[1,2],"s":sequence,"d":payload});
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

struct Probe {
    evidence: VoiceEvidence<'static>,
    called: Cell<bool>,
    change: Cell<Option<VoiceChange>>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert!(!self.called.replace(true));
        self.change.set(observe_voice(
            context.guild_id.as_deref().unwrap(),
            USER,
            event,
            &self.evidence,
        ));
        DispatchResult::Dispatched
    }
}

fn route(
    config: &CompiledRuntimeConfig,
    event: &Event,
    evidence: VoiceEvidence<'static>,
) -> (DispatchResult, Option<VoiceChange>) {
    let probe = Probe {
        evidence,
        called: Cell::new(false),
        change: Cell::new(None),
    };
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let result = dispatch_compiled(config, &probe, event, &context);
    assert_eq!(
        probe.called.get(),
        matches!(result, DispatchResult::Dispatched)
    );
    (result, probe.change.take())
}

#[track_caller]
fn observed(
    config: &CompiledRuntimeConfig,
    event: &Event,
    facts: VoiceEvidence<'static>,
) -> Option<VoiceChange> {
    let (result, change) = route(config, event, facts);
    assert!(matches!(result, DispatchResult::Dispatched));
    change
}

#[test]
fn only_explicit_null_can_end_a_current_voice_observation() {
    use VoiceChange::{Join, Leave, Move};
    let config = plan(rows(GUILD, 1, "live", &["active"]));
    let join = update(17, Some(json!("room-a")));
    assert_eq!(observed(&config, &join, evidence()), Some(Join));
    let moved = update(18, Some(json!("room-b")));
    let connected = VoiceEvidence {
        prior: Connected("room-a"),
        previous_sequence: 17,
        ordered_sequence: Some(18),
        ..evidence()
    };
    assert_eq!(observed(&config, &moved, connected), Some(Move));
    let in_b = || VoiceEvidence {
        prior: Connected("room-b"),
        previous_sequence: 18,
        ordered_sequence: Some(19),
        ..evidence()
    };
    for value in [
        None,
        Some(json!(false)),
        Some(json!("")),
        Some(json!("room-b")),
    ] {
        assert_eq!(observed(&config, &update(19, value), in_b()), None);
    }
    let leave = update(19, Some(Value::Null));
    assert_eq!(observed(&config, &leave, in_b()), Some(Leave));
    // Only the caller refreshes its ordered evidence. An old join must not
    // reopen the observation after a verified departure.
    let after_leave = VoiceEvidence {
        previous_sequence: 19,
        ..evidence()
    };
    assert_eq!(observed(&config, &join, after_leave), None);
}

#[test]
fn old_departures_cannot_end_a_new_session_or_cross_guilds() {
    let first = plan(rows(GUILD, 1, "live", &["active"]));
    let second = plan(rows("other", 1, "live", &["active"]));
    let leave = update(19, Some(Value::Null));
    let current = || VoiceEvidence {
        prior: Connected("room-b"),
        previous_sequence: 18,
        ordered_sequence: Some(19),
        ..evidence()
    };
    assert_eq!(
        observed(&first, &leave, current()),
        Some(VoiceChange::Leave)
    );
    let other = scoped_update("other", SESSION, 19, Some(Value::Null));
    assert_eq!(observed(&second, &other, current()), None);
    let verified_again = VoiceEvidence {
        guild_id: "other",
        ..current()
    };
    assert_eq!(
        observed(&second, &other, verified_again),
        Some(VoiceChange::Leave)
    );

    let rejoin = scoped_update(GUILD, "new-session", 20, Some(json!("room-b")));
    let after_leave = VoiceEvidence {
        session_id: "new-session",
        previous_sequence: 19,
        ordered_sequence: Some(20),
        ..evidence()
    };
    assert_eq!(
        observed(&first, &rejoin, after_leave),
        Some(VoiceChange::Join)
    );
    let after_rejoin = || VoiceEvidence {
        session_id: "new-session",
        previous_sequence: 20,
        ordered_sequence: Some(21),
        ..current()
    };
    assert_eq!(observed(&first, &leave, after_rejoin()), None);
    let old_session = update(21, Some(Value::Null));
    assert_eq!(observed(&first, &old_session, after_rejoin()), None);
}

#[test]
fn routed_voice_changes_require_matching_evidence_and_order() {
    let config = plan(rows(GUILD, 1, "live", &["active"]));
    let join = update(17, Some(json!("room-a")));
    let changed = |alter: fn(&mut VoiceEvidence<'static>)| {
        let mut facts = evidence();
        alter(&mut facts);
        observed(&config, &join, facts)
    };
    assert_eq!(changed(|f| f.guild_voice_states_intent = None), None);
    assert_eq!(changed(|f| f.guild_voice_states_intent = Some(false)), None);
    assert_eq!(changed(|f| f.sync_state = SyncState::RequiresSync), None);
    assert_eq!(changed(|f| f.prior = Unknown), None);
    assert_eq!(changed(|f| f.guild_id = "other"), None);
    assert_eq!(changed(|f| f.user_id = "other"), None);
    assert_eq!(changed(|f| f.session_id = "other"), None);
    assert_eq!(changed(|f| f.shard_id = 0), None);
    assert_eq!(changed(|f| f.previous_sequence = 17), None);
    assert_eq!(changed(|f| f.ordered_sequence = None), None);
    assert_eq!(changed(|f| f.ordered_sequence = Some(18)), None);
}

#[test]
fn voice_requires_a_current_grant_and_the_exact_state_wire() {
    use DispatchResult::{Error, Ignored};
    let mut input = rows(GUILD, 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows(GUILD, 1, "disabled", &["active"]));
    let foreign = plan(rows("other", 1, "live", &["active"]));
    let join = update(17, Some(json!("room-a")));
    for config in [&locked, &disabled] {
        assert!(matches!(route(config, &join, evidence()), (Ignored, None)));
    }
    assert!(matches!(
        route(&foreign, &join, evidence()),
        (Error(_), None)
    ));
    for wire in [
        "GUILD_VOICE_STATE_UPDATE",
        "VOICE_SERVER_UPDATE",
        "CHANNEL_DELETE",
        "GUILD_UPDATE",
        "INTERACTION_CREATE",
    ] {
        assert!(matches!(
            route(&active, &scoped(wire, GUILD), evidence()),
            (Ignored, None)
        ));
    }
}
