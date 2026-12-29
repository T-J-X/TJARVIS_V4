//! Channel conditions for one grouped Auto-Responder literal rule.

use super::cooldown::{match_with_cooldown, CooldownEvidence};
use super::{match_literal, MatchOutcome, MessageEvent, TriggerContext, TriggerGroup, TriggerRule};
use std::time::SystemTime;

/// One current explicit rule channel and its complete effective ignore list.
/// An empty list means the caller confirmed there are no ignored channels.
#[derive(Clone, Copy)]
pub struct ChannelScope<'a> {
    pub guild_id: &'a str,
    pub group_id: &'a str,
    pub trigger_id: &'a str,
    pub channel_id: &'a str,
    pub ignored_channel_ids: &'a [&'a str],
}

fn channel_matches(
    context: TriggerContext<'_>,
    group: TriggerGroup<'_>,
    rule: TriggerRule<'_>,
    source_channel_id: &str,
    scopes: &[ChannelScope<'_>],
) -> bool {
    let [scope] = scopes else {
        return false;
    };
    scope.guild_id == context.trusted_guild_id
        && scope.group_id == group.id
        && scope.trigger_id == rule.id
        && crate::valid_key_segment(source_channel_id)
        && scope.channel_id == source_channel_id
        && scope
            .ignored_channel_ids
            .iter()
            .all(|id| crate::valid_key_segment(id) && *id != source_channel_id)
}

/// Supply the verified event channel independently of the rule. Resolve one
/// current scope for this attempt, passing no scopes if any evidence is missing
/// or incomplete. Never substitute the configured channel for a missing one.
///
/// All other prerequisites of [`match_literal`] still apply. Calling that
/// matcher directly or using [`super::cooldown::match_with_cooldown`] requires
/// an independent check of applicable channel conditions.
pub fn match_in_channel<'body>(
    context: TriggerContext<'_>,
    group: TriggerGroup<'_>,
    rule: TriggerRule<'_>,
    event: MessageEvent<'_>,
    source_channel_id: &str,
    scopes: &[ChannelScope<'_>],
    read_content: impl FnOnce() -> Option<&'body str>,
) -> MatchOutcome {
    if !channel_matches(context, group, rule, source_channel_id, scopes) {
        return MatchOutcome::Ineligible;
    }
    match_literal(context, group, rule, event, read_content)
}

/// Resolve the event channel, explicit scope and applicable fire history
/// independently for each attempt. Pass an empty slice for an incomplete
/// scope or history lookup. The caller determines which prior fires apply.
#[derive(Clone, Copy)]
pub struct ChannelCooldownInputs<'a> {
    pub source_channel_id: &'a str,
    pub scopes: &'a [ChannelScope<'a>],
    pub evidence: &'a [CooldownEvidence<'a>],
    pub now: SystemTime,
}

/// Check an explicit channel before [`match_with_cooldown`] evaluates a DM
/// or delete rule. A match grants no authority and reserves no cooldown.
pub fn match_in_channel_with_cooldown<'body>(
    context: TriggerContext<'_>,
    group: TriggerGroup<'_>,
    rule: TriggerRule<'_>,
    event: MessageEvent<'_>,
    inputs: ChannelCooldownInputs<'_>,
    read_content: impl FnOnce() -> Option<&'body str>,
) -> MatchOutcome {
    if !channel_matches(
        context,
        group,
        rule,
        inputs.source_channel_id,
        inputs.scopes,
    ) {
        return MatchOutcome::Ineligible;
    }
    match_with_cooldown(
        context,
        group,
        rule,
        event,
        inputs.evidence,
        inputs.now,
        read_content,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_responder::MessageSource;
    use MatchOutcome::{Ineligible, IntentRequired, Matched, NoMatch};

    const CONTEXT: TriggerContext<'static> = TriggerContext {
        trusted_guild_id: "guild-A",
        module_enabled: true,
        message_content_intent: Some(true),
    };
    const GROUP: TriggerGroup<'static> = TriggerGroup {
        guild_id: CONTEXT.trusted_guild_id,
        id: "group-01",
        enabled: true,
    };
    const RULE: TriggerRule<'static> = TriggerRule {
        guild_id: GROUP.guild_id,
        group_id: GROUP.id,
        id: "rule-01",
        enabled: true,
        trigger_type: "exact",
        pattern: "Ping",
        response_type: "text",
        cooldown_seconds: 0,
    };
    const EVENT: MessageEvent<'static> = MessageEvent {
        guild_id: GROUP.guild_id,
        event_type: "MESSAGE_CREATE",
        source: MessageSource::OriginalHuman,
        content_complete: true,
    };
    const ROOM: &str = "room-01";
    const SCOPE: ChannelScope<'static> = ChannelScope {
        guild_id: RULE.guild_id,
        group_id: RULE.group_id,
        trigger_id: RULE.id,
        channel_id: ROOM,
        ignored_channel_ids: &[],
    };

    fn unread() -> Option<&'static str> {
        panic!("ineligible channel check reached content")
    }

    fn denied(source: &str, scopes: &[ChannelScope<'_>]) {
        assert_eq!(
            match_in_channel(CONTEXT, GROUP, RULE, EVENT, source, scopes, unread),
            Ineligible
        );
    }

    #[test]
    fn explicit_channel_keeps_literal_comparison_and_intent_checks() {
        for (body, expected) in [("Ping", Matched), ("ping", NoMatch)] {
            assert_eq!(
                match_in_channel(CONTEXT, GROUP, RULE, EVENT, ROOM, &[SCOPE], || Some(body)),
                expected
            );
        }
        let context = TriggerContext {
            message_content_intent: None,
            ..CONTEXT
        };
        assert_eq!(
            match_in_channel(context, GROUP, RULE, EVENT, ROOM, &[SCOPE], unread),
            IntentRequired
        );
    }

    #[test]
    fn requires_one_scope_bound_to_this_guild_group_and_rule() {
        denied(ROOM, &[]);
        denied(ROOM, &[SCOPE, SCOPE]);
        for foreign in [
            ChannelScope {
                guild_id: "guild-a",
                ..SCOPE
            },
            ChannelScope {
                group_id: "group-1",
                ..SCOPE
            },
            ChannelScope {
                trigger_id: "rule-1",
                ..SCOPE
            },
        ] {
            denied(ROOM, &[foreign]);
            denied(ROOM, &[SCOPE, foreign]);
            denied(ROOM, &[foreign, SCOPE]);
        }
    }

    #[test]
    fn ignores_override_an_exact_channel_and_all_ids_must_be_concrete() {
        denied("room-1", &[SCOPE]);
        denied("Room-01", &[SCOPE]);
        for channel_id in ["", "*", "room:01", "room 01", "room\0"] {
            let scope = ChannelScope {
                channel_id,
                ..SCOPE
            };
            denied(channel_id, &[scope]);
        }
        for excluded in [ROOM, "*", "", "bad:channel"] {
            let scope = ChannelScope {
                ignored_channel_ids: &["room-02", excluded],
                ..SCOPE
            };
            denied(ROOM, &[scope]);
        }
    }

    #[test]
    fn channel_match_cannot_substitute_for_dm_or_delete_cooldown_evidence() {
        for response_type in ["dm", "delete"] {
            let rule = TriggerRule {
                response_type,
                cooldown_seconds: 1,
                ..RULE
            };
            assert_eq!(
                match_in_channel(CONTEXT, GROUP, rule, EVENT, ROOM, &[SCOPE], unread),
                Ineligible
            );
        }
    }
}
