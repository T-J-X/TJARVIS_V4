//! Offline observations for already routed guild voice updates.

use tjarvis_discord::gateway::{NormalizedGatewayEvent, SyncState};

/// Absence of a prior observation cannot establish a disconnected state.
#[derive(Clone, Copy)]
pub enum PriorChannel<'a> {
    Unknown,
    Disconnected,
    Connected(&'a str),
}

/// Independently verified evidence for one member. Keep identifiers private.
pub struct VoiceEvidence<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    /// Expected voice session for this update. A new join can start a new session.
    pub session_id: &'a str,
    pub guild_voice_states_intent: Option<bool>,
    pub sync_state: SyncState,
    pub prior: PriorChannel<'a>,
    pub shard_id: u32,
    pub previous_sequence: u64,
    /// Supply only after verifying the same gateway epoch and complete ordering
    /// since the prior observation, including across a resume. Sequence gaps
    /// alone prove neither continuity nor the identity of a voice session.
    pub ordered_sequence: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceChange {
    Join,
    Move,
    Leave,
}

fn concrete(id: &str) -> bool {
    !id.is_empty()
        && id != "*"
        && !id
            .chars()
            .any(|c| c == ':' || c.is_control() || c.is_whitespace())
}

/// Compare the caller's selected guild and member with a single routed frame.
/// The caller supplies current evidence for each observation and handles replay.
/// A change says nothing about room ownership, occupancy or permission to act.
pub fn observe_voice(
    guild_id: &str,
    user_id: &str,
    event: &NormalizedGatewayEvent,
    evidence: &VoiceEvidence<'_>,
) -> Option<VoiceChange> {
    let sequence = evidence.ordered_sequence?;
    if event.source_op != 0
        || event.event_type.as_str() != "VOICE_STATE_UPDATE"
        || event.source_shard != Some(evidence.shard_id)
        || event.sequence != Some(sequence)
        || sequence <= evidence.previous_sequence
        || evidence.sync_state != SyncState::Healthy
        || evidence.guild_voice_states_intent != Some(true)
        || ![guild_id, user_id, evidence.session_id]
            .into_iter()
            .all(concrete)
        || evidence.guild_id != guild_id
        || evidence.user_id != user_id
        || event.guild_id.as_deref() != Some(guild_id)
        || event.payload.get("guild_id")?.as_str()? != guild_id
        || event.payload.get("user_id")?.as_str()? != user_id
        || event.payload.get("session_id")?.as_str()? != evidence.session_id
    {
        return None;
    }

    // JSON indexing turns a missing field into null, which would fabricate a leave.
    let channel = event.payload.get("channel_id")?;
    let current = if channel.is_null() {
        None
    } else {
        Some(channel.as_str().filter(|id| concrete(id))?)
    };
    match (evidence.prior, current) {
        (PriorChannel::Disconnected, Some(_)) => Some(VoiceChange::Join),
        (PriorChannel::Connected(old), Some(new)) if concrete(old) && old != new => {
            Some(VoiceChange::Move)
        }
        (PriorChannel::Connected(old), None) if concrete(old) => Some(VoiceChange::Leave),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use tjarvis_discord::gateway::event::RawGatewayEvent;

    fn evidence() -> VoiceEvidence<'static> {
        VoiceEvidence {
            guild_id: "guild-A",
            user_id: "user-A",
            session_id: "voice-A",
            guild_voice_states_intent: Some(true),
            sync_state: SyncState::Healthy,
            prior: PriorChannel::Connected("room-A"),
            shard_id: 1,
            previous_sequence: 7,
            ordered_sequence: Some(11),
        }
    }

    fn frame(channel: Value) -> NormalizedGatewayEvent {
        let input = json!({
            "op": 0, "t": "VOICE_STATE_UPDATE", "s": 11, "shard": [1, 2],
            "d": {"guild_id":"guild-A", "user_id":"user-A", "session_id":"voice-A", "channel_id":channel}
        });
        let raw = RawGatewayEvent::from_json_str(&input.to_string()).unwrap();
        NormalizedGatewayEvent::from_raw(raw).unwrap()
    }

    fn observe(event: &NormalizedGatewayEvent, prior: &VoiceEvidence<'_>) -> Option<VoiceChange> {
        observe_voice("guild-A", "user-A", event, prior)
    }

    #[test]
    fn only_known_channel_transitions_produce_an_observation() {
        use PriorChannel::*;
        use VoiceChange::*;
        for (prior, channel, expected) in [
            (Disconnected, json!("room-B"), Some(Join)),
            (Connected("room-A"), json!("room-B"), Some(Move)),
            (Connected("room-A"), Value::Null, Some(Leave)),
            (Connected("room-A"), json!("room-A"), None),
            (Disconnected, Value::Null, None),
            (Unknown, Value::Null, None),
            (Unknown, json!("room-B"), None),
        ] {
            let facts = VoiceEvidence {
                prior,
                ..evidence()
            };
            assert_eq!(observe(&frame(channel), &facts), expected);
        }
    }

    #[test]
    fn incomplete_or_malformed_updates_cannot_imply_a_leave_or_move() {
        for key in ["channel_id", "guild_id", "user_id", "session_id"] {
            let mut event = frame(Value::Null);
            event.payload.as_object_mut().unwrap().remove(key);
            assert_eq!(observe(&event, &evidence()), None);
            for value in [json!(42), json!(false), json!([]), json!({})] {
                event.payload[key] = value;
                assert_eq!(observe(&event, &evidence()), None);
            }
        }
        for bad in ["", "*", " room", "room ", "room\nA", "room:B"] {
            assert_eq!(observe(&frame(json!(bad)), &evidence()), None);
            let facts = VoiceEvidence {
                prior: PriorChannel::Connected(bad),
                ..evidence()
            };
            assert_eq!(observe(&frame(Value::Null), &facts), None);
        }
    }

    #[test]
    fn caller_prior_and_frame_must_agree_on_member_guild_and_session() {
        let event = frame(Value::Null);
        assert_eq!(
            observe_voice("guild-B", "user-A", &event, &evidence()),
            None
        );
        assert_eq!(
            observe_voice("guild-A", "user-B", &event, &evidence()),
            None
        );
        for facts in [
            VoiceEvidence {
                guild_id: "guild-B",
                ..evidence()
            },
            VoiceEvidence {
                user_id: "user-B",
                ..evidence()
            },
            VoiceEvidence {
                session_id: "voice-B",
                ..evidence()
            },
        ] {
            assert_eq!(observe(&event, &facts), None);
        }
        for key in ["guild_id", "user_id", "session_id"] {
            let mut wrong = event.clone();
            wrong.payload[key] = json!("other");
            assert_eq!(observe(&wrong, &evidence()), None);
        }
        let mut wrong = event;
        wrong.guild_id = Some("guild-B".into());
        assert_eq!(observe(&wrong, &evidence()), None);
    }

    #[test]
    fn stale_or_unconfirmed_observations_stay_unspecified() {
        let event = frame(Value::Null);
        for facts in [
            VoiceEvidence {
                guild_voice_states_intent: None,
                ..evidence()
            },
            VoiceEvidence {
                guild_voice_states_intent: Some(false),
                ..evidence()
            },
            VoiceEvidence {
                sync_state: SyncState::RequiresSync,
                ..evidence()
            },
            VoiceEvidence {
                shard_id: 0,
                ..evidence()
            },
            VoiceEvidence {
                ordered_sequence: None,
                ..evidence()
            },
            VoiceEvidence {
                ordered_sequence: Some(10),
                ..evidence()
            },
            VoiceEvidence {
                previous_sequence: 11,
                ..evidence()
            },
            VoiceEvidence {
                previous_sequence: 12,
                ..evidence()
            },
        ] {
            assert_eq!(observe(&event, &facts), None);
        }
    }

    #[test]
    fn require_exact_dispatch_and_stream_metadata() {
        let mut event = frame(Value::Null);
        for name in [
            "GUILD_VOICE_STATE_UPDATE",
            "voice_state_update",
            "VOICE_SERVER_UPDATE",
        ] {
            event.event_type =
                tjarvis_discord::gateway::NormalizedGatewayEventType::from_raw(Some(name));
            assert_eq!(observe(&event, &evidence()), None);
        }
        let mut event = frame(Value::Null);
        event.source_op = 10;
        assert_eq!(observe(&event, &evidence()), None);
        event.source_op = 0;
        event.sequence = None;
        assert_eq!(observe(&event, &evidence()), None);
        event.sequence = Some(11);
        event.source_shard = None;
        assert_eq!(observe(&event, &evidence()), None);
    }
}
