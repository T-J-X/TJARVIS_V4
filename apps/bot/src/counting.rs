//! Offline channel checks and previously accepted turns in one counting session.

use std::collections::HashSet;
use std::time::SystemTime;

use tjarvis_core::is_valid_runtime_guild_id;
use tjarvis_discord::gateway::{
    DispatchContext, ModuleHealthState, NormalizedGatewayEvent, SyncState,
};

/// Select the counting session independently of any gateway payload.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CountingSession<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub session_id: &'a str,
}

/// Current, independently verified evidence for this session and batch.
/// Preserve duplicate or conflicting records. Unknown checks must stay unset.
#[derive(Clone, Copy)]
pub struct SessionEvidence<'a> {
    pub session: CountingSession<'a>,
    pub current: Option<bool>,
    /// Includes current permission to inspect this channel for this session.
    pub authorized: Option<bool>,
    pub guild_messages_intent: Option<bool>,
    pub message_content_intent: Option<bool>,
    /// The caller has verified the batch's turn order across any retries.
    pub ordered: Option<bool>,
}

/// Pair an already routed event with independent checks for that exact turn.
#[derive(Clone, Copy)]
pub struct CountingTurn<'a> {
    pub event: &'a NormalizedGatewayEvent,
    pub session: CountingSession<'a>,
    pub message_id: &'a str,
    /// Confirm only accessible content from the original decoded frame.
    /// A prebuilt JSON object may already have lost duplicate fields.
    pub content_available: Option<bool>,
    /// The caller verified acceptance for this session, message and content.
    pub accepted: Option<bool>,
}

/// Effective bot visibility for this guild channel, including overwrites.
#[derive(Clone, Copy)]
pub struct ChannelCheck<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub as_of: SystemTime,
    pub accessible: Option<bool>,
}

/// Independent channel inventory for the selected counting session. Only a
/// complete, authoritative inventory can be Healthy. Preserve duplicate rows.
pub struct ChannelSnapshot<'a> {
    pub session: CountingSession<'a>,
    pub as_of: SystemTime,
    pub sync_state: SyncState,
    pub channels: &'a [ChannelCheck<'a>],
}

fn concrete(id: &str) -> bool {
    !id.is_empty()
        && !id
            .chars()
            .any(|c| matches!(c, '*' | ':') || c.is_control() || c.is_whitespace())
}

// Invalid session evidence cannot produce even an intent diagnostic.
fn message_intents(session: CountingSession<'_>, evidence: &[SessionEvidence<'_>]) -> Option<bool> {
    let [checks] = evidence else {
        return None;
    };
    if checks.session != session
        || !is_valid_runtime_guild_id(session.guild_id)
        || ![session.guild_id, session.channel_id, session.session_id]
            .into_iter()
            .all(concrete)
        || checks.current != Some(true)
        || checks.authorized != Some(true)
        || checks.ordered != Some(true)
    {
        return None;
    }

    Some(checks.guild_messages_intent == Some(true) && checks.message_content_intent == Some(true))
}

fn scoped_message<'a>(
    session: CountingSession<'_>,
    event: &'a NormalizedGatewayEvent,
) -> Option<&'a str> {
    if event.source_op != 0
        || event.event_type.as_str() != "MESSAGE_CREATE"
        || event.guild_id.as_deref() != Some(session.guild_id)
        || event.payload["guild_id"].as_str() != Some(session.guild_id)
        || event.payload["channel_id"].as_str() != Some(session.channel_id)
    {
        return None;
    }
    event.payload["id"].as_str().filter(|id| concrete(id))
}

