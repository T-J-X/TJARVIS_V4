//! Synthetic literal checks. Origin, completeness, intent and applicable
//! history are supplied independently. Dispatch records a probe call only.
//! No cooldown reservation or Discord action occurs.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_modules::auto_responder::{
    cooldown::{match_with_cooldown, CooldownEvidence, FireHistory},
    MatchOutcome::{self, Ineligible, IntentRequired, Matched},
    MessageEvent, MessageSource, TriggerContext, TriggerGroup, TriggerRule,
};

const MODULE: &str = "auto-responder-and-triggers";
const CREATE: &str = "MESSAGE_CREATE";
const EDIT: &str = "MESSAGE_UPDATE";
const CLEAR: CooldownEvidence<'static> = CooldownEvidence {
    guild_id: "a",
    group_id: "group",
    trigger_id: "literal",
    response_type: "dm",
    cooldown_seconds: 5,
    checked_at: UNIX_EPOCH,
    history: FireHistory::NoPriorFire,
};

struct Probe {
    action: &'static str,
    now: SystemTime,
    snapshot: Option<CooldownEvidence<'static>>,
    intent: Option<bool>,
    complete: bool,
    observed: Cell<Option<(MatchOutcome, usize)>>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // No Discord actions.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let guild_id = context.guild_id.as_deref().unwrap();
        let mut reads = 0;
        let outcome = match_with_cooldown(
            TriggerContext {
                trusted_guild_id: guild_id,
                module_enabled: true,
                message_content_intent: self.intent,
            },
            TriggerGroup {
                guild_id,
                id: "group",
                enabled: true,
            },
            TriggerRule {
                guild_id,
                id: "literal",
                group_id: "group",
                enabled: true,
                trigger_type: "exact",
                pattern: "fixture-marker",
                response_type: self.action,
                cooldown_seconds: 5,
            },
            MessageEvent {
                guild_id: event.guild_id.as_deref().unwrap(),
                event_type: event.event_type.as_str(),
                source: MessageSource::OriginalHuman,
                content_complete: self.complete,
            },
            self.snapshot.as_slice(),
            self.now,
            || {
                reads += 1;
                event.payload["content"].as_str()
            },
        );
        assert!(self.observed.replace(Some((outcome, reads))).is_none());
        DispatchResult::Dispatched
    }
}

impl Probe {
    fn new(action: &'static str) -> Self {
        Self {
            action,
            now: UNIX_EPOCH,
            snapshot: Some(CooldownEvidence {
                response_type: action,
                ..CLEAR
            }),
            intent: Some(true),
            complete: true,
            observed: Cell::new(None),
        }
    }

    #[track_caller]
    fn check(
        &self,
        config: &CompiledRuntimeConfig,
        wire: &str,
        expected: Option<(MatchOutcome, usize)>,
    ) {
        // Keep a matching marker even on rejected inputs to catch eager reads.
        let event = frame(
            wire,
            json!({"guild_id":config.guild_id,"id":"sample","content":"fixture-marker"}),
        );
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![],
        };
        let result = dispatch_compiled(config, self, &event, &context);
        assert_eq!(self.observed.take(), expected);
        assert!(matches!(
            (expected, result),
            (Some(_), DispatchResult::Dispatched) | (None, DispatchResult::Ignored)
        ));
    }
}

#[test]
fn an_edit_needs_refreshed_history_and_complete_content_even_when_due() {
    let active = plan(rows("a", 1, "live", &["active"]));
    for (action, other_action) in [("dm", "delete"), ("delete", "dm")] {
        let mut probe = Probe::new(action);
        probe.check(&active, CREATE, Some((Matched, 1)));
        probe.action = other_action;
        probe.check(&active, CREATE, Some((Ineligible, 0)));
        probe.action = action;
        probe.now = UNIX_EPOCH + Duration::from_secs(4);
        probe.check(&active, EDIT, Some((Ineligible, 0))); // Stale clearance.

        // A separate synthetic history source now confirms a previous fire.
        let prior = |checked_at| {
            Some(CooldownEvidence {
                checked_at,
                response_type: action,
                history: FireHistory::LastFire(UNIX_EPOCH),
                ..CLEAR
            })
        };
        probe.snapshot = prior(probe.now);
        probe.check(&active, EDIT, Some((Ineligible, 0)));
        probe.now += Duration::from_secs(1);
        probe.snapshot = prior(probe.now);
        probe.complete = false;
        probe.check(&active, EDIT, Some((Ineligible, 0)));
        probe.complete = true;
        probe.intent = None;
        probe.check(&active, EDIT, Some((IntentRequired, 0)));
        probe.intent = Some(true);
        probe.check(&active, EDIT, Some((Matched, 1)));
        probe.snapshot = None;
        probe.check(&active, EDIT, Some((Ineligible, 0)));
    }
}

#[test]
fn another_module_grant_or_another_guilds_clearance_cannot_unlock_a_read() {
    let mut input = rows("a", 1, "live", &["active"]);
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let other = plan(rows("b", 1, "live", &["active"]));
    for action in ["dm", "delete"] {
        let mut probe = Probe::new(action);
        for wire in [CREATE, EDIT] {
            assert!(!locked.event_routes[wire].is_empty());
            probe.check(&locked, wire, None);
            probe.check(&other, wire, Some((Ineligible, 0)));
        }
        probe.snapshot = Some(CooldownEvidence {
            guild_id: "b",
            response_type: action,
            ..CLEAR
        });
        probe.check(&other, EDIT, Some((Matched, 1)));
        // Delete responses do not subscribe the module to deletion events.
        probe.check(&other, "MESSAGE_DELETE", None);
    }
}
