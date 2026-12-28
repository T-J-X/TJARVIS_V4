//! Synthetic join routing followed by a separate offline retry check.
//! The caller attests to membership, join time and safe role assignment.
//! No timer, reservation, role mutation or welcome delivery.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, json, plan, rows, Capability, Cell, CompiledRuntimeConfig, DispatchContext,
    DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_bot::onboarding::{
    retry::{is_retry_candidate, CurrentWelcome, WelcomeTarget},
    WelcomeRoleEvidence,
};
use tjarvis_discord::gateway::SyncState;

const MODULE: &str = "onboarding-welcome-and-goodbye";
const JOIN: &str = "GUILD_MEMBER_ADD";
const A: WelcomeTarget<'static> = WelcomeTarget {
    guild_id: "a",
    member_id: "same-member",
    role_id: "same-role",
    joined_at: UNIX_EPOCH,
};
const B: WelcomeTarget<'static> = WelcomeTarget { guild_id: "b", ..A };

fn member(guild: &str, user: &str, wire: &str, sequence: u64) -> Event {
    let raw = json!({"op":0, "t":wire, "s":sequence, "d":{"guild_id":guild,"user":{"id":user}}});
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

struct Origin {
    verified_join: Option<WelcomeTarget<'static>>,
    pinned: Cell<Option<WelcomeTarget<'static>>>,
}

impl Dispatcher for Origin {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[Capability::DiscordRolesManage]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let Some(join) = self.verified_join else {
            return DispatchResult::Ignored;
        };
        // The nested ID is only a consistency check, never proof of identity.
        if event.event_type.as_str() != JOIN
            || context.guild_id.as_deref() != Some(join.guild_id)
            || event.payload["user"]["id"].as_str() != Some(join.member_id)
        {
            return DispatchResult::Ignored;
        }
        assert!(self.pinned.replace(Some(join)).is_none());
        DispatchResult::Dispatched
    }
}

fn routed(
    config: &CompiledRuntimeConfig,
    event: &Event,
    verified_join: Option<WelcomeTarget<'static>>,
) -> Option<WelcomeTarget<'static>> {
    let origin = Origin {
        verified_join,
        pinned: Cell::new(None),
    };
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        event_sequence: event.sequence,
        shard_id: event.source_shard,
        capabilities: vec![Capability::DiscordRolesManage],
    };
    let result = dispatch_compiled(config, &origin, event, &context);
    let pinned = origin.pinned.take();
    if pinned.is_some() {
        assert!(matches!(result, DispatchResult::Dispatched));
    } else {
        assert!(matches!(result, DispatchResult::Ignored));
    }
    pinned
}

// Resolve current bot context and role positions afresh, outside the ingress callback.
fn refreshed(guild: &'static str) -> (DispatchContext, WelcomeRoleEvidence<'static>) {
    let context = DispatchContext {
        guild_id: Some(guild.into()),
        event_sequence: None,
        shard_id: None,
        capabilities: vec![Capability::DiscordRolesManage],
    };
    let roles = WelcomeRoleEvidence {
        guild_id: guild,
        guild_members_intent: Some(true),
        sync_state: SyncState::Healthy,
        bot_position: Some(7),
        roles: &[(A.role_id, Some(2))],
    };
    (context, roles)
}

fn current<'a>(
    config: &CompiledRuntimeConfig,
    target: WelcomeTarget<'a>,
    as_of: SystemTime,
    evidence: &'a (DispatchContext, WelcomeRoleEvidence<'static>),
) -> CurrentWelcome<'a> {
    let entry = config
        .compiled_modules
        .iter()
        .find(|m| m.module_id == MODULE)
        .unwrap();
    CurrentWelcome {
        target,
        as_of,
        module_authorized: config.guild_id == target.guild_id
            && entry.enabled
            && !entry.locked_by_entitlement,
        assignment_authorized: true,
        already_held: Some(false),
        idempotency_clear: true,
        context: &evidence.0,
        roles: &evidence.1,
    }
}

#[test]
fn replay_after_departure_or_rejoin_cannot_reuse_the_first_join() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let join = member("a", A.member_id, JOIN, 17);
    let collision = member("a", "other", JOIN, 17);
    let retry = member("a", A.member_id, JOIN, 18);
    assert!(join.dedupe_key == collision.dedupe_key && join.dedupe_key != retry.dedupe_key);
    assert!(routed(&a, &join, None).is_none());
    assert!(routed(&a, &collision, Some(A)).is_none());
    let original = routed(&a, &join, Some(A)).unwrap();
    assert!(routed(&a, &retry, Some(A)) == Some(original));
    let leave = member("a", A.member_id, "GUILD_MEMBER_REMOVE", 19);
    assert!(routed(&a, &leave, Some(A)).is_none());
    let tick = Duration::from_secs(1);
    let departed_at = UNIX_EPOCH + tick;
    // Independently confirmed departure leaves no current membership.
    assert!(!is_retry_candidate("a", original, departed_at, &[]));
    let next = WelcomeTarget {
        joined_at: departed_at + tick,
        ..A
    };
    let now = next.joined_at + tick;
    let rejoin = member("a", A.member_id, JOIN, 20);
    let later = routed(&a, &rejoin, Some(next)).unwrap();
    let evidence = refreshed("a");
    let live = current(&a, next, now, &evidence);
    assert!(!is_retry_candidate("a", original, now, &[live]));
    assert!(is_retry_candidate("a", later, now, &[live]));

    let other = member("b", B.member_id, JOIN, 17);
    assert!(routed(&b, &other, Some(A)).is_none());
    let local = routed(&b, &other, Some(B)).unwrap();
    let independent = refreshed("b");
    let mut in_b = current(&b, B, now, &independent);
    assert!(!is_retry_candidate("b", original, now, &[in_b]));
    assert!(is_retry_candidate("b", local, now, &[in_b]));
    in_b.idempotency_clear = false;
    assert!(!is_retry_candidate("b", local, now, &[in_b]));
}

#[test]
fn an_initial_subscription_cannot_replace_current_plan_and_assignment_checks() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let join = member("a", A.member_id, JOIN, 17);
    let pending = routed(&a, &join, Some(A)).unwrap();
    let now = UNIX_EPOCH + Duration::from_secs(1);
    let mut facts = refreshed("a");
    let check = |row: CurrentWelcome<'_>| is_retry_candidate("a", pending, now, &[row]);
    for denied in [
        plan(rows("a", 2, "live", &["expired"])),
        plan(rows("a", 3, "disabled", &["active"])),
    ] {
        assert!(routed(&denied, &join, Some(A)).is_none());
        assert!(!check(current(&denied, A, now, &facts)));
    }
    let restored = plan(rows("a", 4, "live", &["active"]));
    let live = current(&restored, A, now, &facts);
    assert!(check(live));
    assert!(!check(CurrentWelcome {
        assignment_authorized: false,
        ..live
    }));
    assert!(!check(CurrentWelcome {
        as_of: UNIX_EPOCH,
        ..live
    }));
    facts.0.capabilities = vec![Capability::Custom("discord.roles.manage".into())];
    assert!(!check(current(&restored, A, now, &facts)));
    facts.0.capabilities = vec![Capability::DiscordRolesManage];
    facts.1.guild_members_intent = None;
    assert!(!check(current(&restored, A, now, &facts)));
    facts.1.guild_members_intent = Some(true);
    facts.1.roles = &[(A.role_id, Some(7))];
    assert!(!check(current(&restored, A, now, &facts)));
    let feedback = member("a", A.member_id, "GUILD_MEMBER_UPDATE", 21);
    assert!(routed(&restored, &feedback, Some(A)).is_none());
}
