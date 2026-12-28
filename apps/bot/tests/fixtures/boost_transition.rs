//! Synthetic, independently verified member observations. No grant, removal,
//! messaging or persistence. The classifier itself retains no replay state.
use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_discord::gateway::{incremental_plan, GuildSyncTarget};
use tjarvis_modules::boosters::{
    check_perk_removal, classify_transition, BoostEvidence::*, BoostTransition, MemberObservation,
    PerkGrant, PerkRoleCheck, PerkTarget,
};

const MODULE: &str = "booster-perks";
const UPDATE: &str = "GUILD_MEMBER_UPDATE";
const PRIOR: MemberObservation<'static> = MemberObservation {
    guild_id: "guild-a",
    member_id: "fixture",
    evidence: VerifiedInactive,
};
const ACTIVE: MemberObservation<'static> = MemberObservation {
    evidence: VerifiedActive,
    ..PRIOR
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Observation {
    Unrouted,
    GuildOnly,
    Classified(Option<BoostTransition>),
}
use Observation::*;

struct Probe {
    intent: bool,
    prior: MemberObservation<'static>,
    current: MemberObservation<'static>,
    seen: Cell<Observation>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // A private classification requests no Discord operation.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert_eq!(self.seen.replace(GuildOnly), Unrouted);
        if event.event_type.as_str() == UPDATE {
            let result = classify_transition(
                context.guild_id.as_deref().unwrap(),
                event.payload["user"]["id"].as_str().unwrap_or_default(),
                self.intent,
                self.prior,
                self.current,
            );
            self.seen.set(Classified(result));
        } else {
            assert!(event.event_type.as_str() == "GUILD_UPDATE");
        }
        DispatchResult::Dispatched
    }
}

impl Probe {
    fn start() -> Self {
        Self {
            intent: true,
            prior: PRIOR,
            current: ACTIVE,
            seen: Cell::new(Unrouted),
        }
    }

    #[track_caller]
    fn check(&self, config: &CompiledRuntimeConfig, event: &Event, expected: Observation) {
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![],
        };
        let result = dispatch_compiled(config, self, event, &context);
        assert_eq!(self.seen.replace(Unrouted), expected);
        if event.guild_id != context.guild_id {
            assert!(matches!(result, DispatchResult::Error(_)));
        } else if expected == Unrouted {
            assert!(matches!(result, DispatchResult::Ignored));
        } else {
            assert!(matches!(result, DispatchResult::Dispatched));
        }
    }
}

