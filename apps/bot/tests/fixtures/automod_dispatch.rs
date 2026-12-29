//! Offline readiness and literal matching. The fixture supplies current read authority, intent
//! and completeness independently of the synthetic frame. No enforcement.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_bot::moderation::{
    check_event_content,
    literal::{preview_literal, LiteralAccess, LiteralPreview, LiteralRule},
    ContentEvidence,
};
use tjarvis_modules::moderation::{
    content_check::{ContentContext, ContentReadiness, ContentRule},
    preflight_ban, BanCapability, BanCase, BanCheck, TargetRole,
};

const MODULE: &str = "moderation-and-auto-mod";
const GUILD: &str = "guild-a";
const CREATE: &str = "MESSAGE_CREATE";

const GRANT: ContentEvidence<'static> = ContentEvidence {
    guild_id: GUILD,
    rule_id: "rule-a",
    channel_id: "channel-a",
    message_id: "fixture",
    as_of: UNIX_EPOCH,
    read_authorized: true,
    content_complete: true,
};
const REVOKED: ContentEvidence<'static> = ContentEvidence {
    read_authorized: false,
    ..GRANT
};
const PARTIAL: ContentEvidence<'static> = ContentEvidence {
    content_complete: false,
    ..GRANT
};

#[derive(Clone, Copy)]
struct Evidence {
    module_enabled: bool,
    rule_id: &'static str,
    rule_enabled: bool,
    now: SystemTime,
    rows: &'static [ContentEvidence<'static>],
    intent: Option<bool>,
}

const CURRENT: Evidence = Evidence {
    module_enabled: true,
    rule_id: "rule-a",
    rule_enabled: true,
    now: UNIX_EPOCH,
    rows: &[GRANT],
    intent: Some(true),
};

struct Probe {
    evidence: Evidence,
    outcome: Cell<Option<ContentReadiness>>,
    reads: Cell<usize>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // This diagnostic requests no Discord action.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let outcome = check_event_content(
            ContentContext {
                trusted_guild_id: context.guild_id.as_deref().unwrap(),
                trusted_rule_id: "rule-a",
                module_enabled: self.evidence.module_enabled,
                message_content_intent: self.evidence.intent,
            },
            ContentRule {
                guild_id: GUILD,
                rule_id: self.evidence.rule_id,
                enabled: self.evidence.rule_enabled,
            },
            event,
            self.evidence.now,
            self.evidence.rows,
            |bound| {
                assert!(std::ptr::eq(bound, event));
                self.reads.set(self.reads.get() + 1);
                bound.payload["content"].as_str()
            },
        );
        let ready = outcome == ContentReadiness::Ready;
        assert!(
            self.outcome.replace(Some(outcome)).is_none(),
            "repeat callback"
        );
        if ready {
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
    expected: Option<ContentReadiness>,
    reads: usize,
) {
    let probe = Probe {
        evidence,
        outcome: Cell::new(None),
        reads: Cell::new(0),
    };
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let result = dispatch_compiled(config, &probe, event, &context);
    assert_eq!(probe.reads.get(), reads);
    assert_eq!(probe.outcome.take(), expected);
    if event.guild_id != context.guild_id {
        assert!(matches!(result, DispatchResult::Error(_)));
    } else if expected == Some(ContentReadiness::Ready) {
        assert!(matches!(result, DispatchResult::Dispatched));
    } else {
        assert!(matches!(result, DispatchResult::Ignored));
    }
}

fn sample(wire: &str, guild: &str) -> Event {
    frame(
        wire,
        json!({"guild_id": guild, "id": "fixture", "channel_id": "channel-a", "content": "synthetic"}),
    )
}

