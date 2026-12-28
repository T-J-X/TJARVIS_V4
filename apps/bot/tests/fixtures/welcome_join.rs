//! Synthetic diagnostics only. A routed frame cannot establish membership.
use std::time::{Duration, UNIX_EPOCH};

use super::{
    dispatch_compiled, json, plan, rows, Capability, Cell, CompiledRuntimeConfig, DispatchContext,
    DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_bot::onboarding::{
    join::welcome_join_health, retry::WelcomeTarget, WelcomeRoleEvidence,
};
use tjarvis_discord::gateway::{ModuleHealthState as Health, SyncState};

const ADD: &str = "GUILD_MEMBER_ADD";
const A: WelcomeTarget<'static> = WelcomeTarget {
    guild_id: "a",
    member_id: "same-member",
    joined_at: UNIX_EPOCH,
    role_id: "same-role",
};
const B: WelcomeTarget<'static> = WelcomeTarget { guild_id: "b", ..A };

fn member(guild: &str, wire: &str, user: &str) -> Event {
    let raw = json!({
        "op": 0, "t": wire, "s": 17, "shard": [1, 2],
        "d": { "guild_id": guild, "user": { "id": user } }
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

fn context(guild: &str) -> DispatchContext {
    DispatchContext {
        guild_id: Some(guild.into()),
        shard_id: Some(1),
        event_sequence: Some(17),
        capabilities: vec![Capability::DiscordRolesManage],
    }
}

fn roles(guild_id: &str) -> WelcomeRoleEvidence<'_> {
    WelcomeRoleEvidence {
        guild_id,
        sync_state: SyncState::Healthy,
        guild_members_intent: Some(true),
        bot_position: Some(7),
        roles: &[(A.role_id, Some(2)), ("higher", Some(8))],
    }
}

struct Probe<'a> {
    guild: &'a str,
    verified: &'a [WelcomeTarget<'a>],
    roles: &'a WelcomeRoleEvidence<'a>,
    called: Cell<bool>,
    health: Cell<Option<Health>>,
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        "onboarding-welcome-and-goodbye"
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[Capability::DiscordRolesManage]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert!(!self.called.replace(true));
        let Some(state) = welcome_join_health(
            self.guild,
            event,
            context,
            UNIX_EPOCH,
            self.verified,
            self.roles,
        ) else {
            return DispatchResult::Ignored;
        };
        self.health.set(Some(state));
        DispatchResult::Dispatched
    }
}

fn route(
    plan: &CompiledRuntimeConfig,
    event: &Event,
    context: &DispatchContext,
    verified: &[WelcomeTarget<'_>],
    evidence: &WelcomeRoleEvidence<'_>,
) -> (DispatchResult, bool, Option<Health>) {
    let probe = Probe {
        guild: &plan.guild_id,
        verified,
        roles: evidence,
        called: Cell::new(false),
        health: Cell::new(None),
    };
    let result = dispatch_compiled(plan, &probe, event, context);
    (result, probe.called.get(), probe.health.take())
}

#[test]
fn identical_member_role_and_gateway_coordinates_do_not_transfer_join_evidence() {
    for (local, other) in [(A, B), (B, A)] {
        let active = plan(rows(local.guild_id, 1, "live", &["active"]));
        let ctx = context(local.guild_id);
        let join = member(local.guild_id, ADD, local.member_id);
        let check =
            |event: &Event, verified: &[WelcomeTarget<'_>], evidence: &WelcomeRoleEvidence<'_>| {
                match route(&active, event, &ctx, verified, evidence) {
                    (DispatchResult::Dispatched, true, Some(state)) => Some(state),
                    (DispatchResult::Ignored, true, None) => None,
                    _ => panic!("expected one diagnostic callback"),
                }
            };
        let current = roles(local.guild_id);
        let foreign = roles(other.guild_id);
        assert_eq!(check(&join, &[local], &current), Some(Health::Ready));
        assert_eq!(check(&join, &[local], &foreign), None);
        assert_eq!(check(&join, &[other], &foreign), None);
        let collision = member(local.guild_id, ADD, "other-member");
        assert!(collision.dedupe_key == join.dedupe_key);
        assert_eq!(check(&collision, &[local], &current), None);
        let future = WelcomeTarget {
            joined_at: UNIX_EPOCH + Duration::from_micros(1),
            ..local
        };
        let changed = WelcomeTarget {
            role_id: "higher",
            ..local
        };
        assert_eq!(check(&join, &[], &current), None);
        for bad in [other, future] {
            assert_eq!(check(&join, &[bad], &current), None);
        }
        for ambiguous in [
            [local, other],
            [other, local],
            [local, changed],
            [changed, local],
        ] {
            assert_eq!(check(&join, &ambiguous, &current), None);
        }
        assert_eq!(
            check(&join, &[changed], &current),
            Some(Health::RoleHierarchyFailed)
        );
        assert_eq!(check(&join, &[local], &current), Some(Health::Ready));
    }
}

#[test]
fn routing_rejections_and_unverified_joins_are_distinct() {
    use DispatchResult::{Dispatched, Error, Ignored};
    let active = plan(rows("a", 1, "live", &["active"]));
    let expired = plan(rows("a", 2, "live", &["expired"]));
    let join = member("a", ADD, A.member_id);
    let send = |config: &CompiledRuntimeConfig, event: &Event, ctx: &DispatchContext| {
        route(config, event, ctx, &[A], &roles("a"))
    };
    let ctx = context("a");
    assert!(matches!(
        send(&active, &join, &ctx),
        (Dispatched, true, Some(Health::Ready))
    ));
    assert!(matches!(
        send(&expired, &join, &ctx),
        (Ignored, false, None)
    ));
    assert!(matches!(
        send(&active, &join, &context("b")),
        (Error(_), false, None)
    ));
    let leave = member("a", "GUILD_MEMBER_REMOVE", A.member_id);
    assert!(matches!(send(&active, &leave, &ctx), (Ignored, true, None)));
    let mut control = join.clone();
    control.source_op = 10;
    assert!(matches!(
        send(&active, &control, &ctx),
        (Ignored, false, None)
    ));
    let unnumbered = Event::from_raw(RawGatewayEvent {
        op: 0,
        event_type: Some(ADD.into()),
        sequence: None,
        shard: None,
        d: join.payload.clone(),
    })
    .unwrap();
    let unobserved = DispatchContext {
        shard_id: None,
        event_sequence: None,
        ..context("a")
    };
    assert!(matches!(
        send(&active, &unnumbered, &unobserved),
        (Dispatched, true, Some(Health::Ready))
    ));
    assert!(matches!(
        send(&active, &unnumbered, &ctx),
        (Ignored, true, None)
    ));
    // The router rejects contradictory metadata. The join check additionally
    // withholds a report when only one side supplies a shard or sequence.
    for (shard_id, event_sequence) in [
        (Some(0), Some(17)),
        (Some(1), Some(18)),
        (None, Some(17)),
        (Some(1), None),
    ] {
        let partial = DispatchContext {
            shard_id,
            event_sequence,
            ..context("a")
        };
        let result = send(&active, &join, &partial);
        if shard_id.is_none() || event_sequence.is_none() {
            assert!(matches!(result, (Ignored, true, None)));
        } else {
            assert!(matches!(result, (Error(_), false, None)));
        }
    }
}
