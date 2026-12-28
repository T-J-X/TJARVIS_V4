//! Synthetic diagnostic callback only. Ready never authorizes a grant.
//! No role mutation, welcome delivery, delayed job or new gateway handler.
use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_bot::onboarding::{welcome_role_health, WelcomeRoleEvidence};
use tjarvis_discord::gateway::{ModuleHealthState as Health, SyncState};

const MODULE: &str = "onboarding-welcome-and-goodbye";
const JOIN: &str = "GUILD_MEMBER_ADD";
const ROLE: &str = "welcome-role";

fn healthy(guild_id: &str) -> WelcomeRoleEvidence<'_> {
    WelcomeRoleEvidence {
        guild_id,
        sync_state: SyncState::Healthy,
        guild_members_intent: Some(true),
        bot_position: Some(7),
        roles: &[(ROLE, Some(2))],
    }
}

struct Diagnostic<'a> {
    role: &'a str,
    evidence: WelcomeRoleEvidence<'a>,
    calls: Cell<usize>,
    health: Cell<Option<Health>>,
}

impl Dispatcher for Diagnostic<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[Capability::DiscordRolesManage]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        self.calls.set(self.calls.get() + 1);
        if event.event_type.as_str() != JOIN {
            return DispatchResult::Ignored;
        }
        let guild = event.guild_id.as_deref().expect("scoped member event");
        let state = welcome_role_health(guild, self.role, context, &self.evidence);
        self.health.set(Some(state));
        DispatchResult::Dispatched
    }
}

fn run(
    config: &CompiledRuntimeConfig,
    wire: &str,
    role: &str,
    evidence: WelcomeRoleEvidence<'_>,
    capability: Capability,
) -> (DispatchResult, usize, Option<Health>) {
    // Deliberately reuse the member, display name and role ID in both guilds.
    let event = frame(
        wire,
        json!({"guild_id": config.guild_id, "user": {"id": "member-a", "username": "Sam"}}),
    );
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![capability],
    };
    let probe = Diagnostic {
        role,
        evidence,
        calls: Cell::new(0),
        health: Cell::new(None),
    };
    let result = dispatch_compiled(config, &probe, &event, &context);
    (result, probe.calls.get(), probe.health.take())
}

#[test]
fn routed_joins_need_current_evidence_for_the_exact_guild() {
    let a = plan(rows("guild-a", 1, "live", &["active"]));
    let b = plan(rows("guild-b", 1, "live", &["active"]));
    let check = |config: &CompiledRuntimeConfig, evidence: WelcomeRoleEvidence<'_>| {
        let (result, calls, health) =
            run(config, JOIN, ROLE, evidence, Capability::DiscordRolesManage);
        assert!(matches!(result, DispatchResult::Dispatched));
        assert_eq!(calls, 1);
        health.expect("join reached the diagnostic")
    };
    assert_eq!(check(&a, healthy("guild-a")), Health::Ready);
    assert_eq!(check(&b, healthy("guild-a")), Health::BrokenReference);
    let mut local = healthy("guild-b");
    local.guild_members_intent = None;
    assert_eq!(check(&b, local), Health::IntentRequired);
    let mut stale = healthy("guild-b");
    stale.sync_state = SyncState::RequiresSync;
    assert_eq!(check(&b, stale), Health::SyncRequired);
    let mut ambiguous = healthy("guild-b");
    ambiguous.roles = &[(ROLE, Some(2)), (ROLE, Some(3))];
    assert_eq!(check(&b, ambiguous), Health::BrokenReference);
    let mut moved = healthy("guild-b");
    moved.roles = &[(ROLE, Some(7))];
    assert_eq!(check(&b, moved), Health::RoleHierarchyFailed);
    assert_eq!(check(&b, healthy("guild-b")), Health::Ready);
}

#[test]
fn initial_and_delayed_checks_agree_on_the_exact_role_reference() {
    use std::time::UNIX_EPOCH;
    use tjarvis_bot::onboarding::retry::{is_retry_candidate, CurrentWelcome, WelcomeTarget};

    let guild = "guild-a";
    let config = plan(rows(guild, 1, "live", &["active"]));
    let current = DispatchContext {
        guild_id: Some(guild.into()),
        capabilities: vec![Capability::DiscordRolesManage],
        shard_id: None,
        event_sequence: None,
    };
    for role in [ROLE, "*", "<@&123>", "role:a", "role A", guild] {
        let roles = [(role, Some(2))];
        let evidence = || WelcomeRoleEvidence {
            roles: &roles,
            ..healthy(guild)
        };
        let (result, calls, health) = run(
            &config,
            JOIN,
            role,
            evidence(),
            Capability::DiscordRolesManage,
        );
        assert!(matches!(result, DispatchResult::Dispatched));
        assert_eq!(calls, 1);
        let expected = if role == ROLE {
            Health::Ready
        } else {
            Health::BrokenReference
        };
        assert_eq!(health, Some(expected));

        let target = WelcomeTarget {
            guild_id: guild,
            member_id: "member-a",
            joined_at: UNIX_EPOCH,
            role_id: role,
        };
        let retry = CurrentWelcome {
            target,
            as_of: UNIX_EPOCH,
            module_authorized: true,
            assignment_authorized: true,
            already_held: Some(false),
            idempotency_clear: true,
            context: &current,
            roles: &evidence(),
        };
        assert_eq!(
            is_retry_candidate(guild, target, UNIX_EPOCH, &[retry]),
            role == ROLE
        );
    }
}

#[test]
fn leaves_role_feedback_and_missing_access_never_produce_join_health() {
    use Capability::DiscordRolesManage;
    use DispatchResult::{BlockedByCapability, Ignored};

    let mut input = rows("guild-a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let send = |config, wire, cap| run(config, wire, ROLE, healthy("guild-a"), cap);
    // Removal is subscribed, but the test callback only diagnoses joins.
    assert!(matches!(
        send(&active, "GUILD_MEMBER_REMOVE", DiscordRolesManage),
        (Ignored, 1, None)
    ));
    assert!(matches!(
        send(&active, "GUILD_MEMBER_UPDATE", DiscordRolesManage),
        (Ignored, 0, None)
    ));
    assert!(matches!(
        send(&locked, JOIN, DiscordRolesManage),
        (Ignored, 0, None)
    ));
    let lookalike = Capability::Custom(DiscordRolesManage.as_str().into());
    assert!(matches!(
        send(&active, JOIN, lookalike),
        (BlockedByCapability, 0, None)
    ));
}
