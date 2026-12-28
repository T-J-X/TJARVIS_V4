//! Synthetic, independently supplied eligibility facts only. The mock observes
//! a decision and never reserves an entry, chooses a winner or sends anything.
use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_bot::giveaway::{is_first_candidate, EntrantEvidence, GiveawayRef, GiveawayScope};

const MODULE: &str = "engagement-and-fun";
const POST: GiveawayRef<'static> = GiveawayRef {
    guild_id: "a",
    channel_id: "board",
    message_id: "post",
};

fn reaction(guild: &str, actor: &str, sequence: u64) -> Event {
    let raw = json!({
        "op":0, "t":"MESSAGE_REACTION_ADD", "s":sequence, "shard":[1,2],
        "d":{"guild_id":guild, "channel_id":"board", "message_id":"post", "user_id":actor}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

struct Probe {
    scope: GiveawayScope<'static>,
    evidence: EntrantEvidence<'static>,
    observed: Cell<Option<bool>>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // No Discord operation.
    }

    fn dispatch(&self, event: &Event, _: &DispatchContext) -> DispatchResult {
        let candidate = is_first_candidate(event, self.scope, &[self.evidence]);
        assert!(self.observed.replace(Some(candidate)).is_none());
        DispatchResult::Dispatched
    }
}

impl Probe {
    fn fresh() -> Self {
        Self {
            scope: GiveawayScope {
                target: POST,
                bot_user_id: "self",
                authorized: Some(true),
                open: Some(true),
                reactions_intent: Some(true),
                gateway_epoch: "stream-a",
                shard_id: 1,
                previous_sequence: 40,
                ordered_sequence: Some(42),
            },
            evidence: EntrantEvidence {
                target: POST,
                user_id: "participant",
                gateway_epoch: "stream-a",
                shard_id: 1,
                sequence: 42,
                current: Some(true),
                participation_approved: Some(true),
                reaction_accepted: Some(true),
                is_bot: Some(false),
                already_entered: Some(false),
            },
            observed: Cell::new(None),
        }
    }

    #[track_caller]
    fn check(&self, config: &CompiledRuntimeConfig, event: &Event, expected: Option<bool>) {
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![],
        };
        let result = dispatch_compiled(config, self, event, &context);
        assert_eq!(self.observed.take(), expected);
        if event.guild_id != context.guild_id {
            assert!(matches!(result, DispatchResult::Error(_)));
        } else if expected.is_none() {
            assert!(matches!(result, DispatchResult::Ignored));
        } else {
            assert!(matches!(result, DispatchResult::Dispatched));
        }
    }
}

#[test]
fn later_reactions_recheck_participation_even_when_the_gateway_key_changes() {
    let active = plan(rows("a", 1, "live", &["active"]));
    let mut probe = Probe::fresh();
    let first = reaction("a", "participant", 42);
    probe.check(&active, &first, Some(true));
    // A separate caller now confirms prior participation for this post.
    probe.evidence.already_entered = Some(true);
    for sequence in [43, 44] {
        probe.scope.previous_sequence = sequence - 1;
        probe.scope.ordered_sequence = Some(sequence);
        probe.evidence.sequence = sequence;
        let later = reaction("a", "participant", sequence);
        assert!(first.dedupe_key != later.dedupe_key);
        probe.check(&active, &later, Some(false));
    }
    probe.check(&active, &first, Some(false));
}

#[test]
fn a_routed_reaction_cannot_establish_human_status_or_authority() {
    let active = plan(rows("a", 1, "live", &["active"]));
    // The bot's own ID must still be rejected if classified as human.
    for (actor, bot_status) in [
        ("self", Some(false)),
        ("other", Some(true)),
        ("other", None),
    ] {
        let mut probe = Probe::fresh();
        probe.evidence.user_id = actor;
        probe.evidence.is_bot = bot_status;
        probe.check(&active, &reaction("a", actor, 42), Some(false));
    }
    let event = reaction("a", "participant", 42);
    let mut probe = Probe::fresh();
    probe.scope.reactions_intent = None;
    probe.check(&active, &event, Some(false));
    probe.scope.reactions_intent = Some(true);
    probe.scope.authorized = Some(false);
    probe.check(&active, &event, Some(false));
    probe.scope.authorized = Some(true);
    probe.evidence.already_entered = None;
    probe.check(&active, &event, Some(false));
}

#[test]
fn foreign_plans_missing_grants_and_removals_never_admit_a_local_candidate() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let missing = plan(input);
    let expired = plan(rows("a", 2, "live", &["expired"]));
    let disabled = plan(rows("a", 3, "disabled", &["active"]));
    let other = plan(rows("b", 1, "live", &["active"]));
    let event = reaction("a", "participant", 42);
    let probe = Probe::fresh();
    for config in [&missing, &expired, &disabled, &other] {
        probe.check(config, &event, None);
    }
    let foreign = reaction("b", "participant", 42);
    probe.check(&active, &foreign, None);
    // A valid B subscription cannot reuse A's otherwise identical evidence.
    probe.check(&other, &foreign, Some(false));
    for wire in [
        "MESSAGE_REACTION_REMOVE",
        "MESSAGE_REACTION_REMOVE_ALL",
        "MESSAGE_CREATE",
        "INTERACTION_CREATE",
    ] {
        probe.check(&active, &frame(wire, event.payload.clone()), None);
    }
}

#[test]
fn a_reused_gateway_key_requires_independent_stream_and_entry_checks() {
    let active = plan(rows("a", 1, "live", &["active"]));
    let original = reaction("a", "participant", 42);
    let reused = reaction("a", "participant", 42);
    assert_eq!(original.source_shard, reused.source_shard);
    assert_eq!(original.sequence, reused.sequence);
    assert!(original.dedupe_key == reused.dedupe_key);

    let mut prior = Probe::fresh();
    prior.check(&active, &original, Some(true));
    // Advancing the stream alone excludes an ordinary replay.
    prior.scope.previous_sequence = 42;
    prior.check(&active, &original, Some(false));

    // The replacement stream independently verifies the same shard and sequence.
    // Neither the prior facts nor the prior stream bounds can cross that boundary.
    let mut current = Probe::fresh();
    current.scope.gateway_epoch = "stream-b";
    current.check(&active, &reused, Some(false));
    let mut stale_scope = Probe::fresh();
    stale_scope.evidence.gateway_epoch = "stream-b";
    stale_scope.check(&active, &reused, Some(false));

    current.evidence.gateway_epoch = "stream-b";
    current.scope.ordered_sequence = None;
    current.check(&active, &reused, Some(false));
    current.scope.ordered_sequence = Some(42);
    current.check(&active, &reused, Some(true));
    current.evidence.already_entered = Some(true);
    current.check(&active, &reused, Some(false));
}
