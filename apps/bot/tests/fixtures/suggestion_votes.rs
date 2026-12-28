//! Synthetic batch only. The caller supplies target, intent, access and
//! reaction decisions independently. No report data or identity output.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, frame, json, plan, rows, scoped, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_bot::suggestions::{count_voters, SuggestionEvidence, SuggestionRef, VoterReaction};

const MODULE: &str = "suggestions-and-community-reports";
const ADD: &str = "MESSAGE_REACTION_ADD";
const A: SuggestionRef<'static> = SuggestionRef {
    guild_id: "a",
    channel_id: "board",
    message_id: "item",
};
const B: SuggestionRef<'static> = SuggestionRef { guild_id: "b", ..A };
const CURRENT: SuggestionEvidence<'static> = SuggestionEvidence {
    target: A,
    as_of: UNIX_EPOCH,
    public_and_open: Some(true),
    authorized: Some(true),
    reactions_intent: Some(true),
    complete: Some(true),
};

struct Gate(Cell<bool>);

impl Dispatcher for Gate {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // Counting this batch requests no Discord operation.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert!(!self.0.replace(true));
        assert!(context.guild_id == event.guild_id);
        if event.event_type.as_str() == ADD {
            DispatchResult::Dispatched
        } else {
            DispatchResult::Ignored
        }
    }
}

fn add(guild: &str, voter: &str, sequence: u64) -> Event {
    let raw = json!({
        "op":0, "t":ADD, "s":sequence,
        "d":{"guild_id":guild,"channel_id":"board","message_id":"item","user_id":voter}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

fn route(config: &CompiledRuntimeConfig, event: &Event) -> (DispatchResult, bool) {
    let gate = Gate(Cell::new(false));
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let result = dispatch_compiled(config, &gate, event, &context);
    (result, gate.0.get())
}

fn admitted<'a>(
    config: &CompiledRuntimeConfig,
    event: &'a Event,
    target: SuggestionRef<'a>,
    user_id: &'a str,
    as_of: SystemTime,
) -> VoterReaction<'a> {
    assert!(matches!(
        route(config, event),
        (DispatchResult::Dispatched, true)
    ));
    VoterReaction {
        event,
        target,
        user_id,
        as_of,
        eligible: Some(true),
        accepted: Some(true),
    }
}

#[test]
fn replay_and_a_second_voter_count_only_with_current_unambiguous_access() {
    let config = plan(rows("a", 1, "live", &["active"]));
    let first = add("a", "one", 17);
    let replay = add("a", "one", 18);
    let second = add("a", "two", 19);
    assert!(first.dedupe_key != replay.dedupe_key);
    let batch = [
        admitted(&config, &first, A, "one", UNIX_EPOCH),
        admitted(&config, &replay, A, "one", UNIX_EPOCH),
        admitted(&config, &second, A, "two", UNIX_EPOCH),
    ];
    assert_eq!(
        count_voters(A, UNIX_EPOCH, &[CURRENT], &batch[..2]),
        Some(1)
    );
    assert_eq!(count_voters(A, UNIX_EPOCH, &[CURRENT], &batch), Some(2));
    let mut revoked = batch;
    revoked[1].eligible = Some(false);
    assert_eq!(count_voters(A, UNIX_EPOCH, &[CURRENT], &revoked), None);
    let mut unresolved = batch;
    unresolved[1].accepted = None;
    assert_eq!(count_voters(A, UNIX_EPOCH, &[CURRENT], &unresolved), None);
    let private = SuggestionEvidence {
        public_and_open: Some(false),
        ..CURRENT
    };
    let lost_access = SuggestionEvidence {
        authorized: Some(false),
        ..CURRENT
    };
    let unknown_intent = SuggestionEvidence {
        reactions_intent: None,
        ..CURRENT
    };
    let incomplete = SuggestionEvidence {
        complete: Some(false),
        ..CURRENT
    };
    for row in [private, lost_access, unknown_intent, incomplete] {
        assert_eq!(count_voters(A, UNIX_EPOCH, &[row], &batch), None);
    }
    assert_eq!(
        count_voters(A, UNIX_EPOCH, &[private, CURRENT], &batch),
        None
    );
    assert_eq!(
        count_voters(A, UNIX_EPOCH, &[CURRENT, CURRENT], &batch),
        None
    );
}

#[test]
fn identical_resources_and_voters_in_other_guilds_never_share_a_batch() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let local = add("a", "one", 17);
    let other = add("b", "one", 17);
    let first = admitted(&a, &local, A, "one", UNIX_EPOCH);
    let second = admitted(&b, &other, B, "one", UNIX_EPOCH);
    let current_b = SuggestionEvidence {
        target: B,
        as_of: UNIX_EPOCH,
        public_and_open: Some(true),
        authorized: Some(true),
        reactions_intent: Some(true),
        complete: Some(true),
    };
    assert_eq!(
        count_voters(B, UNIX_EPOCH, &[current_b], &[second]),
        Some(1)
    );
    assert_eq!(count_voters(B, UNIX_EPOCH, &[CURRENT], &[second]), None);
    assert_eq!(
        count_voters(A, UNIX_EPOCH, &[CURRENT], &[first, second]),
        None
    );
    let rebound = VoterReaction {
        target: A,
        ..second
    };
    assert_eq!(
        count_voters(A, UNIX_EPOCH, &[CURRENT], &[first, rebound]),
        None
    );
    assert!(matches!(
        route(&a, &other),
        (DispatchResult::Error(_), false)
    ));
}

