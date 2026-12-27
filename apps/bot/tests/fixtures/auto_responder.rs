//! Synthetic diagnostic only. The fixture supplies intent, source and completeness
//! independently of gateway fields. No response, cooldown or delivery is attempted.
use super::{
    dispatch_compiled, frame, json, plan, rows, scoped, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_modules::auto_responder::{
    match_literal, MatchOutcome, MessageEvent, MessageSource, TriggerContext, TriggerGroup,
    TriggerRule,
};

const MODULE: &str = "auto-responder-and-triggers";
const GUILD: &str = "guild-a";
const WIRES: [&str; 2] = ["MESSAGE_CREATE", "MESSAGE_UPDATE"];

struct Evidence {
    source: MessageSource,
    intent: Option<bool>,
    complete: bool,
    group_enabled: bool,
}

const HUMAN: Evidence = Evidence {
    source: MessageSource::OriginalHuman,
    intent: Some(true),
    complete: true,
    group_enabled: true,
};

struct Probe {
    evidence: Evidence,
    reads: Cell<usize>,
    outcome: Cell<Option<MatchOutcome>>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // This test callback requests no Discord action.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let outcome = match_literal(
            TriggerContext {
                trusted_guild_id: context.guild_id.as_deref().unwrap(),
                module_enabled: true,
                message_content_intent: self.evidence.intent,
            },
            TriggerGroup {
                guild_id: GUILD,
                id: "group-a",
                enabled: self.evidence.group_enabled,
            },
            TriggerRule {
                guild_id: GUILD,
                id: "rule-a",
                group_id: "group-a",
                enabled: true,
                trigger_type: "exact",
                pattern: "fixture-keyword",
                response_type: "text",
                cooldown_seconds: 0,
            },
            MessageEvent {
                guild_id: event.guild_id.as_deref().unwrap(),
                event_type: event.event_type.as_str(),
                source: self.evidence.source,
                content_complete: self.evidence.complete,
            },
            || {
                self.reads.set(self.reads.get() + 1);
                event.payload["content"].as_str()
            },
        );
        assert!(
            self.outcome.replace(Some(outcome)).is_none(),
            "repeat callback"
        );
        if outcome == MatchOutcome::Matched {
            DispatchResult::Dispatched
        } else {
            DispatchResult::Ignored
        }
    }
}

#[track_caller]
fn check(
    config: &CompiledRuntimeConfig,
    event: &Event,
    evidence: Evidence,
    expected: Option<MatchOutcome>,
    reads: usize,
) {
    let probe = Probe {
        evidence,
        reads: Cell::new(0),
        outcome: Cell::new(None),
    };
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let result = dispatch_compiled(config, &probe, event, &context);
    assert_eq!((probe.outcome.get(), probe.reads.get()), (expected, reads));
    if event.guild_id != context.guild_id {
        assert!(matches!(result, DispatchResult::Error(_)));
    } else if expected == Some(MatchOutcome::Matched) {
        assert!(matches!(result, DispatchResult::Dispatched));
    } else {
        assert!(matches!(result, DispatchResult::Ignored));
    }
}

fn message(wire: &str, guild: &str, body: &str) -> Event {
    frame(
        wire,
        json!({"guild_id": guild, "channel_id": "channel-a", "id": "msg", "content": body}),
    )
}

#[test]
fn only_eligible_creates_and_edits_read_the_synthetic_body() {
    use MatchOutcome::{Ineligible, IntentRequired, Matched, NoMatch};
    use MessageSource::{Bot, Other, Unknown, Webhook};

    let active = plan(rows(GUILD, 1, "live", &["active"]));
    let other = plan(rows("guild-b", 1, "live", &["active"]));
    for wire in WIRES {
        let hit = message(wire, GUILD, "fixture-keyword");
        let miss = message(wire, GUILD, "fixture-other");
        check(&active, &hit, HUMAN, Some(Matched), 1);
        check(&active, &miss, HUMAN, Some(NoMatch), 1);
        for source in [Unknown, Bot, Webhook, Other] {
            let evidence = Evidence { source, ..HUMAN };
            check(&active, &hit, evidence, Some(Ineligible), 0);
        }
        for intent in [None, Some(false)] {
            let evidence = Evidence { intent, ..HUMAN };
            check(&active, &hit, evidence, Some(IntentRequired), 0);
        }
        let disabled = Evidence {
            group_enabled: false,
            ..HUMAN
        };
        check(&active, &hit, disabled, Some(Ineligible), 0);

        // A valid second-guild route cannot reuse the first guild's group and rule.
        let foreign = message(wire, "guild-b", "fixture-keyword");
        check(&other, &foreign, HUMAN, Some(Ineligible), 0);
    }
    let partial = Evidence {
        complete: false,
        ..HUMAN
    };
    let edit = message("MESSAGE_UPDATE", GUILD, "fixture-keyword");
    check(&active, &edit, partial, Some(Ineligible), 0);
}

#[test]
fn excluded_modules_foreign_events_and_unsubscribed_wires_never_reach_the_callback() {
    let input = rows(GUILD, 1, "live", &["active"]);
    let active = plan(input.clone());
    let mut disabled = input.clone();
    disabled
        .guild_modules
        .iter_mut()
        .find(|row| row.module_id == MODULE)
        .unwrap()
        .state = "disabled".into();
    let disabled = plan(disabled);
    let mut locked = input;
    locked.entitlements.retain(|row| row.module_id != MODULE);
    let locked = plan(locked);
    for wire in WIRES {
        let hit = message(wire, GUILD, "fixture-keyword");
        for config in [&disabled, &locked] {
            // Other modules still have routes on this wire.
            let routes = &config.event_routes[wire];
            assert!(!routes.is_empty() && routes.iter().all(|id| id != MODULE));
            check(config, &hit, HUMAN, None, 0);
        }
        let foreign = message(wire, "guild-b", "fixture-keyword");
        check(&active, &foreign, HUMAN, None, 0);
    }
    for wire in ["MESSAGE_DELETE", "INTERACTION_CREATE"] {
        check(&active, &scoped(wire, GUILD), HUMAN, None, 0);
    }
}