fn member(sequence: u64, guild: &str, since: Option<&str>) -> Event {
    let raw = json!({
        "op":0, "t":UPDATE, "s":sequence,
        "d":{"guild_id":guild, "user":{"id":PRIOR.member_id}, "premium_since":since}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

#[test]
fn replay_after_refreshing_the_verified_prior_state_has_no_second_transition() {
    use BoostTransition::{Ended, Started};
    let config = plan(rows(PRIOR.guild_id, 1, "live", &["active"]));
    let start = member(16, PRIOR.guild_id, Some("2020-01-01T00:00:00Z"));
    let end = member(18, PRIOR.guild_id, None);
    let mut probe = Probe::start();
    probe.intent = false;
    probe.check(&config, &start, Classified(None));
    probe.intent = true;
    probe.check(&config, &start, Classified(Some(Started)));
    // Classification is stateless. Unchanged inputs reproduce the evidence.
    probe.check(&config, &start, Classified(Some(Started)));
    // The synthetic caller now supplies the verified state as prior evidence.
    probe.prior = probe.current;
    probe.check(&config, &start, Classified(None));

    let roles = frame(
        UPDATE,
        json!({"guild_id":PRIOR.guild_id,"user":{"id":PRIOR.member_id},"roles":["role"]}),
    );
    probe.current.evidence = Indirect;
    probe.check(&config, &roles, Classified(None));
    let missing = frame(
        UPDATE,
        json!({"guild_id":PRIOR.guild_id, "user":{"id":PRIOR.member_id}}),
    );
    probe.current.evidence = Unknown;
    probe.check(&config, &missing, Classified(None));
    probe.current = PRIOR;
    let total = frame(
        "GUILD_UPDATE",
        json!({"id":PRIOR.guild_id,"premium_subscription_count":0}),
    );
    probe.check(&config, &total, GuildOnly);
    probe.check(&config, &end, Classified(Some(Ended)));
    probe.prior = probe.current;
    probe.check(&config, &end, Classified(None));
}

#[test]
fn uncertain_foreign_or_unrouted_updates_never_establish_a_boost() {
    let mut input = rows(PRIOR.guild_id, 1, "live", &["active"]);
    let a = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows(PRIOR.guild_id, 1, "disabled", &["active"]));
    let b = plan(rows("guild-b", 1, "live", &["active"]));
    let since = Some("2020-01-01T00:00:00Z");
    let event = member(16, PRIOR.guild_id, since);
    let mut probe = Probe::start();
    for config in [&locked, &disabled, &b] {
        probe.check(config, &event, Unrouted);
    }
    for evidence in [Unknown, Stale, Conflicting] {
        probe.current.evidence = evidence;
        probe.check(&a, &event, Classified(None));
    }
    probe.current = ACTIVE;
    probe.prior.member_id = "other";
    probe.check(&a, &event, Classified(None));
    probe.prior = PRIOR;
    let absent = frame(UPDATE, json!({"guild_id":PRIOR.guild_id, "user":{}}));
    probe.check(&a, &absent, Classified(None));
    let same_member = member(16, "guild-b", since);
    probe.check(&b, &same_member, Classified(None));
    probe.current.guild_id = "guild-b";
    probe.check(&b, &same_member, Classified(None));
    probe.prior.guild_id = "guild-b";
    probe.check(&b, &same_member, Classified(Some(BoostTransition::Started)));

    let role_edit = frame(
        "GUILD_ROLE_UPDATE",
        json!({"guild_id":"guild-b", "role":{"id":"role"}}),
    );
    assert_eq!(
        incremental_plan("guild-b", &role_edit).unwrap().targets,
        [GuildSyncTarget::Roles]
    );
    probe.check(&b, &role_edit, Unrouted);
    for wire in [
        "GUILD_MEMBER_ADD",
        "GUILD_MEMBER_REMOVE",
        "GUILD_ROLE_DELETE",
    ] {
        probe.check(
            &b,
            &frame(
                wire,
                json!({"guild_id":"guild-b", "user":{"id":PRIOR.member_id}}),
            ),
            Unrouted,
        );
    }
    probe.check(
        &b,
        &frame(
            "INTERACTION_CREATE",
            json!({"guild_id":"guild-b","id":"action"}),
        ),
        Unrouted,
    );
}

// The role-specific probe is independent of the capability-free classifier.
// Some(false) means we checked the evidence. None means the check never ran.
struct Removal<'a> {
    roles: &'a [PerkRoleCheck<'a>],
    grants: &'a [PerkGrant<'a>],
    decision: Cell<Option<bool>>,
}

impl Dispatcher for Removal<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[Capability::DiscordRolesManage]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        if event.event_type.as_str() == "GUILD_UPDATE" {
            return DispatchResult::Ignored;
        }
        assert_eq!(event.event_type.as_str(), UPDATE);
        let selected = PerkTarget {
            guild_id: context.guild_id.as_deref().unwrap(),
            member_id: event.payload["user"]["id"].as_str().unwrap_or_default(),
            role_id: "perk",
        };
        // Replay one verified end with independently refreshed role and grant evidence.
        let eligible = check_perk_removal(selected, true, ACTIVE, PRIOR, self.roles, self.grants);
        assert_eq!(self.decision.replace(Some(eligible)), None);
        DispatchResult::Dispatched
    }
}

