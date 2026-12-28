//! Offline count of distinct voters in one complete batch of reaction adds.

use std::collections::HashSet;
use std::time::SystemTime;

use tjarvis_discord::gateway::NormalizedGatewayEvent;

/// The caller selects this public suggestion independently of the frames.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SuggestionRef<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
}

/// Current evidence for this exact target and batch. Supply only the records
/// for that target, preserving duplicates and any conflicting classifications.
#[derive(Clone, Copy)]
pub struct SuggestionEvidence<'a> {
    pub target: SuggestionRef<'a>,
    /// Evaluation instant for this batch's current visibility, access and coverage.
    pub as_of: SystemTime,
    /// Confirm a current public suggestion open to voting. Reports never qualify.
    pub public_and_open: Option<bool>,
    /// The caller has verified current access to count votes on this target.
    pub authorized: Option<bool>,
    /// Independent confirmation of GUILD_MESSAGE_REACTIONS availability.
    pub reactions_intent: Option<bool>,
    /// The caller bounded this batch and verified uninterrupted coverage.
    pub complete: Option<bool>,
}

/// Pair an already gated frame with independent decisions for this exact
/// suggestion, voter and reaction. Never derive eligibility from the payload.
#[derive(Clone, Copy)]
pub struct VoterReaction<'a> {
    pub event: &'a NormalizedGatewayEvent,
    pub target: SuggestionRef<'a>,
    pub user_id: &'a str,
    /// When the voter and reaction were rechecked, independent of event time.
    pub as_of: SystemTime,
    pub eligible: Option<bool>,
    pub accepted: Option<bool>,
}

fn concrete(id: &str) -> bool {
    !id.is_empty()
        && id != "*"
        && !id
            .chars()
            .any(|c| c == ':' || c.is_whitespace() || c.is_control())
}

