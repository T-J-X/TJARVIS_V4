//! Offline literal matching for a single grouped Auto-Responder rule.
//! A match conveys no authority to act and reserves no delivery or cooldown.

pub mod channel;
pub mod cooldown;

/// Current module state resolved for an independently trusted guild.
#[derive(Clone, Copy)]
pub struct TriggerContext<'a> {
    pub trusted_guild_id: &'a str,
    pub module_enabled: bool,
    pub message_content_intent: Option<bool>,
}

#[derive(Clone, Copy)]
pub struct TriggerGroup<'a> {
    pub guild_id: &'a str,
    pub id: &'a str,
    pub enabled: bool,
}

/// The caller must resolve the actual group. A null group_id or missing
/// reference has no fallback in this grouped-only check.
#[derive(Clone, Copy)]
pub struct TriggerRule<'a> {
    pub guild_id: &'a str,
    pub id: &'a str,
    pub group_id: &'a str,
    pub enabled: bool,
    pub trigger_type: &'a str,
    pub pattern: &'a str,
    pub response_type: &'a str,
    pub cooldown_seconds: i32,
}

/// Only an independently verified original human message qualifies.
/// Use Unknown when an edit omits the information needed to verify origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageSource {
    OriginalHuman,
    Bot,
    Webhook,
    Other,
    Unknown,
}

#[derive(Clone, Copy)]
pub struct MessageEvent<'a> {
    pub guild_id: &'a str,
    pub event_type: &'a str,
    pub source: MessageSource,
    /// True only for the complete, current body of this event.
    pub content_complete: bool,
}

#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchOutcome {
    Ineligible,
    IntentRequired,
    NoMatch,
    Matched,
}

impl MatchOutcome {
    pub fn health_state(self) -> Option<&'static str> {
        (self == Self::IntentRequired).then_some("intent_required")
    }
}

/// Compare the supplied strings literally. Read at most once, only for an
/// eligible event. Return None from the reader for missing or partial content.
/// Never substitute an earlier message body for an incomplete edit.
///
/// The caller must first check current access, capabilities, rule conditions,
/// response authorization and any applicable cooldown state. DM and delete
/// rules require [`cooldown::match_with_cooldown`] with trusted fire history.
/// This entry point rejects both before reading. Delivery still requires
/// rate limits and deduplication.
pub fn match_literal<'body>(
    context: TriggerContext<'_>,
    group: TriggerGroup<'_>,
    rule: TriggerRule<'_>,
    event: MessageEvent<'_>,
    read_content: impl FnOnce() -> Option<&'body str>,
) -> MatchOutcome {
    if !matches!(rule.response_type, "text" | "embed" | "reaction" | "tag")
        || rule.cooldown_seconds < 0
    {
        return MatchOutcome::Ineligible;
    }
    match_after_response_check(context, group, rule, event, read_content)
}

