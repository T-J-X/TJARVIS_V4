//! Synthetic, independently confirmed complete human messages. No response or reservation.
use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::auto_responder::{
    channel::{
        match_in_channel, match_in_channel_with_cooldown, ChannelCooldownInputs, ChannelScope,
    },
    cooldown::{CooldownEvidence, FireHistory},
    MatchOutcome::{self, Ineligible, IntentRequired, Matched, NoMatch},
    MessageEvent, MessageSource, TriggerContext, TriggerGroup, TriggerRule,
};

const MODULE: &str = "auto-responder-and-triggers";
const MARKER: &str = "fixture-marker";
const LOCAL: ChannelScope<'static> = ChannelScope {
    guild_id: "a",
    group_id: "group",
    trigger_id: "literal",
    channel_id: "room-A",
    ignored_channel_ids: &["room-a"],
};

struct Probe<'a> {
    scopes: &'a [ChannelScope<'a>],
    action: &'a str,
    intent: Option<bool>,
    // None selects the plain path. Missing history on the protected path is an empty slice.
    cooldown: Option<(SystemTime, &'a [CooldownEvidence<'a>])>,
    capability_checks: Cell<usize>,
    observed: Cell<Option<(MatchOutcome, usize)>>,
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        self.capability_checks.set(self.capability_checks.get() + 1);
        &[]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let guild_id = context.guild_id.as_deref().unwrap();
        let context = TriggerContext {
            trusted_guild_id: guild_id,
            module_enabled: true,
            message_content_intent: self.intent,
        };
        let group = TriggerGroup {
            guild_id,
            id: "group",
            enabled: true,
        };
        let rule = TriggerRule {
            guild_id,
            id: "literal",
            group_id: "group",
            enabled: true,
            trigger_type: "exact",
            pattern: MARKER,
            response_type: self.action,
            cooldown_seconds: 5,
        };
        let message = MessageEvent {
            guild_id: event.guild_id.as_deref().unwrap(),
            event_type: event.event_type.as_str(),
            source: MessageSource::OriginalHuman,
            content_complete: true,
        };
        let source_channel_id = event.payload["channel_id"].as_str().unwrap_or_default();
        let mut reads = 0;
        let read = || {
            reads += 1;
            event.payload["content"].as_str()
        };
        let outcome = match self.cooldown {
            None => match_in_channel(
                context,
                group,
                rule,
                message,
                source_channel_id,
                self.scopes,
                read,
            ),
            Some((now, evidence)) => match_in_channel_with_cooldown(
                context,
                group,
                rule,
                message,
                ChannelCooldownInputs {
                    source_channel_id,
                    scopes: self.scopes,
                    evidence,
                    now,
                },
                read,
            ),
        };
        assert!(self.observed.replace(Some((outcome, reads))).is_none());
        DispatchResult::Dispatched
    }
}

#[track_caller]
fn check(
    config: &CompiledRuntimeConfig,
    event: &Event,
    scopes: &[ChannelScope<'_>],
    action: &str,
    expected: Option<(MatchOutcome, usize)>,
) {
    let probe = Probe {
        scopes,
        action,
        intent: Some(true),
        cooldown: None,
        capability_checks: Cell::new(0),
        observed: Cell::new(None),
    };
    check_route(config, event, probe, expected);
}

#[track_caller]
fn check_route(
    config: &CompiledRuntimeConfig,
    event: &Event,
    probe: Probe<'_>,
    expected: Option<(MatchOutcome, usize)>,
) {
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let result = dispatch_compiled(config, &probe, event, &context);
    assert_eq!(
        probe.capability_checks.get(),
        usize::from(expected.is_some())
    );
    assert_eq!(probe.observed.take(), expected);
    assert!(matches!(
        (result, expected),
        (DispatchResult::Dispatched, Some(_)) | (DispatchResult::Ignored, None)
    ));
}

#[test]
fn matching_message_ids_never_transfer_channel_or_guild_clearance() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let other = plan(rows("b", 1, "live", &["active"]));
    let foreign = ChannelScope {
        guild_id: "b",
        ..LOCAL
    };
    let ignored = ChannelScope {
        ignored_channel_ids: &["room-A"],
        ..LOCAL
    };
    let blocked = Some((Ineligible, 0));
    let allowed = Some((Matched, 1));
    for wire in ["MESSAGE_CREATE", "MESSAGE_UPDATE"] {
        let message = |guild: &str, channel: &str| {
            frame(
                wire,
                json!({
                    "guild_id": guild, "channel_id": channel, "id": "same-message", "content": MARKER
                }),
            )
        };
        let original = message("a", "room-A");
        let changed = message("a", "room-B");
        assert!(original.dedupe_key == changed.dedupe_key);
        check(&active, &original, &[LOCAL], "text", allowed);
        check(&active, &changed, &[LOCAL], "text", blocked);
        let missing = frame(
            wire,
            json!({"guild_id": "a", "id": "room-A", "content": MARKER}),
        );
        check(&active, &missing, &[LOCAL], "text", blocked);
        check(&active, &original, &[ignored], "text", blocked);
        check(&active, &original, &[LOCAL, ignored], "text", blocked);
        check(&active, &original, &[ignored, LOCAL], "text", blocked);
        check(&active, &original, &[], "text", blocked);
        for protected in ["dm", "delete"] {
            check(&active, &original, &[LOCAL], protected, blocked);
        }
        check(&locked, &original, &[LOCAL], "text", None);
        let peer = message("b", "room-A");
        check(&other, &peer, &[LOCAL], "text", blocked);
        check(&other, &peer, &[foreign], "text", allowed);
    }
}

