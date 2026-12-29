//! Synthetic consent checks only. One source frame, two current worker plans.
//! No message body, admission secret, delivery, audit write or enforcement.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_modules::alliance::{
    relay_consent, AllianceState, GlobalRelayStop, RelayMembership, RelayScope,
};

const MODULE: &str = "cross-server-alliance-tools";
const ID: &str = "fixture-alliance";
const CLEAR: GlobalRelayStop = GlobalRelayStop {
    disabled: Some(false),
    as_of: UNIX_EPOCH,
};
const ACTIVE: AllianceState<'static> = AllianceState {
    alliance_id: ID,
    status: "active",
    emergency_disabled: Some(false),
    as_of: UNIX_EPOCH,
};

#[derive(Clone, Copy)]
struct Endpoint<'a> {
    guild: &'static str,
    config: &'a CompiledRuntimeConfig,
    // Synthetic result of independently resolving cross_server_alliance.enabled.
    enabled: Option<bool>,
    member: RelayMembership<'static>,
}

fn endpoint<'a>(
    guild: &'static str,
    peer: &'static str,
    config: &'a CompiledRuntimeConfig,
) -> Endpoint<'a> {
    Endpoint {
        guild,
        config,
        enabled: Some(true),
        member: RelayMembership {
            alliance_id: ID,
            guild_id: guild,
            peer_guild_id: peer,
            status: "active",
            admission_verified: true,
            owner_or_admin_activated: true,
            consent_confirmed: true,
            relay_opted_in: true,
            emergency_disabled: Some(false),
            as_of: UNIX_EPOCH,
        },
    }
}

impl Endpoint<'_> {
    fn eligible(self) -> bool {
        let plan = self.config;
        let mut entries = plan
            .compiled_modules
            .iter()
            .filter(|m| m.module_id == MODULE);
        // The destination has no dispatch call. Screen for the worker's
        // version range here too. This cannot prove authenticity or freshness.
        plan.guild_id.as_str() == self.guild
            && plan.version > 0
            && i64::try_from(plan.version).is_ok()
            && self.enabled == Some(true)
            && entries
                .next()
                .is_some_and(|m| m.enabled && !m.locked_by_entitlement)
            && entries.next().is_none()
            && plan
                .enabled_modules
                .iter()
                .filter(|id| id.as_str() == MODULE)
                .count()
                == 1
            && !plan.disabled_modules.iter().any(|id| id == MODULE)
            && !plan
                .entitlement_locked_modules
                .iter()
                .any(|id| id == MODULE)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Observation {
    Unrouted,
    NotChecked,
    Withheld,
    Confirmed,
}
use Observation::*;

struct Probe<'a> {
    source: Endpoint<'a>,
    target: Endpoint<'a>,
    alliance: AllianceState<'static>,
    as_of: SystemTime,
    global_stop: Option<GlobalRelayStop>,
    seen: Cell<Observation>,
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // No Discord operation.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert!(self.seen.replace(NotChecked) == Unrouted);
        assert!(event.guild_id == context.guild_id);
        assert!(context.guild_id.as_deref() == Some(self.source.guild));
        if self.source.eligible() && self.target.eligible() {
            let scope = RelayScope {
                alliance_id: ID,
                source_guild_id: self.source.guild,
                target_guild_id: self.target.guild,
            };
            let consent = relay_consent(
                scope,
                self.as_of,
                self.global_stop,
                Some(self.alliance),
                Some(self.source.member),
                Some(self.target.member),
            );
            self.seen.set(if consent.is_some() {
                Confirmed
            } else {
                Withheld
            });
        }
        DispatchResult::Dispatched
    }
}

#[track_caller]
fn check(
    source: Endpoint<'_>,
    target: Endpoint<'_>,
    alliance: AllianceState<'static>,
    expected: Observation,
) {
    check_at(source, target, alliance, UNIX_EPOCH, Some(CLEAR), expected);
}