// Each entry point validates its own response types and cooldown requirements.
fn match_after_response_check<'body>(
    context: TriggerContext<'_>,
    group: TriggerGroup<'_>,
    rule: TriggerRule<'_>,
    event: MessageEvent<'_>,
    read_content: impl FnOnce() -> Option<&'body str>,
) -> MatchOutcome {
    let guild = context.trusted_guild_id;
    if !context.module_enabled
        || !group.enabled
        || !rule.enabled
        || !crate::valid_key_segment(guild)
        || group.guild_id != guild
        || rule.guild_id != guild
        || event.guild_id != guild
        || !crate::valid_key_segment(group.id)
        || !crate::valid_key_segment(rule.id)
        || rule.group_id != group.id
        || !matches!(event.event_type, "MESSAGE_CREATE" | "MESSAGE_UPDATE")
        || event.source != MessageSource::OriginalHuman
        || rule.pattern.trim().is_empty()
    {
        return MatchOutcome::Ineligible;
    }

    let compare: fn(&str, &str) -> bool = match rule.trigger_type {
        "exact" => |body, pattern| body == pattern,
        "contains" => |body, pattern| body.contains(pattern),
        "starts_with" => |body, pattern| body.starts_with(pattern),
        "ends_with" => |body, pattern| body.ends_with(pattern),
        _ => return MatchOutcome::Ineligible,
    };
    if context.message_content_intent != Some(true) {
        return MatchOutcome::IntentRequired;
    }
    if !event.content_complete {
        return MatchOutcome::Ineligible;
    }
    let Some(body) = read_content() else {
        return MatchOutcome::Ineligible;
    };
    if compare(body, rule.pattern) {
        MatchOutcome::Matched
    } else {
        MatchOutcome::NoMatch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MatchOutcome::{Ineligible, IntentRequired, Matched, NoMatch};

    const GUILD: &str = "guild-A";
    const CONTEXT: TriggerContext<'static> = TriggerContext {
        trusted_guild_id: GUILD,
        module_enabled: true,
        message_content_intent: Some(true),
    };
    const GROUP: TriggerGroup<'static> = TriggerGroup {
        guild_id: GUILD,
        id: "group-01",
        enabled: true,
    };
    const RULE: TriggerRule<'static> = TriggerRule {
        guild_id: GUILD,
        id: "rule-01",
        group_id: GROUP.id,
        enabled: true,
        trigger_type: "exact",
        pattern: "Ping",
        response_type: "text",
        cooldown_seconds: 0,
    };
    const EVENT: MessageEvent<'static> = MessageEvent {
        guild_id: GUILD,
        event_type: "MESSAGE_CREATE",
        source: MessageSource::OriginalHuman,
        content_complete: true,
    };

    fn unread() -> Option<&'static str> {
        panic!("excluded input reached the content reader")
    }

    #[test]
    fn create_and_edit_compare_literals_without_normalizing() {
        for event_type in ["MESSAGE_CREATE", "MESSAGE_UPDATE"] {
            let event = MessageEvent {
                event_type,
                ..EVENT
            };
            for (trigger_type, pattern, body, expected) in [
                ("exact", "Ping", "Ping", Matched),
                ("exact", "Ping", "ping", NoMatch),
                ("exact", " Ping ", "Ping", NoMatch),
                ("exact", "Ping", "Ping ", NoMatch),
                ("exact", "é", "e\u{301}", NoMatch),
                ("contains", ".*", "a.*b", Matched),
                ("contains", ".*", "ab", NoMatch),
                ("starts_with", "猫 ", "猫 cat", Matched),
                ("starts_with", "猫 ", "a猫 cat", NoMatch),
                ("ends_with", "猫", "cat 猫", Matched),
                ("ends_with", "猫", "cat 猫!", NoMatch),
            ] {
                let rule = TriggerRule {
                    trigger_type,
                    pattern,
                    ..RULE
                };
                assert_eq!(
                    match_literal(CONTEXT, GROUP, rule, event, || Some(body)),
                    expected
                );
            }
        }
    }

    #[test]
    fn every_guild_and_group_binding_must_agree_before_reading() {
        let other = "guild-a";
        let context = TriggerContext {
            trusted_guild_id: other,
            ..CONTEXT
        };
        let group = TriggerGroup {
            guild_id: other,
            ..GROUP
        };
        let rule = TriggerRule {
            guild_id: other,
            ..RULE
        };
        let event = MessageEvent {
            guild_id: other,
            ..EVENT
        };
        let wrong_group = TriggerRule {
            group_id: "group-1",
            ..RULE
        };
        for (context, group, rule, event) in [
            (context, GROUP, RULE, EVENT),
            (CONTEXT, group, RULE, EVENT),
            (CONTEXT, GROUP, rule, EVENT),
            (CONTEXT, GROUP, RULE, event),
            (CONTEXT, group, rule, event),
            (CONTEXT, GROUP, wrong_group, EVENT),
        ] {
            assert_eq!(
                match_literal(context, group, rule, event, unread),
                Ineligible
            );
        }
    }

    #[test]
    fn malformed_identifiers_fail_even_when_equal() {
        for bad in ["", " a", "a b", "a:b", "a\nb", "a\0b", "a\u{a0}b"] {
            let context = TriggerContext {
                trusted_guild_id: bad,
                ..CONTEXT
            };
            let group = TriggerGroup {
                guild_id: bad,
                ..GROUP
            };
            let rule = TriggerRule {
                guild_id: bad,
                ..RULE
            };
            let event = MessageEvent {
                guild_id: bad,
                ..EVENT
            };
            assert_eq!(
                match_literal(context, group, rule, event, unread),
                Ineligible
            );

            let group = TriggerGroup { id: bad, ..GROUP };
            let rule = TriggerRule {
                group_id: bad,
                ..RULE
            };
            assert_eq!(
                match_literal(CONTEXT, group, rule, EVENT, unread),
                Ineligible
            );
            let rule = TriggerRule { id: bad, ..RULE };
            assert_eq!(
                match_literal(CONTEXT, GROUP, rule, EVENT, unread),
                Ineligible
            );
        }
    }

    #[test]
    fn disabled_inputs_short_circuit_even_when_intent_is_missing() {
        for message_content_intent in [Some(true), None] {
            let context = TriggerContext {
                message_content_intent,
                ..CONTEXT
            };
            let disabled = TriggerContext {
                module_enabled: false,
                ..context
            };
            let group = TriggerGroup {
                enabled: false,
                ..GROUP
            };
            let rule = TriggerRule {
                enabled: false,
                ..RULE
            };
            for (context, group, rule) in [
                (disabled, GROUP, RULE),
                (context, group, RULE),
                (context, GROUP, rule),
            ] {
                assert_eq!(
                    match_literal(context, group, rule, EVENT, unread),
                    Ineligible
                );
            }
        }
    }

    #[test]
    fn only_verified_human_create_and_edit_events_can_read() {
        for event_type in [
            "INTERACTION_CREATE",
            "MESSAGE_DELETE",
            "message_create",
            "MESSAGE_UPDATE ",
            "",
        ] {
            let event = MessageEvent {
                event_type,
                ..EVENT
            };
            assert_eq!(
                match_literal(CONTEXT, GROUP, RULE, event, unread),
                Ineligible
            );
        }
        for event_type in ["MESSAGE_CREATE", "MESSAGE_UPDATE"] {
            for source in [
                MessageSource::Bot,
                MessageSource::Webhook,
                MessageSource::Other,
                MessageSource::Unknown,
            ] {
                let event = MessageEvent {
                    event_type,
                    source,
                    ..EVENT
                };
                assert_eq!(
                    match_literal(CONTEXT, GROUP, RULE, event, unread),
                    Ineligible
                );
            }
        }
    }

    #[test]
    fn intent_health_is_separate_from_incomplete_or_missing_content() {
        let edit = MessageEvent {
            event_type: "MESSAGE_UPDATE",
            ..EVENT
        };
        let partial = MessageEvent {
            content_complete: false,
            ..edit
        };
        for message_content_intent in [None, Some(false)] {
            let context = TriggerContext {
                message_content_intent,
                ..CONTEXT
            };
            for event in [EVENT, edit, partial] {
                let outcome = match_literal(context, GROUP, RULE, event, unread);
                assert_eq!(outcome, IntentRequired);
                assert_eq!(outcome.health_state(), Some("intent_required"));
            }
        }
        assert_eq!(
            match_literal(CONTEXT, GROUP, RULE, partial, unread),
            Ineligible
        );
        assert_eq!(
            match_literal(CONTEXT, GROUP, RULE, edit, || None),
            Ineligible
        );
        for outcome in [Ineligible, NoMatch, Matched] {
            assert_eq!(outcome.health_state(), None);
        }
    }

    #[test]
    fn unsupported_rules_and_blank_patterns_never_request_content() {
        for trigger_type in ["", "regex", "fuzzy", "Exact", "contains "] {
            let rule = TriggerRule {
                trigger_type,
                ..RULE
            };
            assert_eq!(
                match_literal(CONTEXT, GROUP, rule, EVENT, unread),
                Ineligible
            );
        }
        for pattern in ["", " ", "\t\n", "\u{2003}"] {
            let rule = TriggerRule {
                trigger_type: "contains",
                pattern,
                ..RULE
            };
            assert_eq!(
                match_literal(CONTEXT, GROUP, rule, EVENT, unread),
                Ineligible
            );
        }
        for response_type in ["", "DM", "delete ", "unknown"] {
            let rule = TriggerRule {
                response_type,
                cooldown_seconds: 1,
                ..RULE
            };
            assert_eq!(
                match_literal(CONTEXT, GROUP, rule, EVENT, unread),
                Ineligible
            );
        }
    }

    #[test]
    fn dm_and_delete_cannot_skip_cooldown_evidence() {
        for event_type in ["MESSAGE_CREATE", "MESSAGE_UPDATE"] {
            let event = MessageEvent {
                event_type,
                ..EVENT
            };
            for response_type in ["dm", "delete"] {
                for cooldown_seconds in [i32::MIN, -1, 0, 1, i32::MAX] {
                    let rule = TriggerRule {
                        response_type,
                        cooldown_seconds,
                        ..RULE
                    };
                    assert_eq!(
                        match_literal(CONTEXT, GROUP, rule, event, unread),
                        Ineligible
                    );
                }
            }
        }
    }

    #[test]
    fn other_literal_responses_still_accept_nonnegative_durations() {
        for response_type in ["text", "embed", "reaction", "tag"] {
            for cooldown_seconds in [i32::MIN, -1, 0, 1, i32::MAX] {
                let rule = TriggerRule {
                    response_type,
                    cooldown_seconds,
                    ..RULE
                };
                if cooldown_seconds < 0 {
                    assert_eq!(
                        match_literal(CONTEXT, GROUP, rule, EVENT, unread),
                        Ineligible
                    );
                } else {
                    assert_eq!(
                        match_literal(CONTEXT, GROUP, rule, EVENT, || Some("Ping")),
                        Matched
                    );
                }
            }
        }
    }

    #[test]
    fn outcome_outlives_the_reader_without_carrying_content() {
        let mut reads = 0;
        let outcome = {
            let content = String::from("synthetic Ping fixture");
            let rule = TriggerRule {
                trigger_type: "contains",
                ..RULE
            };
            match_literal(CONTEXT, GROUP, rule, EVENT, || {
                reads += 1;
                Some(content.as_str())
            })
        };
        assert_eq!(reads, 1);
        assert_eq!(outcome, Matched);
        assert_eq!(format!("{outcome:#?}"), "Matched");
    }
}
