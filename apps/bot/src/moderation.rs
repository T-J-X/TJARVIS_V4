//! Offline Auto-Mod content, literal and count checks after routing. No enforcement.

pub mod literal;

use std::time::SystemTime;

use tjarvis_discord::gateway::NormalizedGatewayEvent;
use tjarvis_modules::moderation::content_check::{
    check_content, ContentContext, ContentEvent, ContentReadiness, ContentRule,
};
use tjarvis_modules::moderation::mentions::{
    compare_mentions, valid_observation_id, MentionAccess, MentionComparison, MentionRule,
    MentionSnapshot, MentionWindow,
};

/// Independently verified read and completeness decisions for this exact
/// message and rule. Use false if either decision is uncertain.
#[derive(Clone, Copy)]
pub struct ContentEvidence<'a> {
    pub guild_id: &'a str,
    pub rule_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
    /// The instant for which these decisions are valid, independent of the frame.
    pub as_of: SystemTime,
    pub read_authorized: bool,
    pub content_complete: bool,
}

fn concrete(id: &str) -> bool {
    !id.is_empty()
        && id != "*"
        && !id
            .chars()
            .any(|c| c == ':' || c.is_control() || c.is_whitespace())
}

fn bound_evidence<'a>(
    context: ContentContext<'_>,
    event: &NormalizedGatewayEvent,
    as_of: SystemTime,
    evidence: &[ContentEvidence<'a>],
) -> Option<ContentEvidence<'a>> {
    let ([check], Some(guild_id)) = (evidence, event.guild_id.as_deref()) else {
        return None;
    };
    let field = |name: &str| event.payload.get(name).and_then(|value| value.as_str());
    if event.source_op != 0
        || check.as_of != as_of
        || check.guild_id != context.trusted_guild_id
        || check.rule_id != context.trusted_rule_id
        || !concrete(check.channel_id)
        || !concrete(check.message_id)
        || guild_id != check.guild_id
        || field("guild_id") != Some(check.guild_id)
        || field("channel_id") != Some(check.channel_id)
        || field("id") != Some(check.message_id)
    {
        return None;
    }

    Some(*check)
}

