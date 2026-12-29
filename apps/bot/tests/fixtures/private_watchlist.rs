//! Synthetic member metadata only. The fixture supplies authenticated viewer,
//! intent and role evidence independently. No reasons, scores, logs or actions.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_modules::watchlist::{passive_match, MemberUpdate, WatchlistEntry, WatchlistRoleCheck};

const MODULE: &str = "trust-and-watchlist-system";
const UPDATE: &str = "GUILD_MEMBER_UPDATE";
const SUBJECT: &str = "fixture-member";
const VIEWER: &str = "fixture-reviewer";

fn now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(10)
}

#[derive(Clone, Copy)]
struct Evidence {
    viewer: &'static str,
    current: bool,
    update_as_of: SystemTime,
    members_intent: Option<bool>,
    // Synthetic result of resolving trust_watchlist.enabled for this request.
    feature_enabled: Option<bool>,
    role: Option<WatchlistRoleCheck<'static>>,
    entry: Option<WatchlistEntry<'static>>,
    second_entry: Option<WatchlistEntry<'static>>,
}

fn local(guild_id: &'static str) -> Evidence {
    Evidence {
        viewer: VIEWER,
        current: true,
        update_as_of: now(),
        members_intent: Some(true),
        feature_enabled: Some(true),
        role: Some(WatchlistRoleCheck {
            guild_id,
            viewer_user_id: VIEWER,
            authorized: true,
            as_of: now(),
        }),
        second_entry: None,
        entry: Some(WatchlistEntry {
            guild_id,
            user_id: SUBJECT,
            status: "active",
            expires_at: Some(now() + Duration::from_secs(1)),
            as_of: now(),
        }),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Observation {
    Unrouted,
    NoLookup,
    NoMatch,
    Matched,
}
use Observation::*;

struct Probe {
    evidence: Evidence,
    seen: Cell<Observation>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // No Discord operation or moderation capability.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert!(self.seen.replace(NoLookup) == Unrouted);
        assert!(event.event_type.as_str() == UPDATE);
        if self.evidence.feature_enabled != Some(true) {
            return DispatchResult::Dispatched;
        }
        let guild = context.guild_id.as_deref().unwrap();
        let update = MemberUpdate {
            guild_id: event.guild_id.as_deref().unwrap(),
            user_id: event.payload["user"]["id"].as_str().unwrap_or_default(),
            current: self.evidence.current && self.evidence.members_intent == Some(true),
            as_of: self.evidence.update_as_of,
        };
        let private = passive_match(
            guild,
            self.evidence.viewer,
            update,
            self.evidence.role,
            now(),
            |scope, subject| {
                assert!(scope == guild && subject == SUBJECT);
                assert!(self.seen.replace(NoMatch) == NoLookup);
                self.evidence
                    .entry
                    .into_iter()
                    .chain(self.evidence.second_entry)
            },
        );
        if private.is_some() {
            assert!(self.seen.replace(Matched) == NoMatch);
        }
        // Only the private test probe observes the result. The router always
        // sees the same acknowledgement for an invoked callback.
        DispatchResult::Dispatched
    }
}

#[track_caller]
fn check(config: &CompiledRuntimeConfig, event: &Event, evidence: Evidence, expected: Observation) {
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let probe = Probe {
        evidence,
        seen: Cell::new(Unrouted),
    };
    let result = dispatch_compiled(config, &probe, event, &context);
    assert!(probe.seen.get() == expected);
    if event.guild_id != context.guild_id {
        assert!(matches!(result, DispatchResult::Error(_)));
    } else if expected == Unrouted {
        assert!(matches!(result, DispatchResult::Ignored));
    } else {
        assert!(matches!(result, DispatchResult::Dispatched));
    }
}

fn update(guild: &str) -> Event {
    frame(UPDATE, json!({"guild_id": guild, "user": {"id": SUBJECT}}))
}

#[test]
fn replay_requires_fresh_viewer_authority_even_on_a_founder_labelled_plan() {
    // An opaque commercial label on an explicit grant supplies no role evidence.
    let mut input = rows("guild-a", 1, "live", &["active"]);
    let grant = input
        .entitlements
        .iter_mut()
        .find(|g| g.module_id == MODULE)
        .unwrap();
    grant.entitlement_type = "founder".into();
    let active = plan(input.clone());
    let event = update("guild-a");
    let valid = local("guild-a");
    let role = valid.role.unwrap();
    check(&active, &event, valid, Matched);
    let deny = |evidence| check(&active, &event, evidence, NoLookup);
    for role in [
        None,
        Some(WatchlistRoleCheck {
            authorized: false,
            ..role
        }),
        Some(WatchlistRoleCheck {
            as_of: UNIX_EPOCH,
            ..role
        }),
        local("guild-b").role,
    ] {
        deny(Evidence { role, ..valid });
    }
    for viewer in ["", SUBJECT] {
        deny(Evidence { viewer, ..valid });
    }
    let missing_subject = frame(UPDATE, json!({"guild_id":"guild-a","user":{}}));
    check(&active, &missing_subject, valid, NoLookup);
    deny(Evidence {
        current: false,
        ..valid
    });
    // A refreshed role alone cannot make an earlier member check current.
    let tick = Duration::from_micros(1);
    for update_as_of in [now() - tick, now() + tick] {
        deny(Evidence {
            update_as_of,
            ..valid
        });
    }
    for members_intent in [None, Some(false)] {
        deny(Evidence {
            members_intent,
            ..valid
        });
    }
    for feature_enabled in [None, Some(false)] {
        deny(Evidence {
            feature_enabled,
            ..valid
        });
    }
    check(&active, &event, valid, Matched);
    input.entitlements.retain(|g| g.module_id != MODULE);
    check(&plan(input), &event, valid, Unrouted);
    let disabled = plan(rows("guild-a", 1, "disabled", &["active"]));
    check(&disabled, &event, valid, Unrouted);
    for wire in [
        "AUDIT_LOG_ENTRY",
        "GUILD_AUDIT_LOG_ENTRY_CREATE",
        "PRESENCE_UPDATE",
        "MESSAGE_CREATE",
        "INTERACTION_CREATE",
        "GUILD_MEMBER_ADD",
    ] {
        check(
            &active,
            &frame(wire, event.payload.clone()),
            valid,
            Unrouted,
        );
    }
}

#[test]
fn ambiguous_results_remain_private_and_require_authority_before_lookup() {
    let config = plan(rows("guild-a", 1, "live", &["active"]));
    let event = update("guild-a");
    let valid = local("guild-a");
    let duplicate = Evidence {
        second_entry: valid.entry,
        ..valid
    };
    check(&config, &event, valid, Matched);
    check(&config, &event, duplicate, NoMatch);
    check(
        &config,
        &event,
        Evidence {
            role: None,
            ..duplicate
        },
        NoLookup,
    );
}

#[test]
fn the_same_subject_in_two_guilds_needs_both_local_authority_and_a_current_local_row() {
    let config = plan(rows("guild-b", 1, "live", &["active"]));
    let event = update("guild-b");
    let a = local("guild-a");
    let b = local("guild-b");
    check(&config, &update("guild-a"), a, Unrouted);
    check(&config, &event, Evidence { role: a.role, ..b }, NoLookup);
    let row = b.entry.unwrap();
    for entry in [
        None,
        a.entry,
        Some(WatchlistEntry {
            user_id: VIEWER,
            ..row
        }),
        Some(WatchlistEntry {
            as_of: UNIX_EPOCH,
            ..row
        }),
        Some(WatchlistEntry {
            expires_at: Some(now()),
            ..row
        }),
        Some(WatchlistEntry {
            expires_at: None,
            ..row
        }),
        Some(WatchlistEntry {
            status: "expired",
            ..row
        }),
        Some(WatchlistEntry {
            status: "removed",
            ..row
        }),
    ] {
        check(&config, &event, Evidence { entry, ..b }, NoMatch);
    }
    check(&config, &event, b, Matched);
}
