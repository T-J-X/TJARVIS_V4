//! Offline first-participation check for one giveaway reaction.
//! No entry, draw, notification or persistent state is created here.

use tjarvis_core::is_valid_runtime_guild_id;
use tjarvis_discord::gateway::NormalizedGatewayEvent;

/// One giveaway on one independently selected post.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct GiveawayRef<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
}

/// Current target and stream bounds supplied independently of the payload.
#[derive(Clone, Copy)]
pub struct GiveawayScope<'a> {
    pub target: GiveawayRef<'a>,
    pub bot_user_id: &'a str,
    pub authorized: Option<bool>,
    /// The giveaway is open for this observation and still open at review.
    pub open: Option<bool>,
    /// Independently confirmed GUILD_MESSAGE_REACTIONS availability.
    pub reactions_intent: Option<bool>,
    /// Nonsecret label for the independently verified gateway stream.
    /// Change it when continuity is lost. Never use a Discord session ID.
    pub gateway_epoch: &'a str,
    pub shard_id: u32,
    /// Last processed sequence in the same shard session.
    pub previous_sequence: u64,
    /// Exact current frame after verifying session continuity and ordering.
    /// Supply None on gaps, unknown session identity or unverified resumes.
    pub ordered_sequence: Option<u64>,
}

/// Verified for this post, actor and exact reaction in the current session.
/// The caller resolves bot status and reaction acceptance independently.
/// Do not infer these decisions from nested JSON or a gateway dedupe key.
#[derive(Clone, Copy)]
pub struct EntrantEvidence<'a> {
    pub target: GiveawayRef<'a>,
    pub user_id: &'a str,
    /// Bind these decisions to the stream where they were verified.
    pub gateway_epoch: &'a str,
    pub shard_id: u32,
    pub sequence: u64,
    pub current: Option<bool>,
    pub participation_approved: Option<bool>,
    pub reaction_accepted: Option<bool>,
    pub is_bot: Option<bool>,
    /// A fresh per-participant decision across all reactions on this giveaway.
    pub already_entered: Option<bool>,
}

fn concrete(id: &str) -> bool {
    !id.is_empty()
        && !id
            .chars()
            .any(|c| matches!(c, '*' | ':') || c.is_control() || c.is_whitespace())
}

