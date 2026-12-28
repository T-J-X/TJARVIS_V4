//! Offline projection of previously accepted turns in one counting session.

use std::collections::HashSet;

use tjarvis_core::is_valid_runtime_guild_id;
use tjarvis_discord::gateway::NormalizedGatewayEvent;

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
    /// Only confirm for accessible, unambiguous original content. Withhold
    /// for repeated content fields, which normalization cannot disambiguate.
    pub content_available: Option<bool>,
    /// The caller verified acceptance for this session, message and content.
    pub accepted: Option<bool>,
}

fn concrete(id: &str) -> bool {
    !id.is_empty()
        && !id
            .chars()
            .any(|c| matches!(c, '*' | ':') || c.is_control() || c.is_whitespace())
}

fn eligible(session: CountingSession<'_>, turn: &CountingTurn<'_>) -> bool {
    let event = turn.event;
    turn.session == session
        && turn.accepted == Some(true)
        && turn.content_available == Some(true)
        && concrete(turn.message_id)
        && event.source_op == 0
        && event.event_type.as_str() == "MESSAGE_CREATE"
        && event.guild_id.as_deref() == Some(session.guild_id)
        && event.payload["guild_id"].as_str() == Some(session.guild_id)
        && event.payload["channel_id"].as_str() == Some(session.channel_id)
        && event.payload["id"].as_str() == Some(turn.message_id)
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
        || checks.guild_messages_intent != Some(true)
        || checks.message_content_intent != Some(true)
        || checks.ordered != Some(true)
    {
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
