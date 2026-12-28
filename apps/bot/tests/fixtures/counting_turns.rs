//! Synthetic, caller-ordered session checks. Acceptance is supplied independently
//! of the message. Channel health is independent of accepted turn positions.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, exercise, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, Excluded, InvalidScope, RawGatewayEvent,
    Subscribed, Unsupported,
};
use tjarvis_bot::counting::{
    accepted_turn_indices, counting_channel_health, ChannelCheck, ChannelSnapshot, CountingSession,
    CountingTurn, SessionEvidence,
};
use tjarvis_discord::gateway::{ModuleHealthState as Health, SyncState};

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

// Channel health uses metadata only. It cannot accept a counting turn.
struct Diagnostic<'a> {
    checks: &'a [SessionEvidence<'a>],
    snapshot: &'a ChannelSnapshot<'a>,
    now: SystemTime,
    called: Cell<bool>,
    health: Cell<Option<Health>>,
}

impl Dispatcher for Diagnostic<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert!(!self.called.replace(true));
        self.health.set(counting_channel_health(
            A,
            self.checks,
            event,
            context,
            self.now,
            self.snapshot,
        ));
        DispatchResult::Dispatched
    }
}

#[track_caller]
fn inspect(
    config: &CompiledRuntimeConfig,
    event: &Event,
    checks: &[SessionEvidence<'_>],
    now: SystemTime,
    snapshot: &ChannelSnapshot<'_>,
) -> Option<Health> {
    let probe = Diagnostic {
        checks,
        snapshot,
        now,
        called: Cell::new(false),
        health: Cell::new(None),
    };
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let result = dispatch_compiled(config, &probe, event, &context);
    assert!(matches!(result, DispatchResult::Dispatched));
    assert!(probe.called.get());
    probe.health.take()
}

const VISIBLE: ChannelCheck<'static> = ChannelCheck {
    guild_id: "a",
    channel_id: "A",
    as_of: UNIX_EPOCH,
    accessible: Some(true),
};
const CURRENT: ChannelSnapshot<'static> = ChannelSnapshot {
    session: A,
    as_of: UNIX_EPOCH,
    sync_state: SyncState::Healthy,
    channels: &[VISIBLE],
};

#[test]
fn an_active_session_can_check_visibility_without_accepting_a_bodyless_turn() {
    use Health::{IntentRequired, Ready};
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let event = message("a", "A", "M1", 17, None);
    let check =
        |evidence: &[SessionEvidence<'_>]| inspect(&a, &event, evidence, UNIX_EPOCH, &CURRENT);
    assert_eq!(check(&[VERIFIED]), Some(Ready));
    let turn = routed(&a, &event, "M1", None);
    assert_eq!(accepted_turn_indices(A, &[VERIFIED], &[turn]), Some(vec![]));
    assert_eq!(check(&[]), None);
    assert_eq!(check(&[VERIFIED, VERIFIED]), None);
    for missing in [None, Some(false)] {
        let content = SessionEvidence {
            message_content_intent: missing,
            ..VERIFIED
        };
        let messages = SessionEvidence {
            guild_messages_intent: missing,
            ..VERIFIED
        };
        assert_eq!(check(&[content]), Some(IntentRequired));
        assert_eq!(check(&[messages]), Some(IntentRequired));
        assert_eq!(
            check(&[SessionEvidence {
                current: missing,
                ..content
            }]),
            None
        );
        assert_eq!(
            check(&[SessionEvidence {
                authorized: missing,
                ..messages
            }]),
            None
        );
        assert_eq!(
            check(&[SessionEvidence {
                ordered: missing,
                ..VERIFIED
            }]),
            None
        );
    }

    // These callbacks run, but none describes this session's message.
    let foreign = message("b", "A", "M1", 17, None);
    let other = message("a", "B", "M1", 17, None);
    let reaction = frame("MESSAGE_REACTION_ADD", event.payload.clone());
    for (plan, frame) in [(&b, &foreign), (&a, &other), (&a, &reaction)] {
        assert_eq!(
            inspect(plan, frame, &[VERIFIED], UNIX_EPOCH, &CURRENT),
            None
        );
    }
}

#[test]
fn a_retry_needs_current_unambiguous_channel_evidence_for_the_same_round() {
    use Health::{BrokenReference, MissingPermission, Ready, SyncRequired};
    let config = plan(rows("a", 1, "live", &["active"]));
    let first = message("a", "A", "M1", 17, None);
    let event = message("a", "A", "M1", 18, None);
    assert!(first.dedupe_key != event.dedupe_key);
    assert_eq!(
        inspect(&config, &first, &[VERIFIED], UNIX_EPOCH, &CURRENT),
        Some(Ready)
    );
    let now = UNIX_EPOCH + Duration::from_secs(1);
    let report =
        |snapshot: &ChannelSnapshot<'_>| inspect(&config, &event, &[VERIFIED], now, snapshot);
    let read = |channels: &[ChannelCheck<'_>]| {
        report(&ChannelSnapshot {
            as_of: now,
            channels,
            ..CURRENT
        })
    };
    let visible = ChannelCheck {
        as_of: now,
        ..VISIBLE
    };
    let denied = ChannelCheck {
        accessible: Some(false),
        ..visible
    };
    let foreign = ChannelCheck {
        guild_id: "b",
        ..visible
    };
    let unknown = ChannelCheck {
        accessible: None,
        ..visible
    };
    let refreshing = ChannelSnapshot {
        as_of: now,
        channels: &[],
        sync_state: SyncState::RequiresSync,
        ..CURRENT
    };
    assert_eq!(report(&refreshing), Some(SyncRequired));
    assert_eq!(read(&[]), Some(BrokenReference));
    assert_eq!(report(&CURRENT), Some(SyncRequired));
    assert_eq!(read(&[VISIBLE]), Some(SyncRequired));
    assert_eq!(read(&[unknown]), Some(SyncRequired));
    assert_eq!(read(&[denied]), Some(MissingPermission));
    assert_eq!(read(&[foreign]), None);
    for rows in [
        [visible, visible],
        [visible, denied],
        [denied, visible],
        [
            visible,
            ChannelCheck {
                channel_id: "B",
                ..foreign
            },
        ],
    ] {
        assert_eq!(read(&rows), None);
    }
    let mut previous = ChannelSnapshot {
        as_of: now,
        channels: &[visible],
        ..CURRENT
    };
    previous.session.session_id = "previous";
    assert_eq!(report(&previous), None);
    assert_eq!(read(&[visible]), Some(Ready));
}