#[test]
fn only_authorized_complete_creates_can_read_once() {
    use ContentReadiness::{Empty, Ineligible, Ready, Unavailable};
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    let event = sample(CREATE, GUILD);
    check(&active, &event, CURRENT, Some(Ready), 1);
    let empty = frame(
        CREATE,
        json!({"guild_id": GUILD, "id": "fixture", "channel_id": "channel-a", "content": ""}),
    );
    check(&active, &empty, CURRENT, Some(Empty), 1);
    let missing = frame(
        CREATE,
        json!({"guild_id": GUILD, "id": "fixture", "channel_id": "channel-a"}),
    );
    check(&active, &missing, CURRENT, Some(Unavailable), 1);

    for evidence in [
        Evidence {
            module_enabled: false,
            ..CURRENT
        },
        Evidence {
            rule_enabled: false,
            ..CURRENT
        },
        Evidence {
            rule_id: "rule-b",
            ..CURRENT
        },
        Evidence {
            rows: &[REVOKED],
            ..CURRENT
        },
        Evidence {
            rows: &[PARTIAL],
            ..CURRENT
        },
    ] {
        for intent in [Some(true), Some(false), None] {
            check(
                &active,
                &event,
                Evidence { intent, ..evidence },
                Some(Ineligible),
                0,
            );
        }
    }

    // Member updates reach this module, but can never trigger the deferred read.
    let member = sample("GUILD_MEMBER_UPDATE", GUILD);
    check(&active, &member, CURRENT, Some(Ineligible), 0);
    let other = plan(rows("guild-b", 1, "live", &["active"]));
    let foreign = sample(CREATE, "guild-b");
    check(&active, &foreign, CURRENT, None, 0);
    // Even a valid second-guild route cannot borrow guild A's enabled rule.
    check(&other, &foreign, CURRENT, Some(Ineligible), 0);
}

#[test]
fn evidence_cannot_be_reused_for_another_message_or_after_revocation() {
    use ContentReadiness::{Ineligible, Ready};
    const DENIED: &[&[ContentEvidence<'static>]] = &[
        &[],
        &[GRANT, GRANT],
        &[GRANT, REVOKED],
        &[REVOKED, GRANT],
        &[REVOKED],
        &[ContentEvidence {
            guild_id: "guild-b",
            ..GRANT
        }],
        &[ContentEvidence {
            rule_id: "rule-b",
            ..GRANT
        }],
    ];
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    let event = sample(CREATE, GUILD);
    check(&active, &event, CURRENT, Some(Ready), 1);
    for &rows in DENIED {
        check(
            &active,
            &event,
            Evidence { rows, ..CURRENT },
            Some(Ineligible),
            0,
        );
    }
    let later = Evidence {
        now: UNIX_EPOCH + Duration::from_secs(1),
        ..CURRENT
    };
    check(&active, &event, later, Some(Ineligible), 0);

    for (field, value) in [
        ("channel_id", json!("channel-b")),
        ("id", json!("another")),
        ("channel_id", json!(null)),
        ("id", json!(null)),
    ] {
        let mut changed = event.clone();
        changed.payload[field] = value;
        check(&active, &changed, CURRENT, Some(Ineligible), 0);
    }

    // Even an exact match cannot turn a blank message ID into a valid scope.
    let mut invalid = event;
    invalid.payload["id"] = json!("");
    let blank = Evidence {
        rows: &[ContentEvidence {
            message_id: "",
            ..GRANT
        }],
        ..CURRENT
    };
    check(&active, &invalid, blank, Some(Ineligible), 0);
}

#[test]
fn frame_fields_cannot_supply_authority_or_replace_missing_text() {
    use ContentReadiness::{Ineligible, IntentRequired, Unavailable};
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    for body in [
        json!(null),
        json!(false),
        json!(17),
        json!(["fixture"]),
        json!({"text":"fixture"}),
    ] {
        let malformed = frame(
            CREATE,
            json!({"guild_id": GUILD, "id": "fixture", "channel_id": "channel-a",
                   "content": body, "referenced_message": {"content":"synthetic"}}),
        );
        check(&active, &malformed, CURRENT, Some(Unavailable), 1);
    }
    let claims = frame(
        CREATE,
        json!({"guild_id": GUILD, "id": "fixture", "channel_id": "channel-a",
               "content":"synthetic", "read_authorized":true,
               "message_content_intent":true, "content_complete":true, "owner":true}),
    );
    check(
        &active,
        &claims,
        Evidence {
            intent: None,
            ..CURRENT
        },
        Some(IntentRequired),
        0,
    );
    check(
        &active,
        &claims,
        Evidence {
            rows: &[REVOKED],
            ..CURRENT
        },
        Some(Ineligible),
        0,
    );
    check(
        &active,
        &claims,
        Evidence {
            rows: &[PARTIAL],
            ..CURRENT
        },
        Some(Ineligible),
        0,
    );
}

#[test]
fn excluded_routes_never_invoke_the_content_check() {
    let mut input = rows(GUILD, 1, "live", &["active"]);
    let active = plan(input.clone());
    for wire in ["MESSAGE_UPDATE", "MESSAGE_DELETE", "message_create"] {
        check(&active, &sample(wire, GUILD), CURRENT, None, 0);
    }
    let event = sample(CREATE, GUILD);
    let bare = frame(CREATE, json!({"id": GUILD, "content": "synthetic"}));
    check(&active, &bare, CURRENT, None, 0);

    let mut disabled = input.clone();
    disabled
        .guild_modules
        .iter_mut()
        .find(|m| m.module_id == MODULE)
        .unwrap()
        .state = "disabled".into();
    check(&plan(disabled), &event, CURRENT, None, 0);

    // Keep other modules' grants active on the same wire.
    let grant = input
        .entitlements
        .iter()
        .find(|row| row.module_id == MODULE)
        .unwrap()
        .clone();
    input.entitlements.retain(|row| row.module_id != MODULE);
    let states: &[&[&str]] = &[
        &[],
        &["unknown"],
        &["expired"],
        &["revoked"],
        &["active", "revoked"],
        &["revoked", "active"],
        &["active", "active"],
    ];
    for &grants in states {
        let mut excluded = input.clone();
        for &state in grants {
            let mut row = grant.clone();
            row.state = state.into();
            excluded.entitlements.push(row);
        }
        let config = plan(excluded);
        assert!(!config.event_routes[CREATE].is_empty());
        check(&config, &event, CURRENT, None, 0);
    }
}

#[test]
fn missing_intent_leaves_manual_ban_preflight_independent() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    let case = BanCase {
        guild_id: GUILD,
        target_user_id: "target-a",
        case_id: "case-a",
    };
    let decision = BanCheck {
        guild_id: GUILD,
        target_user_id: case.target_user_id,
        ban_capability: BanCapability::Granted,
        target_role: TargetRole::BelowBot,
    };
    for intent in [None, Some(false)] {
        let evidence = Evidence { intent, ..CURRENT };
        check(
            &active,
            &sample(CREATE, GUILD),
            evidence,
            Some(ContentReadiness::IntentRequired),
            0,
        );
        assert!(preflight_ban(GUILD, case, Some(decision)).is_ok());
        assert!(preflight_ban(GUILD, case, None).is_err());
    }
}

