//! Compare both public paths against the same synthetic edit and counted reader.
//! This probe makes no reservation and never performs a response.
use std::cell::Cell;
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::auto_responder::{
    cooldown::{match_with_cooldown, CooldownEvidence, FireHistory},
    match_literal,
    MatchOutcome::{Ineligible, Matched, NoMatch},
    MessageEvent, MessageSource, TriggerContext, TriggerGroup, TriggerRule,
};

#[test]
fn a_plain_retry_cannot_bypass_a_cooldown_or_read_the_same_edit_twice() {
    let context = TriggerContext {
        trusted_guild_id: "guild-a",
        module_enabled: true,
        message_content_intent: Some(true),
    };
    let group = TriggerGroup {
        guild_id: "guild-a",
        id: "group",
        enabled: true,
    };
    let edit = MessageEvent {
        guild_id: "guild-a",
        event_type: "MESSAGE_UPDATE",
        source: MessageSource::OriginalHuman,
        content_complete: true,
    };
    let now = UNIX_EPOCH + Duration::from_secs(5);
    // The evidence agrees with each rule. Exactly five seconds have elapsed.
    for (response_type, cooldown_seconds, protected, plain) in [
        ("dm", 6, false, false),
        ("delete", 6, false, false),
        ("dm", 5, true, false),
        ("delete", 5, true, false),
        ("tag", 5, false, true),
        ("DM", 5, false, false),
        ("tag", -1, false, false),
        ("delete", -1, false, false),
    ] {
        let rule = TriggerRule {
            guild_id: group.guild_id,
            id: "rule",
            group_id: group.id,
            enabled: true,
            trigger_type: "ends_with",
            pattern: "Ack",
            response_type,
            cooldown_seconds,
        };
        let evidence = CooldownEvidence {
            guild_id: group.guild_id,
            group_id: group.id,
            trigger_id: rule.id,
            response_type,
            cooldown_seconds,
            checked_at: now,
            history: FireHistory::LastFire(UNIX_EPOCH),
        };
        for (body, outcome) in [("fixture Ack", Matched), ("fixture ack", NoMatch)] {
            let reads = Cell::new(0);
            let read = || {
                reads.set(reads.get() + 1);
                Some(body)
            };
            let guarded = match_with_cooldown(context, group, rule, edit, &[evidence], now, read);
            let guarded_reads = reads.replace(0);
            let direct = match_literal(context, group, rule, edit, read);
            let expected = |eligible| {
                if eligible {
                    (outcome, 1)
                } else {
                    (Ineligible, 0)
                }
            };
            assert_eq!(
                ((guarded, guarded_reads), (direct, reads.get())),
                (expected(protected), expected(plain)),
                "{response_type} / {cooldown_seconds} / {outcome:?}"
            );
        }
    }
}