/// Supply only reaction adds admitted by the compiled module and capability
/// checks. Any unresolved row makes the entire count unavailable, even on
/// replay. The count covers this batch alone and says nothing about removals.
///
/// Pin one trusted evaluation instant per attempt. Recheck the target and
/// every reaction for that instant, including historical additions. The
/// caller must verify freshness. Matching stamps alone cannot establish it.
pub fn count_voters(
    target: SuggestionRef<'_>,
    as_of: SystemTime,
    evidence: &[SuggestionEvidence<'_>],
    reactions: &[VoterReaction<'_>],
) -> Option<usize> {
    let [current] = evidence else {
        return None;
    };
    if current.target != target
        || current.as_of != as_of
        || !concrete(target.guild_id)
        || !concrete(target.channel_id)
        || !concrete(target.message_id)
        || current.public_and_open != Some(true)
        || current.authorized != Some(true)
        || current.reactions_intent != Some(true)
        || current.complete != Some(true)
    {
        return None;
    }

    let mut voters = HashSet::new();
    for row in reactions {
        let event = row.event;
        if row.target != target
            || row.as_of != as_of
            || row.eligible != Some(true)
            || row.accepted != Some(true)
            || !concrete(row.user_id)
            || event.source_op != 0
            || event.event_type.as_str() != "MESSAGE_REACTION_ADD"
            || event.guild_id.as_deref() != Some(target.guild_id)
            || event.payload.get("guild_id")?.as_str()? != target.guild_id
            || event.payload.get("channel_id")?.as_str()? != target.channel_id
            || event.payload.get("message_id")?.as_str()? != target.message_id
            || event.payload.get("user_id")?.as_str()? != row.user_id
        {
            return None;
        }
        voters.insert(row.user_id);
    }
    Some(voters.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::{Duration, UNIX_EPOCH};
    use tjarvis_discord::gateway::{event::RawGatewayEvent, NormalizedGatewayEventType};

    const TARGET: SuggestionRef<'static> = SuggestionRef {
        guild_id: "guild",
        channel_id: "channel",
        message_id: "suggestion",
    };
    const CURRENT: SuggestionEvidence<'static> = SuggestionEvidence {
        target: TARGET,
        as_of: UNIX_EPOCH,
        public_and_open: Some(true),
        authorized: Some(true),
        reactions_intent: Some(true),
        complete: Some(true),
    };

    fn frame(user_id: &str, sequence: Option<u64>) -> NormalizedGatewayEvent {
        let raw = json!({
            "op": 0, "t": "MESSAGE_REACTION_ADD", "s": sequence,
            "d": {
                "guild_id": TARGET.guild_id, "channel_id": TARGET.channel_id,
                "message_id": TARGET.message_id, "user_id": user_id
            }
        });
        let raw = RawGatewayEvent::from_json_str(&raw.to_string()).unwrap();
        NormalizedGatewayEvent::from_raw(raw).unwrap()
    }

    fn reaction<'a>(event: &'a NormalizedGatewayEvent, user_id: &'a str) -> VoterReaction<'a> {
        VoterReaction {
            event,
            target: TARGET,
            user_id,
            as_of: UNIX_EPOCH,
            eligible: Some(true),
            accepted: Some(true),
        }
    }

    #[test]
    fn distinct_voters_survive_sequence_collisions_and_replays() {
        let first = frame("a", None);
        let second = frame("A", None);
        let replay = frame("a", Some(9));
        assert_eq!(first.dedupe_key, second.dedupe_key);
        let a = reaction(&first, "a");
        let b = reaction(&second, "A");
        let retry = reaction(&replay, "a");
        for rows in [[a, a, b, retry], [retry, b, a, a]] {
            assert_eq!(count_voters(TARGET, UNIX_EPOCH, &[CURRENT], &rows), Some(2));
        }
        assert_eq!(
            count_voters(TARGET, UNIX_EPOCH, &[CURRENT], &[retry]),
            Some(1)
        );
    }

    #[test]
    fn a_retry_can_count_an_earlier_addition_after_rechecking_it() {
        let event = frame("a", Some(3));
        let original = reaction(&event, "a");
        let later = UNIX_EPOCH + Duration::from_secs(1);
        assert_eq!(
            count_voters(TARGET, UNIX_EPOCH, &[CURRENT], &[original]),
            Some(1)
        );
        assert_eq!(count_voters(TARGET, later, &[CURRENT], &[original]), None);

        let refreshed = SuggestionEvidence {
            as_of: later,
            ..CURRENT
        };
        let checked = VoterReaction {
            as_of: later,
            ..original
        };
        let retry = frame("a", Some(9));
        let replay = VoterReaction {
            event: &retry,
            ..checked
        };
        assert_eq!(
            count_voters(TARGET, later, &[refreshed], &[checked, replay]),
            Some(1)
        );
        let revoked = VoterReaction {
            eligible: Some(false),
            ..checked
        };
        assert_eq!(
            count_voters(TARGET, later, &[refreshed], &[revoked, replay]),
            None
        );
    }

    #[test]
    fn stale_or_future_decisions_invalidate_empty_batches_and_replays() {
        let tick = Duration::from_secs(1);
        let now = UNIX_EPOCH + tick;
        let event = frame("a", None);
        let current = SuggestionEvidence {
            as_of: now,
            ..CURRENT
        };
        let valid = VoterReaction {
            as_of: now,
            ..reaction(&event, "a")
        };
        assert_eq!(count_voters(TARGET, now, &[current], &[]), Some(0));
        for as_of in [UNIX_EPOCH, now + tick] {
            let other = SuggestionEvidence { as_of, ..current };
            assert_eq!(count_voters(TARGET, now, &[other], &[]), None);
            assert_eq!(count_voters(TARGET, now, &[other], &[valid]), None);
            let replay = VoterReaction { as_of, ..valid };
            for rows in [[valid, replay], [replay, valid]] {
                assert_eq!(count_voters(TARGET, now, &[current], &rows), None);
            }
        }
    }

    #[test]
    fn zero_requires_a_unique_public_target_and_confirmed_coverage() {
        assert_eq!(count_voters(TARGET, UNIX_EPOCH, &[CURRENT], &[]), Some(0));
        assert_eq!(count_voters(TARGET, UNIX_EPOCH, &[], &[]), None);
        let report = SuggestionEvidence {
            public_and_open: Some(false),
            ..CURRENT
        };
        for rows in [[CURRENT, CURRENT], [report, CURRENT], [CURRENT, report]] {
            assert_eq!(count_voters(TARGET, UNIX_EPOCH, &rows, &[]), None);
        }
        for flag in [None, Some(false)] {
            for row in [
                SuggestionEvidence {
                    public_and_open: flag,
                    ..CURRENT
                },
                SuggestionEvidence {
                    authorized: flag,
                    ..CURRENT
                },
                SuggestionEvidence {
                    reactions_intent: flag,
                    ..CURRENT
                },
                SuggestionEvidence {
                    complete: flag,
                    ..CURRENT
                },
            ] {
                assert_eq!(count_voters(TARGET, UNIX_EPOCH, &[row], &[]), None);
                let event = frame("a", None);
                assert_eq!(
                    count_voters(TARGET, UNIX_EPOCH, &[row], &[reaction(&event, "a")]),
                    None
                );
            }
        }
    }

    #[test]
    fn invalid_evidence_cannot_hide_behind_a_valid_vote() {
        let event = frame("a", Some(5));
        let valid = reaction(&event, "a");
        for flag in [None, Some(false)] {
            let mut revoked = valid;
            revoked.eligible = flag;
            let mut unaccepted = valid;
            unaccepted.accepted = flag;
            for rejected in [revoked, unaccepted] {
                for rows in [[valid, rejected], [rejected, valid]] {
                    assert_eq!(count_voters(TARGET, UNIX_EPOCH, &[CURRENT], &rows), None);
                }
            }
        }
    }

    #[test]
    fn caller_target_and_both_independent_bindings_must_agree() {
        let event = frame("a", None);
        let valid = reaction(&event, "a");
        let mut other = TARGET;
        other.channel_id = "private";
        let evidence = SuggestionEvidence {
            target: other,
            ..CURRENT
        };
        let row = VoterReaction {
            target: other,
            ..valid
        };
        assert_eq!(
            count_voters(TARGET, UNIX_EPOCH, &[evidence], &[valid]),
            None
        );
        assert_eq!(count_voters(TARGET, UNIX_EPOCH, &[CURRENT], &[row]), None);
        assert_eq!(count_voters(other, UNIX_EPOCH, &[CURRENT], &[valid]), None);
    }

    #[test]
    fn every_payload_identifier_must_be_an_exact_string() {
        let event = frame("a", None);
        let valid = reaction(&event, "a");
        for key in ["guild_id", "channel_id", "message_id", "user_id"] {
            for value in [json!("other"), json!(null), json!(42)] {
                let mut bad = event.clone();
                bad.payload[key] = value;
                let rows = [valid, reaction(&bad, "a")];
                assert_eq!(count_voters(TARGET, UNIX_EPOCH, &[CURRENT], &rows), None);
            }
        }
    }

    #[test]
    fn reject_wrong_frame_type_and_normalized_scope() {
        let mut wrong_op = frame("a", None);
        wrong_op.source_op = 10;
        let mut removal = frame("a", None);
        removal.event_type = NormalizedGatewayEventType::from_raw(Some("MESSAGE_REACTION_REMOVE"));
        let mut foreign = frame("a", None);
        foreign.guild_id = Some("other".into());
        for event in [wrong_op, removal, foreign] {
            let rows = [reaction(&event, "a")];
            assert_eq!(count_voters(TARGET, UNIX_EPOCH, &[CURRENT], &rows), None);
        }
    }

    #[test]
    fn matching_but_malformed_identifiers_still_fail() {
        for id in ["", "*", " a", "x:y", "x y", "a\0"] {
            let target = SuggestionRef {
                message_id: id,
                ..TARGET
            };
            let evidence = SuggestionEvidence { target, ..CURRENT };
            assert_eq!(count_voters(target, UNIX_EPOCH, &[evidence], &[]), None);
            let event = frame(id, None);
            let rows = [reaction(&event, id)];
            assert_eq!(count_voters(TARGET, UNIX_EPOCH, &[CURRENT], &rows), None);
        }
    }
}