#[test]
fn only_a_routed_non_exempt_message_can_reach_the_literal_preview() {
    struct Filter {
        exempt: Option<bool>,
        outcome: Cell<Option<LiteralPreview>>,
        reads: Cell<usize>,
    }
    impl Dispatcher for Filter {
        fn module_id(&self) -> &'static str {
            MODULE
        }
        fn required_capabilities(&self) -> &[Capability] {
            &[]
        }
        fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
            let rule = LiteralRule {
                rule: ContentRule {
                    guild_id: GUILD,
                    rule_id: GRANT.rule_id,
                    enabled: true,
                },
                as_of: GRANT.as_of,
                literal: "synthetic",
            };
            let access = LiteralAccess {
                guild_id: GUILD,
                module_id: MODULE,
                rule_id: GRANT.rule_id,
                literal: rule.literal,
                channel_id: GRANT.channel_id,
                message_id: GRANT.message_id,
                as_of: GRANT.as_of,
                entitled: true,
                preview_authorized: true,
                exempt: self.exempt,
            };
            let check = preview_literal(
                ContentContext {
                    trusted_guild_id: context.guild_id.as_deref().unwrap(),
                    trusted_rule_id: GRANT.rule_id,
                    module_enabled: true,
                    message_content_intent: Some(true),
                },
                event,
                UNIX_EPOCH,
                &[rule],
                &[access],
                &[GRANT],
                || self.reads.set(self.reads.get() + 1),
            );
            assert!(self.outcome.replace(Some(check)).is_none());
            // This handler is diagnostic. A match never executes an action.
            DispatchResult::Ignored
        }
    }
    let event = sample(CREATE, GUILD);
    let context = DispatchContext {
        guild_id: Some(GUILD.into()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let run = |config: &CompiledRuntimeConfig, exempt, expected, reads| {
        let filter = Filter {
            exempt,
            outcome: Cell::new(None),
            reads: Cell::new(0),
        };
        assert!(matches!(
            dispatch_compiled(config, &filter, &event, &context),
            DispatchResult::Ignored
        ));
        assert_eq!(filter.outcome.get(), expected);
        assert_eq!(filter.reads.get(), reads);
    };
    let mut input = rows(GUILD, 5, "live", &["active"]);
    let config = plan(input.clone());
    run(&config, Some(false), Some(LiteralPreview::Matched), 1);
    run(&config, Some(true), Some(LiteralPreview::Denied), 0);
    run(&config, None, Some(LiteralPreview::Denied), 0);
    input.current_runtime_config_version = Some(6);
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let revoked = plan(input);
    assert!(revoked.version > config.version && !revoked.event_routes[CREATE].is_empty());
    run(&revoked, Some(false), None, 0);
}
