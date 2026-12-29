//! Synthetic public entry points for explicit-channel DM and delete rules.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::auto_responder::{
    channel::{
        match_in_channel, match_in_channel_with_cooldown, ChannelCooldownInputs, ChannelScope,
    },
    cooldown::{CooldownEvidence, FireHistory},
    MatchOutcome::{Ineligible, IntentRequired, Matched, NoMatch},
    MessageEvent, MessageSource, TriggerContext, TriggerGroup, TriggerRule,
};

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
    trigger_type: "ends_with",
    pattern: "Ack",
    response_type: "dm",
    cooldown_seconds: 5,
};
const EVENT: MessageEvent<'static> = MessageEvent {
    guild_id: GROUP.guild_id,
    event_type: "MESSAGE_UPDATE",
    source: MessageSource::OriginalHuman,
    content_complete: true,
};
const SCOPE: ChannelScope<'static> = ChannelScope {
    guild_id: RULE.guild_id,
    group_id: RULE.group_id,
    trigger_id: RULE.id,
    channel_id: "room-01",
    ignored_channel_ids: &["room-02"],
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
const INPUTS: ChannelCooldownInputs<'static> = ChannelCooldownInputs {
    source_channel_id: SCOPE.channel_id,
    scopes: &[SCOPE],
    evidence: &[FIRST],
    now: UNIX_EPOCH,
};

fn unread() -> Option<&'static str> {
    panic!("blocked attempt reached content")
}

#[test]
fn both_actions_require_the_full_interval_and_a_fresh_check_on_retry() {
    let due = UNIX_EPOCH + Duration::from_secs(RULE.cooldown_seconds as u64);
    let tick = Duration::from_millis(1);
    for (response_type, event_type) in [("dm", "MESSAGE_CREATE"), ("delete", "MESSAGE_UPDATE")] {
        let mut rule = RULE;
        rule.response_type = response_type;
        let mut event = EVENT;
        event.event_type = event_type;
        let last = FireHistory::LastFire(UNIX_EPOCH);
        for (now, checked_at, history, ready) in [
            (UNIX_EPOCH, UNIX_EPOCH, FireHistory::NoPriorFire, true),
            (due - tick, due - tick, last, false),
            (due, due - tick, last, false),
            (due, due + tick, last, false),
            (due, due, last, true),
            (due + tick, due + tick, last, true),
        ] {
            let proof = CooldownEvidence {
                response_type,
                checked_at,
                history,
                ..FIRST
            };
            let inputs = ChannelCooldownInputs {
                now,
                evidence: &[proof],
                ..INPUTS
            };
            if !ready {
                assert_eq!(
                    match_in_channel_with_cooldown(CONTEXT, GROUP, rule, event, inputs, unread),
                    Ineligible
                );
                continue;
            }
            for (body, expected) in [
                (Some("sample Ack"), Matched),
                (Some("sample ack"), NoMatch),
                (None, Ineligible),
            ] {
                let mut reads = 0;
                let result =
                    match_in_channel_with_cooldown(CONTEXT, GROUP, rule, event, inputs, || {
                        reads += 1;
                        body
                    });
                assert_eq!((result, reads), (expected, 1));
            }
        }
        let room = SCOPE.channel_id;
        assert_eq!(
            match_in_channel(CONTEXT, GROUP, rule, event, room, &[SCOPE], unread),
            Ineligible
        );
    }
}

#[track_caller]
fn blocked(rule: TriggerRule<'_>, scopes: &[ChannelScope<'_>], evidence: &[CooldownEvidence<'_>]) {
    let inputs = ChannelCooldownInputs {
        scopes,
        evidence,
        ..INPUTS
    };
    assert_eq!(
        match_in_channel_with_cooldown(CONTEXT, GROUP, rule, EVENT, inputs, unread),
        Ineligible
    );
}