#[track_caller]
fn check_at(
    source: Endpoint<'_>,
    target: Endpoint<'_>,
    alliance: AllianceState<'static>,
    as_of: SystemTime,
    global_stop: Option<GlobalRelayStop>,
    expected: Observation,
) {
    let event = frame(
        "MESSAGE_CREATE",
        json!({"guild_id": source.guild, "channel_id": "source", "id": "fixture"}),
    );
    let context = DispatchContext {
        guild_id: Some(source.guild.into()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let probe = Probe {
        source,
        target,
        alliance,
        as_of,
        global_stop,
        seen: Cell::new(Unrouted),
    };
    // The destination is checked as a plan only. Never forward the source event.
    let result = dispatch_compiled(source.config, &probe, &event, &context);
    assert!(probe.seen.get() == expected);
    if expected == Unrouted {
        assert!(matches!(result, DispatchResult::Ignored));
    } else {
        assert!(matches!(result, DispatchResult::Dispatched));
    }
}

#[track_caller]
fn both(a: Endpoint<'_>, b: Endpoint<'_>, alliance: AllianceState<'static>, expected: Observation) {
    check(a, b, alliance, expected);
    check(b, a, alliance, expected);
}

#[test]
fn each_endpoint_needs_its_own_live_granted_plan_and_feature_before_consent() {
    let left = plan(rows("a", 1, "live", &["active"]));
    let right = plan(rows("b", 1, "live", &["active"]));
    let a = endpoint("a", "b", &left);
    let b = endpoint("b", "a", &right);
    both(a, b, ACTIVE, Confirmed);
    for (side, peer) in [(a, b), (b, a)] {
        let mut input = rows(side.guild, 2, "live", &["active"]);
        let mut disabled = input.clone();
        disabled
            .guild_modules
            .iter_mut()
            .find(|m| m.module_id == MODULE)
            .unwrap()
            .state = "disabled".into();
        let disabled = plan(disabled);
        input.entitlements.retain(|grant| grant.module_id != MODULE);
        let locked = plan(input);
        for config in [&locked, &disabled] {
            let unavailable = Endpoint { config, ..side };
            check(unavailable, peer, ACTIVE, Unrouted);
            check(peer, unavailable, ACTIVE, NotChecked);
        }
        for enabled in [None, Some(false)] {
            both(Endpoint { enabled, ..side }, peer, ACTIVE, NotChecked);
        }
        let wrong_plan = Endpoint {
            config: peer.config,
            ..side
        };
        check(peer, wrong_plan, ACTIVE, NotChecked);
    }
}

#[test]
fn replay_rechecks_each_membership_and_emergency_stop_in_both_directions() {
    let left = plan(rows("a", 1, "live", &["active"]));
    let right = plan(rows("b", 1, "live", &["active"]));
    let a = endpoint("a", "b", &left);
    let b = endpoint("b", "a", &right);
    both(a, b, ACTIVE, Confirmed);
    for (side, peer) in [(a, b), (b, a)] {
        let m = side.member;
        for member in [
            RelayMembership {
                status: "pending",
                ..m
            },
            RelayMembership {
                status: "suspended",
                ..m
            },
            RelayMembership {
                consent_confirmed: false,
                ..m
            },
            RelayMembership {
                relay_opted_in: false,
                ..m
            },
            RelayMembership {
                emergency_disabled: Some(true),
                ..m
            },
            RelayMembership {
                emergency_disabled: None,
                ..m
            },
        ] {
            both(Endpoint { member, ..side }, peer, ACTIVE, Withheld);
        }
    }
    for emergency_disabled in [Some(true), None] {
        both(
            a,
            b,
            AllianceState {
                emergency_disabled,
                ..ACTIVE
            },
            Withheld,
        );
    }
}

#[test]
fn global_stop_blocks_both_directions_until_a_current_clear_result() {
    let left = plan(rows("a", 1, "live", &["active"]));
    let right = plan(rows("b", 1, "live", &["active"]));
    let mut a = endpoint("a", "b", &left);
    let mut b = endpoint("b", "a", &right);
    both(a, b, ACTIVE, Confirmed);

    // The subscriptions stay live. Refresh the local evidence independently.
    let retry = UNIX_EPOCH + Duration::from_secs(1);
    a.member.as_of = retry;
    b.member.as_of = retry;
    let alliance = AllianceState {
        as_of: retry,
        ..ACTIVE
    };
    let clear = GlobalRelayStop {
        as_of: retry,
        ..CLEAR
    };
    for (source, target) in [(a, b), (b, a)] {
        for stop in [
            None,
            Some(CLEAR),
            Some(GlobalRelayStop {
                disabled: None,
                ..clear
            }),
            Some(GlobalRelayStop {
                disabled: Some(true),
                ..clear
            }),
        ] {
            check_at(source, target, alliance, retry, stop, Withheld);
        }
        check_at(source, target, alliance, retry, Some(clear), Confirmed);
    }
}

#[test]
fn target_plan_must_fit_the_worker_version_range_before_consent() {
    let left = plan(rows("a", 1, "live", &["active"]));
    let mut right = plan(rows("b", i64::MAX - 1, "live", &["active"]));
    let limit = i64::MAX as u64;
    assert_eq!(right.version, limit);
    let source = endpoint("a", "b", &left);
    check(source, endpoint("b", "a", &right), ACTIVE, Confirmed);
    for version in [0, limit + 1, u64::MAX] {
        right.version = version;
        check(source, endpoint("b", "a", &right), ACTIVE, NotChecked);
    }
}
