//! Offline cooldown checks for grouped DM and delete literal rules.

use super::{MatchOutcome, MessageEvent, TriggerContext, TriggerGroup, TriggerRule};
use std::time::{Duration, SystemTime};

/// The caller resolves the applicable history for this attempt. Only a
/// complete, trusted lookup can establish that there has been no prior fire.
#[derive(Clone, Copy)]
pub enum FireHistory {
    NoPriorFire,
    LastFire(SystemTime),
}

/// One independently resolved snapshot for the current rule and action.
/// Pass an empty slice when history is missing or cannot be verified.
#[derive(Clone, Copy)]
pub struct CooldownEvidence<'a> {
    pub guild_id: &'a str,
    pub group_id: &'a str,
    pub trigger_id: &'a str,
    pub response_type: &'a str,
    pub cooldown_seconds: i32,
    pub checked_at: SystemTime,
    pub history: FireHistory,
}

/// Evaluate one DM or delete rule against a single trusted snapshot at
/// the supplied instant. Resolve fresh evidence for every attempt. The caller
/// determines which prior fires apply and checks access and rule conditions.
/// This function cannot authenticate the snapshot, select a user or channel
/// scope, or reserve a cooldown. A match never authorizes a side effect.
pub fn match_with_cooldown<'body>(
    context: TriggerContext<'_>,
    group: TriggerGroup<'_>,
    rule: TriggerRule<'_>,
    event: MessageEvent<'_>,
    evidence: &[CooldownEvidence<'_>],
    now: SystemTime,
    read_content: impl FnOnce() -> Option<&'body str>,
) -> MatchOutcome {
    let [snapshot] = evidence else {
        return MatchOutcome::Ineligible;
    };
    if !matches!(rule.response_type, "dm" | "delete")
        || rule.cooldown_seconds <= 0
        || snapshot.guild_id != context.trusted_guild_id
        || snapshot.group_id != group.id
        || snapshot.trigger_id != rule.id
        || snapshot.response_type != rule.response_type
        || snapshot.cooldown_seconds != rule.cooldown_seconds
        || snapshot.checked_at != now
    {
        return MatchOutcome::Ineligible;
    }

    // Compare elapsed time directly so a future fire fails closed and
    // adding the configured interval to a timestamp cannot overflow.
    let ready = match snapshot.history {
        FireHistory::NoPriorFire => true,
        FireHistory::LastFire(previous) => now
            .duration_since(previous)
            .is_ok_and(|elapsed| elapsed >= Duration::from_secs(rule.cooldown_seconds as u64)),
    };
    if !ready {
        return MatchOutcome::Ineligible;
    }
    super::match_after_response_check(context, group, rule, event, read_content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_responder::MessageSource;
    use std::time::UNIX_EPOCH;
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
        id: "rule-01",
        group_id: GROUP.id,
        enabled: true,
        trigger_type: "exact",
        pattern: "Ping",
        response_type: "dm",
        cooldown_seconds: 17,
    };
    const EVENT: MessageEvent<'static> = MessageEvent {
        guild_id: GROUP.guild_id,
        event_type: "MESSAGE_CREATE",
        source: MessageSource::OriginalHuman,
        content_complete: true,
    };
    const FIRST: CooldownEvidence<'static> = CooldownEvidence {
        guild_id: RULE.guild_id,
        group_id: RULE.group_id,
        trigger_id: RULE.id,
        response_type: RULE.response_type,
        cooldown_seconds: RULE.cooldown_seconds,
        checked_at: UNIX_EPOCH,
        history: FireHistory::NoPriorFire,
    };

    fn unread() -> Option<&'static str> {
        panic!("ineligible attempt accessed content")
    }

    #[test]
    fn matching_wildcards_are_never_a_concrete_cooldown_identity() {
        for (guild_id, group_id, id) in [
            ("*", GROUP.id, RULE.id),
            (GROUP.guild_id, "*", RULE.id),
            (GROUP.guild_id, GROUP.id, "*"),
        ] {
            let proof = CooldownEvidence {
                guild_id,
                group_id,
                trigger_id: id,
                ..FIRST
            };
            assert_eq!(
                match_with_cooldown(
                    TriggerContext {
                        trusted_guild_id: guild_id,
                        ..CONTEXT
                    },
                    TriggerGroup {
                        guild_id,
                        id: group_id,
                        ..GROUP
                    },
                    TriggerRule {
                        guild_id,
                        group_id,
                        id,
                        ..RULE
                    },
                    MessageEvent { guild_id, ..EVENT },
                    &[proof],
                    UNIX_EPOCH,
                    unread,
                ),
                Ineligible
            );
        }
    }

    #[track_caller]
    fn rejects(rule: TriggerRule<'_>, evidence: &[CooldownEvidence<'_>], now: SystemTime) {
        assert_eq!(
            match_with_cooldown(CONTEXT, GROUP, rule, EVENT, evidence, now, unread),
            Ineligible
        );
    }

    #[test]
    fn authoritative_first_fire_differs_from_missing_or_ambiguous_history() {
        rejects(RULE, &[], UNIX_EPOCH);
        rejects(RULE, &[FIRST, FIRST], UNIX_EPOCH);
        let just_fired = CooldownEvidence {
            history: FireHistory::LastFire(UNIX_EPOCH),
            ..FIRST
        };
        rejects(RULE, &[FIRST, just_fired], UNIX_EPOCH);
        rejects(RULE, &[just_fired, FIRST], UNIX_EPOCH);
        rejects(RULE, &[just_fired], UNIX_EPOCH);
        let future = CooldownEvidence {
            history: FireHistory::LastFire(UNIX_EPOCH + Duration::from_secs(1)),
            ..FIRST
        };
        rejects(RULE, &[future], UNIX_EPOCH);
        assert_eq!(
            match_with_cooldown(CONTEXT, GROUP, RULE, EVENT, &[FIRST], UNIX_EPOCH, || Some(
                "Ping"
            )),
            Matched
        );
    }

    #[test]
    fn elapsed_time_uses_exact_configured_seconds_for_both_actions() {
        let tick = Duration::from_millis(1);
        for response_type in ["dm", "delete"] {
            for cooldown_seconds in [1, 17, i32::MAX] {
                let rule = TriggerRule {
                    response_type,
                    cooldown_seconds,
                    ..RULE
                };
                let due = UNIX_EPOCH + Duration::from_secs(cooldown_seconds as u64);
                let snapshot = CooldownEvidence {
                    response_type,
                    cooldown_seconds,
                    checked_at: due - tick,
                    history: FireHistory::LastFire(UNIX_EPOCH),
                    ..FIRST
                };
                rejects(rule, &[snapshot], due - tick);
                for now in [due, due + tick] {
                    let fresh = CooldownEvidence {
                        checked_at: now,
                        ..snapshot
                    };
                    let mut reads = 0;
                    let result =
                        match_with_cooldown(CONTEXT, GROUP, rule, EVENT, &[fresh], now, || {
                            reads += 1;
                            Some("Ping")
                        });
                    assert_eq!((result, reads), (Matched, 1));
                }
            }
        }
    }

    #[test]
    fn changed_scope_action_duration_or_instant_requires_a_new_check() {
        for snapshot in [
            CooldownEvidence {
                guild_id: "guild-a",
                ..FIRST
            },
            CooldownEvidence {
                group_id: "group-1",
                ..FIRST
            },
            CooldownEvidence {
                trigger_id: "rule-1",
                ..FIRST
            },
            CooldownEvidence {
                response_type: "delete",
                ..FIRST
            },
            CooldownEvidence {
                cooldown_seconds: 16,
                ..FIRST
            },
        ] {
            rejects(RULE, &[snapshot], UNIX_EPOCH);
        }
        let later = UNIX_EPOCH + Duration::from_millis(1);
        rejects(RULE, &[FIRST], later);
        let future = CooldownEvidence {
            checked_at: later,
            ..FIRST
        };
        rejects(RULE, &[future], UNIX_EPOCH);
    }

    #[test]
    fn agreeing_evidence_cannot_validate_an_unsupported_rule() {
        for cooldown_seconds in [i32::MIN, -1, 0] {
            let rule = TriggerRule {
                cooldown_seconds,
                ..RULE
            };
            let snapshot = CooldownEvidence {
                cooldown_seconds,
                ..FIRST
            };
            rejects(rule, &[snapshot], UNIX_EPOCH);
        }
        for response_type in ["text", "DM", "delete ", "unknown"] {
            let rule = TriggerRule {
                response_type,
                ..RULE
            };
            let snapshot = CooldownEvidence {
                response_type,
                ..FIRST
            };
            rejects(rule, &[snapshot], UNIX_EPOCH);
        }
        let regex = TriggerRule {
            trigger_type: "regex",
            ..RULE
        };
        rejects(regex, &[FIRST], UNIX_EPOCH);
    }

    #[test]
    fn a_clear_cooldown_preserves_the_matchers_content_guards() {
        let edit = MessageEvent {
            event_type: "MESSAGE_UPDATE",
            ..EVENT
        };
        let partial = MessageEvent {
            content_complete: false,
            ..edit
        };
        let echo = MessageEvent {
            source: MessageSource::Webhook,
            ..edit
        };
        let foreign = MessageEvent {
            guild_id: "guild-a",
            ..edit
        };
        let disabled = TriggerGroup {
            enabled: false,
            ..GROUP
        };
        let no_intent = TriggerContext {
            message_content_intent: None,
            ..CONTEXT
        };
        for (context, group, event, expected) in [
            (CONTEXT, GROUP, partial, Ineligible),
            (CONTEXT, GROUP, echo, Ineligible),
            (CONTEXT, GROUP, foreign, Ineligible),
            (CONTEXT, disabled, edit, Ineligible),
            (no_intent, GROUP, edit, IntentRequired),
        ] {
            assert_eq!(
                match_with_cooldown(context, group, RULE, event, &[FIRST], UNIX_EPOCH, unread),
                expected
            );
        }
        for (body, expected) in [
            (None, Ineligible),
            (Some("ping"), NoMatch),
            (Some("Ping"), Matched),
        ] {
            let result =
                match_with_cooldown(CONTEXT, GROUP, RULE, edit, &[FIRST], UNIX_EPOCH, || body);
            assert_eq!(result, expected);
        }
    }
}