#[test]
fn both_lookups_must_be_unambiguous_and_bound_to_the_rule() {
    blocked(RULE, &[], &[FIRST]);
    blocked(RULE, &[SCOPE, SCOPE], &[FIRST]);
    blocked(RULE, &[SCOPE], &[]);
    blocked(RULE, &[SCOPE], &[FIRST, FIRST]);
    for (guild_id, group_id, trigger_id) in [
        ("guild-B", GROUP.id, RULE.id),
        (GROUP.guild_id, "group-1", RULE.id),
        (GROUP.guild_id, GROUP.id, "rule-1"),
    ] {
        let scope = ChannelScope {
            guild_id,
            group_id,
            trigger_id,
            ..SCOPE
        };
        let proof = CooldownEvidence {
            guild_id,
            group_id,
            trigger_id,
            ..FIRST
        };
        blocked(RULE, &[scope], &[FIRST]);
        blocked(RULE, &[SCOPE], &[proof]);
        blocked(RULE, &[scope], &[proof]);
    }
}

#[test]
fn a_clear_cooldown_cannot_override_a_channel_exclusion() {
    let mut inputs = INPUTS;
    inputs.source_channel_id = "room-1";
    assert_eq!(
        match_in_channel_with_cooldown(CONTEXT, GROUP, RULE, EVENT, inputs, unread),
        Ineligible
    );
    for ignored_channel_ids in [["room-02", "room-01"], ["room-02", "*"]] {
        let excluded = ChannelScope {
            ignored_channel_ids: &ignored_channel_ids,
            ..SCOPE
        };
        blocked(RULE, &[excluded], &[FIRST]);
        blocked(RULE, &[SCOPE, excluded], &[FIRST]);
    }
}

#[test]
fn a_valid_scope_cannot_override_the_action_duration_or_history() {
    let mut proof = FIRST;
    proof.response_type = "delete";
    blocked(RULE, &[SCOPE], &[proof]);
    proof = FIRST;
    proof.cooldown_seconds -= 1;
    blocked(RULE, &[SCOPE], &[proof]);
    proof = FIRST;
    proof.history = FireHistory::LastFire(UNIX_EPOCH + Duration::from_secs(1));
    blocked(RULE, &[SCOPE], &[proof]);
    blocked(RULE, &[SCOPE], &[proof, FIRST]);
    for (response_type, cooldown_seconds) in [("tag", 5), ("DM", 5), ("dm", 0), ("delete", -1)] {
        let rule = TriggerRule {
            response_type,
            cooldown_seconds,
            ..RULE
        };
        let proof = CooldownEvidence {
            response_type,
            cooldown_seconds,
            ..FIRST
        };
        blocked(rule, &[SCOPE], &[proof]);
    }
}

#[test]
fn a_clear_channel_and_cooldown_preserve_event_and_intent_guards() {
    let mut disabled_rule = RULE;
    disabled_rule.enabled = false;
    blocked(disabled_rule, &[SCOPE], &[FIRST]);
    let disabled = TriggerContext {
        module_enabled: false,
        ..CONTEXT
    };
    let disabled_group = TriggerGroup {
        enabled: false,
        ..GROUP
    };
    let partial = MessageEvent {
        content_complete: false,
        ..EVENT
    };
    let foreign = MessageEvent {
        guild_id: "guild-B",
        ..EVENT
    };
    let echo = MessageEvent {
        source: MessageSource::Webhook,
        ..EVENT
    };
    for (context, group, event) in [
        (disabled, GROUP, EVENT),
        (CONTEXT, disabled_group, EVENT),
        (CONTEXT, GROUP, partial),
        (CONTEXT, GROUP, foreign),
        (CONTEXT, GROUP, echo),
    ] {
        assert_eq!(
            match_in_channel_with_cooldown(context, group, RULE, event, INPUTS, unread),
            Ineligible
        );
    }
    for message_content_intent in [None, Some(false)] {
        let context = TriggerContext {
            message_content_intent,
            ..CONTEXT
        };
        assert_eq!(
            match_in_channel_with_cooldown(context, GROUP, RULE, EVENT, INPUTS, unread),
            IntentRequired
        );
    }
}