/// Check the configured channel after compiled dispatch, without inspecting
/// content or accepting a turn. Refresh the inventory and effective access at
/// the trusted evaluation instant after channel or role changes and on retry.
/// Ready covers visibility and the two counting intents only. It grants no
/// permission to inspect a message, send a reply or update a session.
pub fn counting_channel_health(
    session: CountingSession<'_>,
    evidence: &[SessionEvidence<'_>],
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
    now: SystemTime,
    snapshot: &ChannelSnapshot<'_>,
) -> Option<ModuleHealthState> {
    use ModuleHealthState::{
        BrokenReference, IntentRequired, MissingPermission, Ready, SyncRequired,
    };

    let intents = message_intents(session, evidence)?;
    scoped_message(session, event)?;
    if context.guild_id.as_deref() != Some(session.guild_id)
        || context.shard_id != event.source_shard
        || context.event_sequence != event.sequence
        || snapshot.session != session
    {
        return None;
    }

    let mut fresh = snapshot.sync_state == SyncState::Healthy && snapshot.as_of == now;
    let mut ids = HashSet::new();
    let mut visibility = None;
    for channel in snapshot.channels {
        if channel.guild_id != session.guild_id
            || !concrete(channel.channel_id)
            || !ids.insert(channel.channel_id)
        {
            return None;
        }
        fresh &= channel.as_of == now;
        if channel.channel_id == session.channel_id {
            visibility = Some(channel.accessible);
        }
    }

    Some(match visibility {
        _ if !fresh => SyncRequired,
        None => BrokenReference,
        Some(None) => SyncRequired,
        Some(Some(false)) => MissingPermission,
        Some(Some(true)) if !intents => IntentRequired,
        Some(Some(true)) => Ready,
    })
}

fn eligible(session: CountingSession<'_>, turn: &CountingTurn<'_>) -> bool {
    let event = turn.event;
    turn.session == session
        && turn.accepted == Some(true)
        && turn.content_available == Some(true)
        && scoped_message(session, event) == Some(turn.message_id)
        && event.payload["content"]
            .as_str()
            .is_some_and(|body| !body.trim().is_empty())
}

/// Return zero-based input positions of the first accepted occurrence of each
/// message in one bounded, caller-ordered batch. Supply only frames admitted by
/// compiled routing and capability checks. Gateway sequences may change on retry.
///
/// Missing session evidence or ambiguous scope makes the projection unavailable.
/// A masked row never reserves a message ID. No state survives this call.
pub fn accepted_turn_indices(
    session: CountingSession<'_>,
    evidence: &[SessionEvidence<'_>],
    turns: &[CountingTurn<'_>],
) -> Option<Vec<usize>> {
    if !message_intents(session, evidence)? {
        return None;
    }

    let mut seen = HashSet::new();
    let mut indices = Vec::new();
    for (index, turn) in turns.iter().enumerate() {
        if eligible(session, turn) && seen.insert(turn.message_id) {
            indices.push(index);
        }
    }
    Some(indices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::{Duration, UNIX_EPOCH};
    use tjarvis_discord::gateway::{event::RawGatewayEvent, NormalizedGatewayEventType};

    const SESSION: CountingSession<'static> = CountingSession {
        guild_id: "guild",
        channel_id: "channel",
        session_id: "round",
    };
    const VERIFIED: SessionEvidence<'static> = SessionEvidence {
        session: SESSION,
        current: Some(true),
        authorized: Some(true),
        guild_messages_intent: Some(true),
        message_content_intent: Some(true),
        ordered: Some(true),
    };

    const CHANNEL: ChannelCheck<'static> = ChannelCheck {
        guild_id: SESSION.guild_id,
        channel_id: SESSION.channel_id,
        as_of: UNIX_EPOCH,
        accessible: Some(true),
    };

    fn observation() -> (NormalizedGatewayEvent, DispatchContext) {
        let raw = RawGatewayEvent::from_json_str(
            r#"{"op":0,"t":"MESSAGE_CREATE","s":5,"shard":[0,1],"d":{"guild_id":"guild","channel_id":"channel","id":"m"}}"#,
        ).unwrap();
        let event = NormalizedGatewayEvent::from_raw(raw).unwrap();
        let context = DispatchContext {
            guild_id: event.guild_id.clone(),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![],
        };
        (event, context)
    }

    fn inventory<'a>(channels: &'a [ChannelCheck<'a>]) -> ChannelSnapshot<'a> {
        ChannelSnapshot {
            session: SESSION,
            as_of: UNIX_EPOCH,
            sync_state: SyncState::Healthy,
            channels,
        }
    }

    #[test]
    fn deletion_requires_a_complete_current_inventory_and_visibility_expires() {
        use ModuleHealthState::*;
        let (event, context) = observation();
        let health = |now, snapshot: &ChannelSnapshot<'_>| {
            counting_channel_health(SESSION, &[VERIFIED], &event, &context, now, snapshot)
        };
        let later = UNIX_EPOCH + Duration::from_secs(1);
        let mut snapshot = inventory(&[CHANNEL]);
        assert_eq!(health(UNIX_EPOCH, &snapshot), Some(Ready));
        assert_eq!(health(later, &snapshot), Some(SyncRequired));
        snapshot.as_of = later;
        assert_eq!(health(later, &snapshot), Some(SyncRequired));
        let revoked = ChannelCheck {
            as_of: later,
            accessible: Some(false),
            ..CHANNEL
        };
        let rows = [revoked];
        let current = ChannelSnapshot {
            as_of: later,
            ..inventory(&rows)
        };
        assert_eq!(health(later, &current), Some(MissingPermission));

        let mut empty = inventory(&[]);
        empty.sync_state = SyncState::RequiresSync;
        assert_eq!(health(UNIX_EPOCH, &empty), Some(SyncRequired));
        empty.sync_state = SyncState::Healthy;
        assert_eq!(health(UNIX_EPOCH, &empty), Some(BrokenReference));
        let unknown = ChannelCheck {
            accessible: None,
            ..CHANNEL
        };
        assert_eq!(
            health(UNIX_EPOCH, &inventory(&[unknown])),
            Some(SyncRequired)
        );
    }

    #[test]
    fn ambiguous_inventory_or_mismatched_scope_withholds_the_report() {
        let (event, mut context) = observation();
        let report = |context: &DispatchContext, snapshot: &ChannelSnapshot<'_>| {
            counting_channel_health(SESSION, &[VERIFIED], &event, context, UNIX_EPOCH, snapshot)
        };
        let foreign = ChannelCheck {
            guild_id: "other",
            ..CHANNEL
        };
        let denied = ChannelCheck {
            accessible: Some(false),
            ..CHANNEL
        };
        for rows in [
            [CHANNEL, CHANNEL],
            [CHANNEL, foreign],
            [CHANNEL, denied],
            [denied, CHANNEL],
        ] {
            assert_eq!(report(&context, &inventory(&rows)), None);
        }
        let mut previous = inventory(&[CHANNEL]);
        previous.session.session_id = "earlier";
        assert_eq!(report(&context, &previous), None);
        assert_eq!((event.source_shard, event.sequence), (Some(0), Some(5)));
        for shard in [None, Some(1)] {
            context.shard_id = shard;
            assert_eq!(report(&context, &inventory(&[CHANNEL])), None);
        }
        context.shard_id = event.source_shard;
        for sequence in [None, Some(6)] {
            context.event_sequence = sequence;
            assert_eq!(report(&context, &inventory(&[CHANNEL])), None);
        }
    }

    #[test]
    fn only_authorized_sessions_can_diagnose_a_missing_intent() {
        let (event, context) = observation();
        let report = |evidence: &[SessionEvidence<'_>]| {
            counting_channel_health(
                SESSION,
                evidence,
                &event,
                &context,
                UNIX_EPOCH,
                &inventory(&[CHANNEL]),
            )
        };
        let missing = SessionEvidence {
            message_content_intent: None,
            ..VERIFIED
        };
        assert_eq!(report(&[missing]), Some(ModuleHealthState::IntentRequired));
        assert_eq!(report(&[missing, VERIFIED]), None);
        assert_eq!(
            report(&[SessionEvidence {
                authorized: Some(false),
                ..missing
            }]),
            None
        );
    }

    fn frame(id: &str, sequence: Option<u64>) -> NormalizedGatewayEvent {
        let input = json!({
            "op": 0, "t": "MESSAGE_CREATE", "s": sequence,
            "d": {
                "guild_id": SESSION.guild_id, "channel_id": SESSION.channel_id,
                "id": id, "content": "synthetic"
            }
        });
        let raw = RawGatewayEvent::from_json_str(&input.to_string()).unwrap();
        NormalizedGatewayEvent::from_raw(raw).unwrap()
    }

    fn turn<'a>(event: &'a NormalizedGatewayEvent, message_id: &'a str) -> CountingTurn<'a> {
        CountingTurn {
            event,
            session: SESSION,
            message_id,
            content_available: Some(true),
            accepted: Some(true),
        }
    }

    #[test]
    fn caller_order_survives_key_collisions_cross_channel_noise_and_retries() {
        let first = frame("z", None);
        let second = frame("a", None);
        let retry = frame("z", Some(70));
        let mut other = second.clone();
        other.payload["channel_id"] = json!("elsewhere");
        let mut redacted = second.clone();
        redacted.payload["content"] = json!("");
        assert_eq!(first.dedupe_key, second.dedupe_key);
        assert_ne!(first.dedupe_key, retry.dedupe_key);

        let rows = [
            turn(&first, "z"),
            turn(&other, "a"),
            turn(&redacted, "a"),
            turn(&second, "a"),
            turn(&retry, "z"),
            turn(&second, "a"),
        ];
        assert_eq!(
            accepted_turn_indices(SESSION, &[VERIFIED], &rows),
            Some(vec![0, 3])
        );
    }

    #[test]
    fn only_one_verified_session_can_produce_even_an_empty_result() {
        let project =
            |evidence: &[SessionEvidence<'_>]| accepted_turn_indices(SESSION, evidence, &[]);
        assert_eq!(project(&[VERIFIED]), Some(vec![]));
        assert_eq!(project(&[]), None);
        assert_eq!(project(&[VERIFIED, VERIFIED]), None);
        let previous = CountingSession {
            session_id: "previous",
            ..SESSION
        };
        assert_eq!(
            project(&[SessionEvidence {
                session: previous,
                ..VERIFIED
            }]),
            None
        );
        for value in [None, Some(false)] {
            for unresolved in [
                SessionEvidence {
                    current: value,
                    ..VERIFIED
                },
                SessionEvidence {
                    authorized: value,
                    ..VERIFIED
                },
                SessionEvidence {
                    guild_messages_intent: value,
                    ..VERIFIED
                },
                SessionEvidence {
                    message_content_intent: value,
                    ..VERIFIED
                },
                SessionEvidence {
                    ordered: value,
                    ..VERIFIED
                },
            ] {
                assert_eq!(project(&[unresolved]), None);
            }
        }
    }

    #[test]
    fn unconfirmed_turns_do_not_consume_a_later_valid_message() {
        let event = frame("m", Some(42));
        let valid = turn(&event, "m");
        let previous = CountingSession {
            session_id: "previous",
            ..SESSION
        };
        let rows = [
            CountingTurn {
                session: previous,
                ..valid
            },
            CountingTurn {
                content_available: None,
                ..valid
            },
            CountingTurn {
                content_available: Some(false),
                ..valid
            },
            CountingTurn {
                accepted: Some(false),
                ..valid
            },
            CountingTurn {
                accepted: None,
                ..valid
            },
            valid,
        ];
        assert_eq!(
            accepted_turn_indices(SESSION, &[VERIFIED], &rows),
            Some(vec![5])
        );
    }

    #[test]
    fn unresolved_content_is_masked_even_with_affirmative_checks() {
        let mut event = frame("m", Some(7));
        event.payload.as_object_mut().unwrap().remove("content");
        let masked = |event: &NormalizedGatewayEvent| {
            assert_eq!(
                accepted_turn_indices(SESSION, &[VERIFIED], &[turn(event, "m")]),
                Some(vec![])
            );
        };
        masked(&event);
        for value in [json!(null), json!(42), json!(""), json!(" \t\n")] {
            event.payload["content"] = value;
            masked(&event);
        }
    }

    #[test]
    fn exact_dispatch_and_message_scope_are_required() {
        let original = frame("m", Some(1));
        let masked = |event: &NormalizedGatewayEvent| {
            assert_eq!(
                accepted_turn_indices(SESSION, &[VERIFIED], &[turn(event, "m")]),
                Some(vec![])
            );
        };
        for field in ["guild_id", "channel_id", "id"] {
            let mut changed = original.clone();
            changed.payload[field] = json!("other");
            masked(&changed);
        }
        let mut changed = original.clone();
        changed.guild_id = Some("other".into());
        masked(&changed);
        let mut changed = original.clone();
        changed.event_type = NormalizedGatewayEventType::from_raw(Some("MESSAGE_UPDATE"));
        masked(&changed);
        let mut changed = original;
        changed.source_op = 10;
        masked(&changed);
    }
}