/// Consider an already routed reaction only after compiled access and
/// capability checks. Pass all matching evidence, including duplicates.
/// A true result is advisory. Refresh both stream bounds and entrant facts
/// on every attempt. This function cannot reserve an entry or consume a frame.
#[must_use]
pub fn is_first_candidate(
    event: &NormalizedGatewayEvent,
    scope: GiveawayScope<'_>,
    entrants: &[EntrantEvidence<'_>],
) -> bool {
    let [entrant] = entrants else {
        return false;
    };
    let Some(sequence) = scope.ordered_sequence else {
        return false;
    };
    let target = scope.target;
    if entrant.target != target
        || entrant.gateway_epoch != scope.gateway_epoch
        || !is_valid_runtime_guild_id(target.guild_id)
        || ![
            target.guild_id,
            target.channel_id,
            target.message_id,
            scope.bot_user_id,
            scope.gateway_epoch,
            entrant.user_id,
        ]
        .into_iter()
        .all(concrete)
        || entrant.user_id == scope.bot_user_id
        || scope.authorized != Some(true)
        || scope.open != Some(true)
        || scope.reactions_intent != Some(true)
        || entrant.current != Some(true)
        || entrant.participation_approved != Some(true)
        || entrant.reaction_accepted != Some(true)
        || entrant.is_bot != Some(false)
        || entrant.already_entered != Some(false)
    {
        return false;
    }

    let field = |name: &str| event.payload.get(name).and_then(|value| value.as_str());
    event.source_op == 0
        && event.event_type.as_str() == "MESSAGE_REACTION_ADD"
        && sequence > scope.previous_sequence
        && event.sequence == Some(sequence)
        && entrant.sequence == sequence
        && event.source_shard == Some(scope.shard_id)
        && entrant.shard_id == scope.shard_id
        && event.guild_id.as_deref() == Some(target.guild_id)
        && field("guild_id") == Some(target.guild_id)
        && field("channel_id") == Some(target.channel_id)
        && field("message_id") == Some(target.message_id)
        && field("user_id") == Some(entrant.user_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tjarvis_discord::gateway::{event::RawGatewayEvent, NormalizedGatewayEventType};

    const POST: GiveawayRef<'static> = GiveawayRef {
        guild_id: "guild",
        channel_id: "announcements",
        message_id: "giveaway",
    };
    const SCOPE: GiveawayScope<'static> = GiveawayScope {
        target: POST,
        bot_user_id: "self",
        authorized: Some(true),
        open: Some(true),
        reactions_intent: Some(true),
        gateway_epoch: "stream-a",
        shard_id: 1,
        previous_sequence: 40,
        ordered_sequence: Some(42),
    };
    const FACTS: EntrantEvidence<'static> = EntrantEvidence {
        target: POST,
        user_id: "member",
        gateway_epoch: "stream-a",
        shard_id: 1,
        sequence: 42,
        current: Some(true),
        participation_approved: Some(true),
        reaction_accepted: Some(true),
        is_bot: Some(false),
        already_entered: Some(false),
    };

    fn frame(user: &str, sequence: u64) -> NormalizedGatewayEvent {
        let input = json!({
            "op": 0, "t": "MESSAGE_REACTION_ADD", "s": sequence, "shard": [1, 2],
            "d": {
                "guild_id": POST.guild_id, "channel_id": POST.channel_id,
                "message_id": POST.message_id, "user_id": user
            }
        });
        let raw = RawGatewayEvent::from_json_str(&input.to_string()).unwrap();
        NormalizedGatewayEvent::from_raw(raw).unwrap()
    }

    #[test]
    fn a_new_gateway_sequence_does_not_reset_participation() {
        let first = frame("member", 42);
        assert!(is_first_candidate(&first, SCOPE, &[FACTS]));

        let next = GiveawayScope {
            previous_sequence: 42,
            ordered_sequence: Some(43),
            ..SCOPE
        };
        assert!(!is_first_candidate(&first, next, &[FACTS]));
        let retry = frame("member", 43);
        let entered = EntrantEvidence {
            sequence: 43,
            already_entered: Some(true),
            ..FACTS
        };
        assert!(!is_first_candidate(&retry, next, &[entered]));
        assert!(!is_first_candidate(&retry, next, &[FACTS]));

        let other = EntrantEvidence {
            user_id: "second",
            sequence: 43,
            ..FACTS
        };
        let second = frame("second", 43);
        assert_eq!(second.dedupe_key, retry.dedupe_key);
        assert!(!is_first_candidate(&retry, next, &[other]));
        assert!(is_first_candidate(&second, next, &[other]));
    }

    #[test]
    fn own_reaction_is_excluded_even_when_classified_as_human() {
        let own = EntrantEvidence {
            user_id: SCOPE.bot_user_id,
            ..FACTS
        };
        assert!(!is_first_candidate(&frame("self", 42), SCOPE, &[own]));
        let event = frame("member", 42);
        for flag in [None, Some(true)] {
            let mut bot = FACTS;
            bot.is_bot = flag;
            assert!(!is_first_candidate(&event, SCOPE, &[bot]));
            let mut prior = FACTS;
            prior.already_entered = flag;
            assert!(!is_first_candidate(&event, SCOPE, &[prior]));
        }
    }

    #[test]
    fn unknown_or_conflicting_facts_cannot_authorize_a_candidate() {
        let event = frame("member", 42);
        assert!(!is_first_candidate(&event, SCOPE, &[]));
        assert!(!is_first_candidate(&event, SCOPE, &[FACTS, FACTS]));
        for flag in [None, Some(false)] {
            let mut stale = FACTS;
            stale.current = flag;
            let mut denied = FACTS;
            denied.participation_approved = flag;
            let mut wrong_reaction = FACTS;
            wrong_reaction.reaction_accepted = flag;
            for invalid in [stale, denied, wrong_reaction] {
                assert!(!is_first_candidate(&event, SCOPE, &[invalid]));
                assert!(!is_first_candidate(&event, SCOPE, &[invalid, FACTS]));
                assert!(!is_first_candidate(&event, SCOPE, &[FACTS, invalid]));
            }
            let mut closed = SCOPE;
            closed.open = flag;
            let mut no_access = SCOPE;
            no_access.authorized = flag;
            let mut no_intent = SCOPE;
            no_intent.reactions_intent = flag;
            for scope in [closed, no_access, no_intent] {
                assert!(!is_first_candidate(&event, scope, &[FACTS]));
            }
        }
    }

    #[test]
    fn reused_shard_and_sequence_cannot_reuse_previous_stream_decisions() {
        let mut event = frame("member", 42);
        let next = GiveawayScope {
            gateway_epoch: "stream-b",
            ..SCOPE
        };
        // Payload metadata cannot attest to the stream that supplied the facts.
        event.payload["gateway_epoch"] = json!(FACTS.gateway_epoch);
        assert!(!is_first_candidate(&event, next, &[FACTS]));
        let fresh = EntrantEvidence {
            gateway_epoch: next.gateway_epoch,
            ..FACTS
        };
        assert!(!is_first_candidate(&event, SCOPE, &[fresh]));
        assert!(is_first_candidate(&event, next, &[fresh]));
    }

    #[test]
    fn matching_invalid_stream_labels_cannot_establish_continuity() {
        let event = frame("member", 42);
        for gateway_epoch in ["", "*", "run:*", "test run", "stream\n"] {
            let scope = GiveawayScope {
                gateway_epoch,
                ..SCOPE
            };
            let facts = EntrantEvidence {
                gateway_epoch,
                ..FACTS
            };
            assert!(!is_first_candidate(&event, scope, &[facts]));
        }
    }

    #[test]
    fn the_current_frame_requires_independent_shard_and_order_bounds() {
        let event = frame("member", 42);
        for expected in [None, Some(41), Some(43)] {
            let mut scope = SCOPE;
            scope.ordered_sequence = expected;
            assert!(!is_first_candidate(&event, scope, &[FACTS]));
            let mut changed = event.clone();
            changed.sequence = expected;
            assert!(!is_first_candidate(&changed, SCOPE, &[FACTS]));
        }
        for previous in [42, 43, u64::MAX] {
            let mut scope = SCOPE;
            scope.previous_sequence = previous;
            assert!(!is_first_candidate(&event, scope, &[FACTS]));
        }
        let mut foreign = FACTS;
        foreign.shard_id = 0;
        assert!(!is_first_candidate(&event, SCOPE, &[foreign]));
        for shard in [None, Some(0)] {
            let mut changed = event.clone();
            changed.source_shard = shard;
            assert!(!is_first_candidate(&changed, SCOPE, &[FACTS]));
        }
    }

    #[test]
    fn no_removals_control_frames_or_foreign_posts() {
        let event = frame("member", 42);
        let mut removal = event.clone();
        removal.event_type = NormalizedGatewayEventType::from_raw(Some("MESSAGE_REACTION_REMOVE"));
        let mut control = event.clone();
        control.source_op = 10;
        let mut foreign = event.clone();
        foreign.guild_id = Some("other".into());
        for invalid in [removal, control, foreign] {
            assert!(!is_first_candidate(&invalid, SCOPE, &[FACTS]));
        }
        for key in ["guild_id", "channel_id", "message_id", "user_id"] {
            let mut changed = event.clone();
            changed.payload.as_object_mut().unwrap().remove(key);
            assert!(!is_first_candidate(&changed, SCOPE, &[FACTS]));
            for value in [json!(null), json!(42), json!("other")] {
                changed.payload[key] = value;
                assert!(!is_first_candidate(&changed, SCOPE, &[FACTS]));
            }
        }
        let mut elsewhere = FACTS;
        elsewhere.target.channel_id = "other";
        assert!(!is_first_candidate(&event, SCOPE, &[elsewhere]));
        let mut wrong_post = SCOPE;
        wrong_post.target.message_id = "other";
        assert!(!is_first_candidate(&event, wrong_post, &[FACTS]));
    }

    #[test]
    fn matching_malformed_identifiers_do_not_establish_identity() {
        for id in ["", "*", "a*b", "a:b", " member", "a b", "a\0"] {
            let mut invalid = FACTS;
            invalid.user_id = id;
            assert!(!is_first_candidate(&frame(id, 42), SCOPE, &[invalid]));
            let mut scope = SCOPE;
            scope.bot_user_id = id;
            assert!(!is_first_candidate(&frame("member", 42), scope, &[FACTS]));
        }
    }
}
