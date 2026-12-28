//! Offline readiness for a custom Auto-Mod rule that needs message text.
//! This does not evaluate a rule or control manual commands or native AutoMod.

/// The caller selects the live rule independently of the supplied rule row
/// and determines the current gateway intent independently of the payload.
#[derive(Clone, Copy)]
pub struct ContentContext<'a> {
    pub trusted_guild_id: &'a str,
    pub trusted_rule_id: &'a str,
    pub module_enabled: bool,
    pub message_content_intent: Option<bool>,
}

/// Identity and enabled state only. No patterns or actions are needed.
#[derive(Clone, Copy)]
pub struct ContentRule<'a> {
    pub guild_id: &'a str,
    pub rule_id: &'a str,
    pub enabled: bool,
}

/// The caller verifies access and completeness for this exact event.
/// Use false for missing, uncertain or stale evidence.
#[derive(Clone, Copy)]
pub struct ContentEvent<'a> {
    pub guild_id: &'a str,
    pub event_type: &'a str,
    pub read_authorized: bool,
    pub content_complete: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentReadiness {
    Ineligible,
    IntentRequired,
    Unavailable,
    Empty,
    /// Nonempty text was available. This says nothing about its meaning.
    Ready,
}

/// After scoped dispatch, defer access to the same synthetic event's direct
/// content field until every check passes. Return None from the callback for
/// missing, null or non-string fields. No body is retained or returned.
pub fn check_content<'a>(
    context: ContentContext<'_>,
    rule: ContentRule<'_>,
    event: ContentEvent<'_>,
    read_body: impl FnOnce() -> Option<&'a str>,
) -> ContentReadiness {
    if !context.module_enabled
        || !rule.enabled
        || !crate::valid_key_segment(context.trusted_guild_id)
        || !crate::valid_key_segment(context.trusted_rule_id)
        || rule.guild_id != context.trusted_guild_id
        || rule.rule_id != context.trusted_rule_id
        || event.guild_id != context.trusted_guild_id
        || event.event_type != "MESSAGE_CREATE"
        || !event.read_authorized
        || !event.content_complete
    {
        return ContentReadiness::Ineligible;
    }
    if context.message_content_intent != Some(true) {
        return ContentReadiness::IntentRequired;
    }

    match read_body() {
        None => ContentReadiness::Unavailable,
        Some("") => ContentReadiness::Empty,
        Some(_) => ContentReadiness::Ready,
    }
}

#[cfg(test)]
mod tests {
    use super::ContentReadiness::*;
    use super::*;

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
    const EVENT: ContentEvent<'static> = ContentEvent {
        guild_id: "guild-A",
        event_type: "MESSAGE_CREATE",
        read_authorized: true,
        content_complete: true,
    };

    #[track_caller]
    fn no_read(
        context: ContentContext<'_>,
        rule: ContentRule<'_>,
        event: ContentEvent<'_>,
        expected: ContentReadiness,
    ) {
        assert_eq!(
            check_content(context, rule, event, || panic!("unexpected body access")),
            expected
        );
    }

    #[test]
    fn a_prior_read_cannot_cover_missing_or_revoked_intent() {
        let mut reads = 0;
        for (intent, expected) in [
            (Some(true), Ready),
            (None, IntentRequired),
            (Some(false), IntentRequired),
        ] {
            let context = ContentContext {
                message_content_intent: intent,
                ..CONTEXT
            };
            let result = check_content(context, RULE, EVENT, || {
                reads += 1;
                Some("synthetic")
            });
            assert_eq!(result, expected);
            assert_eq!(reads, 1);
        }
    }

    #[test]
    fn both_guilds_and_the_rule_must_match_the_trusted_selection() {
        let foreign_rule = ContentRule {
            guild_id: "guild-a",
            ..RULE
        };
        let foreign_event = ContentEvent {
            guild_id: "guild-a",
            ..EVENT
        };
        let different_rule = ContentRule {
            rule_id: "rule-a",
            ..RULE
        };
        for (rule, event) in [
            (foreign_rule, EVENT),
            (RULE, foreign_event),
            (foreign_rule, foreign_event),
            (different_rule, EVENT),
        ] {
            no_read(CONTEXT, rule, event, Ineligible);
        }
    }

    #[test]
    fn equal_malformed_scopes_cannot_select_content() {
        for id in ["", "*", "x:y", " x", "x y", "x\0", "x\u{2003}y"] {
            no_read(
                ContentContext {
                    trusted_guild_id: id,
                    ..CONTEXT
                },
                ContentRule {
                    guild_id: id,
                    ..RULE
                },
                ContentEvent {
                    guild_id: id,
                    ..EVENT
                },
                Ineligible,
            );
            no_read(
                ContentContext {
                    trusted_rule_id: id,
                    ..CONTEXT
                },
                ContentRule {
                    rule_id: id,
                    ..RULE
                },
                EVENT,
                Ineligible,
            );
        }
    }

    #[test]
    fn a_subscription_alone_cannot_expose_message_text() {
        for event_type in [
            "GUILD_MEMBER_UPDATE",
            "MESSAGE_UPDATE",
            "INTERACTION_CREATE",
            "message_create",
            "MESSAGE_CREATE ",
        ] {
            no_read(
                CONTEXT,
                RULE,
                ContentEvent {
                    event_type,
                    ..EVENT
                },
                Ineligible,
            );
        }
        no_read(
            ContentContext {
                module_enabled: false,
                ..CONTEXT
            },
            RULE,
            EVENT,
            Ineligible,
        );
        no_read(
            CONTEXT,
            ContentRule {
                enabled: false,
                ..RULE
            },
            EVENT,
            Ineligible,
        );
        no_read(
            CONTEXT,
            RULE,
            ContentEvent {
                read_authorized: false,
                ..EVENT
            },
            Ineligible,
        );
        no_read(
            CONTEXT,
            RULE,
            ContentEvent {
                content_complete: false,
                ..EVENT
            },
            Ineligible,
        );
    }

    #[test]
    fn eligible_reads_only_report_availability_without_normalizing_text() {
        for (body, expected) in [
            (None, Unavailable),
            (Some(""), Empty),
            (Some(" "), Ready),
            (Some("synthetic"), Ready),
        ] {
            let mut reads = 0;
            let result = check_content(CONTEXT, RULE, EVENT, || {
                reads += 1;
                body
            });
            assert_eq!(reads, 1);
            assert_eq!(result, expected);
        }
    }
}