#[test]
fn dm_and_delete_recheck_the_grant_channel_and_history_before_reading() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.current_runtime_config_version = Some(i64::try_from(active.version).unwrap());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    assert!(locked.version > active.version);

    let now = UNIX_EPOCH + Duration::from_secs(5);
    let tick = Duration::from_millis(1);
    let ignored = ChannelScope {
        ignored_channel_ids: &["room-A"],
        ..LOCAL
    };
    let wrong_rule = ChannelScope {
        trigger_id: "Literal",
        ..LOCAL
    };
    let blocked = Some((Ineligible, 0));
    let intent = Some(true);
    for wire in ["MESSAGE_CREATE", "MESSAGE_UPDATE"] {
        let message = |channel: &str, content: &str| {
            frame(
                wire,
                json!({
                    "guild_id": "a", "channel_id": channel, "id": "same-message", "content": content
                }),
            )
        };
        let original = message("room-A", MARKER);
        let changed = message("Room-A", MARKER);
        let miss = message("room-A", "Fixture-marker");
        let missing = frame(
            wire,
            json!({"guild_id": "a", "id": "room-A", "content": MARKER}),
        );
        assert!(!locked.event_routes[wire].is_empty());
        for (action, other) in [("dm", "delete"), ("delete", "dm")] {
            let proof = CooldownEvidence {
                guild_id: "a",
                group_id: "group",
                trigger_id: "literal",
                response_type: action,
                cooldown_seconds: 5,
                checked_at: now,
                history: FireHistory::LastFire(UNIX_EPOCH),
            };
            let run = |config: &CompiledRuntimeConfig,
                       event: &Event,
                       scopes: &[ChannelScope<'_>],
                       evidence: &[CooldownEvidence<'_>],
                       intent,
                       expected| {
                let probe = Probe {
                    scopes,
                    action,
                    intent,
                    cooldown: Some((now, evidence)),
                    capability_checks: Cell::new(0),
                    observed: Cell::new(None),
                };
                check_route(config, event, probe, expected);
            };
            let scope = &[LOCAL];
            let current = &[proof];
            run(
                &active,
                &original,
                scope,
                current,
                intent,
                Some((Matched, 1)),
            );
            run(&active, &miss, scope, current, intent, Some((NoMatch, 1)));
            run(&active, &changed, scope, current, intent, blocked);
            run(&active, &missing, scope, current, intent, blocked);
            run(&active, &original, &[], current, intent, blocked);
            run(
                &active,
                &original,
                &[LOCAL, LOCAL],
                current,
                intent,
                blocked,
            );
            run(&active, &original, &[ignored], current, intent, blocked);
            run(&active, &original, &[wrong_rule], current, intent, blocked);
            run(&active, &original, scope, &[], intent, blocked);
            run(&active, &original, scope, &[proof, proof], intent, blocked);
            for invalid in [
                CooldownEvidence {
                    trigger_id: "Literal",
                    ..proof
                },
                CooldownEvidence {
                    response_type: other,
                    ..proof
                },
                CooldownEvidence {
                    checked_at: now - tick,
                    ..proof
                },
                CooldownEvidence {
                    history: FireHistory::LastFire(UNIX_EPOCH + tick),
                    ..proof
                },
            ] {
                run(&active, &original, scope, &[invalid], intent, blocked);
            }

            // A missing intent is surfaced only after both independent checks pass.
            run(&active, &changed, scope, current, None, blocked);
            run(&active, &original, scope, &[], None, blocked);
            run(
                &active,
                &original,
                scope,
                current,
                None,
                Some((IntentRequired, 0)),
            );
            // Even a valid, due observation cannot restore a revoked subscription.
            run(&locked, &original, scope, current, intent, None);
        }
    }
}