fn removal(
    config: &CompiledRuntimeConfig,
    event: &Event,
    capabilities: Vec<Capability>,
    roles: &[PerkRoleCheck<'_>],
    grants: &[PerkGrant<'_>],
) -> (DispatchResult, Option<bool>) {
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities,
    };
    let probe = Removal {
        roles,
        grants,
        decision: Cell::new(None),
    };
    let result = dispatch_compiled(config, &probe, event, &context);
    (result, probe.decision.get())
}

#[test]
fn replayed_end_rechecks_routing_permission_and_current_perk_ownership() {
    use Capability::DiscordRolesManage;
    use DispatchResult::{BlockedByCapability, Dispatched, Error, Ignored};
    let guild = PRIOR.guild_id;
    let live = plan(rows(guild, 1, "live", &["active"]));
    let end = member(18, guild, None);
    let target = PerkTarget {
        guild_id: guild,
        member_id: PRIOR.member_id,
        role_id: "perk",
    };
    let role = PerkRoleCheck {
        target,
        current: true,
        can_manage_role: true,
        role_assignable: true,
        target_position: Some(2),
        bot_position: Some(3),
    };
    let owned = PerkGrant {
        target,
        current: true,
        module_id: Some(MODULE),
    };
    let manual = PerkGrant {
        module_id: None,
        ..owned
    };
    let other = PerkGrant {
        module_id: Some("onboarding-welcome-and-goodbye"),
        ..owned
    };
    let foreign = PerkGrant {
        target: PerkTarget {
            guild_id: "guild-b",
            ..target
        },
        ..owned
    };
    let check = |roles: &[PerkRoleCheck<'_>], grants: &[PerkGrant<'_>]| {
        let (result, decision) = removal(&live, &end, vec![DiscordRolesManage], roles, grants);
        assert!(matches!(result, Dispatched));
        decision.expect("the compiled member update reached the probe")
    };
    assert!(check(&[role], &[owned]));
    let stale = PerkGrant {
        current: false,
        ..owned
    };
    for grant in [manual, other, foreign, stale] {
        assert!(!check(&[role], &[grant]));
        assert!(!check(&[role], &[owned, grant]));
    }
    assert!(!check(&[role], &[]));
    assert!(!check(&[role, role], &[owned]));
    let drift = PerkRoleCheck {
        can_manage_role: false,
        ..role
    };
    assert!(!check(&[drift], &[owned]));
    let moved = PerkRoleCheck {
        target_position: role.bot_position,
        ..role
    };
    assert!(!check(&[moved], &[owned]));

    let route = |config: &CompiledRuntimeConfig, event: &Event, capabilities| {
        removal(config, event, capabilities, &[role], &[owned])
    };
    for caps in [
        vec![],
        vec![Capability::Custom("discord.roles.manage".into())],
    ] {
        assert!(matches!(
            route(&live, &end, caps),
            (BlockedByCapability, None)
        ));
    }
    for blocked in [
        rows(guild, 2, "disabled", &["active"]),
        rows(guild, 2, "live", &[]),
    ] {
        assert!(matches!(
            route(&plan(blocked), &end, vec![DiscordRolesManage]),
            (Ignored, None)
        ));
    }
    let left = frame(
        "GUILD_MEMBER_REMOVE",
        json!({"guild_id":guild, "user":{"id":PRIOR.member_id}}),
    );
    let total = frame(
        "GUILD_UPDATE",
        json!({"id":guild, "premium_subscription_count":0}),
    );
    for skipped in [left, total] {
        assert!(matches!(
            route(&live, &skipped, vec![DiscordRolesManage]),
            (Ignored, None)
        ));
    }
    let foreign_end = member(18, "guild-b", None);
    assert!(matches!(
        route(&live, &foreign_end, vec![DiscordRolesManage]),
        (Error(_), None)
    ));
    let wrong_member = frame(
        UPDATE,
        json!({"guild_id":guild, "user":{"id":"other"}, "premium_since":null}),
    );
    assert!(matches!(
        route(&live, &wrong_member, vec![DiscordRolesManage]),
        (Dispatched, Some(false))
    ));
    assert!(check(&[role], &[owned]));
}