/// Compare verified counts only after a current worker route and an
/// independent decision on this exact create frame. The caller authenticates
/// the actor, requester, read source and intent. No payload count or body is
/// used. A complete window for this frame must include the observed message.
pub fn preview_mention_window<'a>(
    context: ContentContext<'_>,
    event: &NormalizedGatewayEvent,
    window: MentionWindow<'_>,
    rules: &[MentionRule<'_>],
    access: &[MentionAccess<'_>],
    evidence: &[ContentEvidence<'_>],
    lookup: impl FnOnce(MentionWindow<'_>) -> &'a [MentionSnapshot<'a>],
) -> Option<MentionComparison> {
    let check = bound_evidence(context, event, window.as_of, evidence)?;
    if !context.module_enabled
        || context.message_content_intent != Some(true)
        || event.event_type.as_str() != "MESSAGE_CREATE"
        || !check.read_authorized
        || !check.content_complete
        || !valid_observation_id(check.message_id)
        || window.guild_id != check.guild_id
        || window.channel_id != check.channel_id
        || window.rule_id != check.rule_id
        || event.payload.get("author")?.get("id")?.as_str()? != window.actor_user_id
    {
        return None;
    }

    compare_mentions(window, rules, access, |scope| {
        let snapshots = lookup(scope);
        match snapshots {
            [snapshot]
                if snapshot
                    .rows
                    .iter()
                    .any(|row| row.message_id == check.message_id) =>
            {
                snapshots
            }
            _ => &[],
        }
    })
}

/// Pass all candidate decisions, including duplicates, and a trusted evaluation
/// instant on every attempt. The caller verifies their provenance and freshness.
/// The deferred reader must use only the supplied event's direct content field.
pub fn check_event_content<'a>(
    context: ContentContext<'_>,
    rule: ContentRule<'_>,
    event: &'a NormalizedGatewayEvent,
    as_of: SystemTime,
    evidence: &[ContentEvidence<'_>],
    read_body: impl FnOnce(&'a NormalizedGatewayEvent) -> Option<&'a str>,
) -> ContentReadiness {
    let Some(check) = bound_evidence(context, event, as_of, evidence) else {
        return ContentReadiness::Ineligible;
    };
    check_content(
        context,
        rule,
        ContentEvent {
            guild_id: check.guild_id,
            event_type: event.event_type.as_str(),
            read_authorized: check.read_authorized,
            content_complete: check.content_complete,
        },
        || read_body(event),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::{Duration, UNIX_EPOCH};
    use tjarvis_discord::gateway::event::RawGatewayEvent;

    const CONTEXT: ContentContext<'static> = ContentContext {
        trusted_guild_id: "guild-A",
        trusted_rule_id: "rule-A",
        module_enabled: true,
        message_content_intent: Some(true),
    };
    const RULE: ContentRule<'static> = ContentRule {
        guild_id: "guild-A",
        rule_id: "rule-A",
        enabled: true,
    };
    const CHECK: ContentEvidence<'static> = ContentEvidence {
        guild_id: "guild-A",
        rule_id: "rule-A",
        channel_id: "channel-A",
        message_id: "message-A",
        as_of: UNIX_EPOCH,
        read_authorized: true,
        content_complete: true,
    };

    fn sample() -> NormalizedGatewayEvent {
        let raw = RawGatewayEvent::from_json_str(
            r#"{"op":0,"t":"MESSAGE_CREATE","d":{"guild_id":"guild-A","channel_id":"channel-A","id":"message-A","content":"synthetic"}}"#,
        ).unwrap();
        NormalizedGatewayEvent::from_raw(raw).unwrap()
    }

    #[track_caller]
    fn blocked(event: &NormalizedGatewayEvent, evidence: &[ContentEvidence<'_>]) {
        let result = check_event_content(CONTEXT, RULE, event, UNIX_EPOCH, evidence, |_| {
            panic!("unexpected content read")
        });
        assert_eq!(result, ContentReadiness::Ineligible);
    }

    #[test]
    fn only_the_same_frame_can_reach_the_reader_and_retry_needs_fresh_evidence() {
        let event = sample();
        let later = UNIX_EPOCH + Duration::from_secs(1);
        let revoked = ContentEvidence {
            as_of: later,
            read_authorized: false,
            ..CHECK
        };
        let mut reads = 0;
        for (now, check, expected) in [
            (UNIX_EPOCH, CHECK, ContentReadiness::Ready),
            (later, CHECK, ContentReadiness::Ineligible),
            (later, revoked, ContentReadiness::Ineligible),
        ] {
            let result = check_event_content(CONTEXT, RULE, &event, now, &[check], |original| {
                assert!(std::ptr::eq(original, &event));
                reads += 1;
                original.payload["content"].as_str()
            });
            assert_eq!(result, expected);
            assert_eq!(reads, 1);
        }
    }

    #[test]
    fn missing_duplicate_conflicting_and_foreign_evidence_never_authorizes_a_read() {
        let event = sample();
        blocked(&event, &[]);
        blocked(&event, &[CHECK, CHECK]);
        let denied = ContentEvidence {
            read_authorized: false,
            ..CHECK
        };
        blocked(&event, &[CHECK, denied]);
        blocked(&event, &[denied, CHECK]);
        for check in [
            ContentEvidence {
                guild_id: "guild-a",
                ..CHECK
            },
            ContentEvidence {
                rule_id: "rule-a",
                ..CHECK
            },
            ContentEvidence {
                channel_id: "channel-a",
                ..CHECK
            },
            ContentEvidence {
                message_id: "message-a",
                ..CHECK
            },
            ContentEvidence {
                as_of: UNIX_EPOCH + Duration::from_secs(1),
                ..CHECK
            },
            ContentEvidence {
                content_complete: false,
                ..CHECK
            },
        ] {
            blocked(&event, &[check]);
        }
    }

    #[test]
    fn direct_identifiers_are_required_even_if_other_fields_match() {
        for field in ["guild_id", "channel_id", "id"] {
            let mut event = sample();
            event.payload["message_id"] = json!(CHECK.message_id);
            event.payload["referenced_message"] =
                json!({"channel_id": CHECK.channel_id, "id": CHECK.message_id});
            event.payload.as_object_mut().unwrap().remove(field);
            blocked(&event, &[CHECK]);
            for invalid in [json!(null), json!(1), json!("other")] {
                event.payload[field] = invalid;
                blocked(&event, &[CHECK]);
            }
        }
        let mut event = sample();
        event.source_op = 10;
        blocked(&event, &[CHECK]);
        let mut event = sample();
        event.guild_id = Some("guild-B".into());
        blocked(&event, &[CHECK]);
    }

    #[test]
    fn matching_placeholders_cannot_identify_a_specific_channel_or_message() {
        for bad in ["", "*", "a:b", "a b", "a\0"] {
            let mut event = sample();
            event.payload["channel_id"] = json!(bad);
            blocked(
                &event,
                &[ContentEvidence {
                    channel_id: bad,
                    ..CHECK
                }],
            );
            let mut event = sample();
            event.payload["id"] = json!(bad);
            blocked(
                &event,
                &[ContentEvidence {
                    message_id: bad,
                    ..CHECK
                }],
            );
        }
    }
}
