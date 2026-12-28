//! Synthetic, caller-ordered session checks. Acceptance is supplied independently
//! of the message. The only output is a batch-local list of positions.
use super::{
    exercise, frame, json, plan, rows, CompiledRuntimeConfig, Event, Excluded, InvalidScope,
    RawGatewayEvent, Subscribed, Unsupported,
};
use tjarvis_bot::counting::{
    accepted_turn_indices, CountingSession, CountingTurn, SessionEvidence,
};

const MODULE: &str = "counting-trivia-and-mini-games";
const A: CountingSession<'static> = CountingSession {
    guild_id: "a",
    channel_id: "A",
    session_id: "round",
};
const VERIFIED: SessionEvidence<'static> = SessionEvidence {
    session: A,
    current: Some(true),
    authorized: Some(true),
    guild_messages_intent: Some(true),
    message_content_intent: Some(true),
    ordered: Some(true),
};

fn message(guild: &str, channel: &str, id: &str, sequence: u64, content: Option<&str>) -> Event {
    let mut data = json!({"guild_id":guild,"channel_id":channel,"id":id});
    if let Some(value) = content {
        data["content"] = json!(value);
    }
    let raw = json!({"op":0,"t":"MESSAGE_CREATE","s":sequence,"d":data});
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

fn routed<'a>(
    config: &CompiledRuntimeConfig,
    event: &'a Event,
    message_id: &'a str,
    content_available: Option<bool>,
) -> CountingTurn<'a> {
    exercise(config, MODULE, event, &config.guild_id, Subscribed);
    CountingTurn {
        event,
        session: A,
        message_id,
        content_available,
        accepted: Some(true),
    }
}

#[test]
fn interleaved_channels_and_masked_retries_leave_only_the_first_confirmed_positions() {
    let active = plan(rows("a", 1, "live", &["active"]));
    // All frames and their synthetic bodies drop before the result is read.
    let positions: Vec<usize> = {
        let first = message("a", "A", "M1", 17, Some("synthetic"));
        let other = message("a", "B", "M3", 18, Some("synthetic"));
        let redacted = message("a", "A", "M2", 19, Some(""));
        let absent = message("a", "A", "M2", 20, None);
        let ambiguous = message("a", "A", "M2", 21, Some("synthetic"));
        let second = message("a", "A", "M2", 22, Some("synthetic"));
        let replay = message("a", "A", "M1", 23, Some("synthetic"));
        assert!(first.dedupe_key != replay.dedupe_key);
        let turns = [
            routed(&active, &first, "M1", Some(true)),
            routed(&active, &other, "M3", Some(true)),
            routed(&active, &redacted, "M2", Some(false)),
            routed(&active, &absent, "M2", None),
            // A nonempty normalized field alone cannot prove unambiguous input.
            routed(&active, &ambiguous, "M2", None),
            routed(&active, &second, "M2", Some(true)),
            routed(&active, &replay, "M1", Some(true)),
        ];
        for denied in [None, Some(false)] {
            for checks in [
                SessionEvidence {
                    current: denied,
                    ..VERIFIED
                },
                SessionEvidence {
                    authorized: denied,
                    ..VERIFIED
                },
                SessionEvidence {
                    ordered: denied,
                    ..VERIFIED
                },
                SessionEvidence {
                    message_content_intent: denied,
                    ..VERIFIED
                },
                SessionEvidence {
                    guild_messages_intent: denied,
                    ..VERIFIED
                },
            ] {
                assert!(accepted_turn_indices(A, &[checks], &turns).is_none());
            }
        }
        accepted_turn_indices(A, &[VERIFIED], &turns).unwrap()
    };
    assert_eq!(positions, [0, 5]);
}

#[test]
fn foreign_frames_missing_grants_and_edits_cannot_supply_counting_turns() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let other = plan(rows("b", 1, "live", &["active"]));
    let local = message("a", "A", "M1", 17, Some("synthetic"));
    let foreign = message("b", "A", "M1", 17, Some("synthetic"));
    exercise(&active, MODULE, &foreign, "a", InvalidScope);
    for (wire, expected) in [
        ("MESSAGE_UPDATE", Excluded),
        ("MESSAGE_DELETE", Excluded),
        ("MESSAGE_REACTION_REMOVE", Unsupported),
        ("INTERACTION_CREATE", Excluded),
    ] {
        exercise(
            &active,
            MODULE,
            &frame(wire, local.payload.clone()),
            "a",
            expected,
        );
    }
    // Both wires are subscribed. Only the event type distinguishes this
    // second reaction from a create carrying the same synthetic fields.
    let reaction = frame(
        "MESSAGE_REACTION_ADD",
        json!({"guild_id":"a","channel_id":"A","message_id":"M1"}),
    );
    let shaped = frame("MESSAGE_REACTION_ADD", local.payload.clone());
    for denied in [
        locked,
        plan(rows("a", 2, "disabled", &["active"])),
        plan(rows("a", 3, "live", &["expired"])),
    ] {
        for event in [&local, &shaped] {
            exercise(&denied, MODULE, event, "a", Excluded);
        }
    }
    // Even a correctly routed B event mislabeled for A cannot reserve M1.
    let turns = [
        routed(&other, &foreign, "M1", Some(true)),
        routed(&active, &reaction, "M1", None),
        routed(&active, &shaped, "M1", Some(true)),
        routed(&active, &local, "M1", Some(true)),
    ];
    assert_eq!(accepted_turn_indices(A, &[VERIFIED], &turns), Some(vec![3]));
}

#[test]
fn agreeing_invalid_ids_and_previous_sessions_cannot_claim_a_turn() {
    let active = plan(rows("a", 1, "live", &["active"]));
    let create = message("a", "A", "M1", 17, Some("synthetic"));
    let valid = routed(&active, &create, "M1", Some(true));
    let previous = CountingSession {
        session_id: "previous",
        ..A
    };
    let turns = [
        CountingTurn {
            session: previous,
            ..valid
        },
        valid,
    ];
    assert_eq!(accepted_turn_indices(A, &[VERIFIED], &turns), Some(vec![1]));
    for bad in ["*", "one:two", "padded "] {
        let session = CountingSession {
            session_id: bad,
            ..A
        };
        let checks = SessionEvidence {
            session,
            ..VERIFIED
        };
        let turn = CountingTurn { session, ..valid };
        assert!(accepted_turn_indices(session, &[checks], &[turn]).is_none());

        let malformed = message("a", "A", bad, 18, Some("synthetic"));
        let invalid = routed(&active, &malformed, bad, Some(true));
        assert_eq!(
            accepted_turn_indices(A, &[VERIFIED], &[invalid, valid]),
            Some(vec![1])
        );
    }
}