#[test]
fn missing_grants_and_unregistered_wires_cannot_admit_votes() {
    use DispatchResult::Ignored;
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let revoked = plan(rows("a", 2, "live", &["revoked"]));
    let disabled = plan(rows("a", 3, "disabled", &["active"]));
    let expired = plan(rows("a", 4, "live", &["expired"]));
    let conflict = plan(rows("a", 5, "live", &["active", "revoked"]));
    let duplicate = plan(rows("a", 6, "live", &["active", "active"]));
    let event = add("a", "one", 17);
    for config in [
        &locked, &revoked, &disabled, &expired, &conflict, &duplicate,
    ] {
        assert!(matches!(route(config, &event), (Ignored, false)));
    }
    let removal = frame("MESSAGE_REACTION_REMOVE", event.payload.clone());
    assert!(matches!(route(&active, &removal), (Ignored, false)));
    for wire in ["INTERACTION_CREATE", "MESSAGE_UPDATE"] {
        assert!(matches!(
            route(&active, &scoped(wire, "a")),
            (Ignored, false)
        ));
    }
    // Message creation is subscribed, but cannot supply a reaction.
    let message = scoped("MESSAGE_CREATE", "a");
    assert!(matches!(route(&active, &message), (Ignored, true)));
}

#[test]
fn historical_votes_and_a_replay_need_current_visibility_and_individual_decisions() {
    let config = plan(rows("a", 1, "live", &["active"]));
    let first = add("a", "one", 17);
    let second = add("a", "two", 18);
    let replay = add("a", "one", 19);
    let history = [
        admitted(&config, &first, A, "one", UNIX_EPOCH),
        admitted(&config, &second, A, "two", UNIX_EPOCH),
    ];
    assert_eq!(count_voters(A, UNIX_EPOCH, &[CURRENT], &history), Some(2));

    // Recheck the original frames at a caller-supplied instant, independent of sequence.
    let tick = Duration::from_micros(1);
    let now = UNIX_EPOCH + tick;
    let current = SuggestionEvidence {
        as_of: now,
        ..CURRENT
    };
    let checked = [
        admitted(&config, &first, A, "one", now),
        admitted(&config, &second, A, "two", now),
        admitted(&config, &replay, A, "one", now),
    ];
    let count = |evidence, votes: &[VoterReaction<'_>]| count_voters(A, now, &[evidence], votes);
    assert_eq!(count(CURRENT, &history), None);
    assert_eq!(count(current, &history), None);
    for as_of in [UNIX_EPOCH, now + tick] {
        let other = SuggestionEvidence { as_of, ..current };
        assert_eq!(count(other, &checked), None);
        let mut mixed = checked;
        mixed[2].as_of = as_of;
        assert_eq!(count(current, &mixed), None);
        mixed.swap(0, 2);
        assert_eq!(count(current, &mixed), None);
    }

    let closed = SuggestionEvidence {
        public_and_open: Some(false),
        ..current
    };
    assert_eq!(count(closed, &checked), None);
    let mut revoked = checked;
    revoked[0].eligible = Some(false);
    assert_eq!(count(current, &revoked), None);
    assert_eq!(count(current, &checked), Some(2));
}

#[test]
fn fresh_decisions_cannot_move_a_vote_to_another_suggestion_in_the_same_guild() {
    let config = plan(rows("a", 1, "live", &["active"]));
    let event = add("a", "one", 17);
    let local = admitted(&config, &event, A, "one", UNIX_EPOCH);
    for target in [
        SuggestionRef {
            channel_id: "another-board",
            ..A
        },
        SuggestionRef {
            message_id: "another-item",
            ..A
        },
    ] {
        let other = frame(
            ADD,
            json!({
                "guild_id":"a", "channel_id":target.channel_id,
                "message_id":target.message_id, "user_id":"one"
            }),
        );
        let vote = admitted(&config, &other, target, "one", UNIX_EPOCH);
        let evidence = SuggestionEvidence { target, ..CURRENT };
        assert_eq!(
            count_voters(target, UNIX_EPOCH, &[evidence], &[vote]),
            Some(1)
        );
        assert_eq!(count_voters(A, UNIX_EPOCH, &[evidence], &[local]), None);
        let rebound = VoterReaction { target: A, ..vote };
        let mislabeled = VoterReaction { target, ..local };
        for second in [vote, rebound, mislabeled] {
            assert_eq!(
                count_voters(A, UNIX_EPOCH, &[CURRENT], &[local, second]),
                None
            );
        }
    }
}
