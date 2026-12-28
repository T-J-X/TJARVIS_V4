//! Offline role diagnostics for one already routed member join.

use super::{concrete, retry::WelcomeTarget, welcome_role_health, WelcomeRoleEvidence};
use std::time::SystemTime;
use tjarvis_core::is_valid_runtime_guild_id;
use tjarvis_discord::gateway::{DispatchContext, ModuleHealthState, NormalizedGatewayEvent};

/// Supply every independently verified match for this exact event, current
/// membership, join instant and live role setting. Pass no match on a gap,
/// departure or uncertain rejoin. A user ID, sequence or dedupe key cannot
/// distinguish two joins. The nested user ID is only a consistency check.
///
/// Call after compiled routing and access checks, with current role evidence.
/// `None` withholds the report when the event or join cannot be matched.
/// A health state describes the configured role only. It grants no authority,
/// consumes no event and neither assigns a role nor schedules a retry.
pub fn welcome_join_health(
    trusted_guild_id: &str,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
    now: SystemTime,
    verified: &[WelcomeTarget<'_>],
    evidence: &WelcomeRoleEvidence<'_>,
) -> Option<ModuleHealthState> {
    let [join] = verified else {
        return None;
    };
    if event.source_op != 0
        || event.event_type.as_str() != "GUILD_MEMBER_ADD"
        || !is_valid_runtime_guild_id(trusted_guild_id)
        || !concrete(trusted_guild_id)
        || join.guild_id != trusted_guild_id
        || evidence.guild_id != trusted_guild_id
        || context.guild_id.as_deref() != Some(trusted_guild_id)
        || event.guild_id.as_deref() != Some(trusted_guild_id)
        || event.payload.get("guild_id")?.as_str()? != trusted_guild_id
        || context.shard_id != event.source_shard
        || context.event_sequence != event.sequence
        || join.joined_at > now
        || !concrete(join.member_id)
        || event.payload.get("user")?.get("id")?.as_str()? != join.member_id
    {
        return None;
    }

    Some(welcome_role_health(
        trusted_guild_id,
        join.role_id,
        context,
        evidence,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::{Duration, UNIX_EPOCH};
    use tjarvis_discord::gateway::{
        event::RawGatewayEvent, Capability, ModuleHealthState::*, SyncState,
    };

    const TARGET: WelcomeTarget<'static> = WelcomeTarget {
        guild_id: "guild-A",
        member_id: "member-A",
        joined_at: UNIX_EPOCH,
        role_id: "welcome",
    };

    fn frame(wire: &str) -> NormalizedGatewayEvent {
        member_frame(wire, TARGET.member_id)
    }

    fn member_frame(wire: &str, member: &str) -> NormalizedGatewayEvent {
        let input = json!({
            "op": 0, "t": wire, "s": 0, "shard": [0, 1],
            "d": {"guild_id": TARGET.guild_id, "user": {"id": member}}
        });
        let raw = RawGatewayEvent::from_json_str(&input.to_string()).unwrap();
        NormalizedGatewayEvent::from_raw(raw).unwrap()
    }

    fn context() -> DispatchContext {
        DispatchContext {
            guild_id: Some(TARGET.guild_id.into()),
            capabilities: vec![Capability::DiscordRolesManage],
            shard_id: Some(0),
            event_sequence: Some(0),
        }
    }

    fn roles() -> WelcomeRoleEvidence<'static> {
        WelcomeRoleEvidence {
            guild_id: TARGET.guild_id,
            sync_state: SyncState::Healthy,
            guild_members_intent: Some(true),
            bot_position: Some(4),
            roles: &[(TARGET.role_id, Some(3))],
        }
    }

    fn check(
        event: &NormalizedGatewayEvent,
        verified: &[WelcomeTarget<'_>],
    ) -> Option<ModuleHealthState> {
        welcome_join_health(
            TARGET.guild_id,
            event,
            &context(),
            UNIX_EPOCH,
            verified,
            &roles(),
        )
    }

    #[test]
    fn a_sequence_collision_cannot_substitute_another_member_or_supply_a_role() {
        let mut event = frame("GUILD_MEMBER_ADD");
        event.payload["role_id"] = json!("replacement");
        assert_eq!(check(&event, &[TARGET]), Some(Ready));
        let other = member_frame("GUILD_MEMBER_ADD", "member-a");
        assert_eq!(event.dedupe_key, other.dedupe_key);
        assert_eq!(check(&other, &[TARGET]), None);
        let missing = WelcomeTarget {
            role_id: "replacement",
            ..TARGET
        };
        assert_eq!(check(&event, &[missing]), Some(BrokenReference));
    }

    #[test]
    fn require_one_verified_join_at_or_before_review() {
        let event = frame("GUILD_MEMBER_ADD");
        let later = WelcomeTarget {
            joined_at: UNIX_EPOCH + Duration::from_secs(1),
            ..TARGET
        };
        assert_eq!(check(&event, &[]), None);
        assert_eq!(check(&event, &[TARGET, TARGET]), None);
        assert_eq!(check(&event, &[later]), None);
        for ambiguous in [[TARGET, later], [later, TARGET]] {
            assert_eq!(
                welcome_join_health(
                    TARGET.guild_id,
                    &event,
                    &context(),
                    later.joined_at,
                    &ambiguous,
                    &roles(),
                ),
                None
            );
        }
    }

    #[test]
    fn a_top_level_id_cannot_replace_a_concrete_nested_member() {
        let mut event = frame("GUILD_MEMBER_ADD");
        event.payload["user_id"] = json!(TARGET.member_id);
        for user in [
            json!(null),
            json!({}),
            json!({"id": 1}),
            json!({"id": null}),
        ] {
            event.payload["user"] = user;
            assert_eq!(check(&event, &[TARGET]), None);
        }
        for member_id in ["", "*", "a,b", "a b", "<@123>", "a:b"] {
            let target = WelcomeTarget {
                member_id,
                ..TARGET
            };
            let malformed = member_frame("GUILD_MEMBER_ADD", member_id);
            assert_eq!(check(&malformed, &[target]), None);
        }
    }

    #[test]
    fn reject_non_join_frames_and_one_sided_or_conflicting_metadata() {
        for wire in [
            "GUILD_MEMBER_REMOVE",
            "GUILD_MEMBER_UPDATE",
            "guild_member_add",
        ] {
            assert_eq!(check(&frame(wire), &[TARGET]), None);
        }
        let mut event = frame("GUILD_MEMBER_ADD");
        event.source_op = 10;
        assert_eq!(check(&event, &[TARGET]), None);
        event.source_op = 0;
        for (shard, sequence) in [
            (None, Some(0)),
            (Some(0), None),
            (Some(1), Some(0)),
            (Some(0), Some(1)),
        ] {
            event.source_shard = shard;
            event.sequence = sequence;
            assert_eq!(check(&event, &[TARGET]), None);
        }
    }

    #[test]
    fn absent_metadata_does_not_make_an_opaque_wildcard_a_concrete_guild() {
        for guild_id in [TARGET.guild_id, "tenant*west", "a,b", "guild A"] {
            let mut event = frame("GUILD_MEMBER_ADD");
            event.guild_id = Some(guild_id.into());
            event.payload["guild_id"] = json!(guild_id);
            event.source_shard = None;
            event.sequence = None;
            let mut ctx = context();
            ctx.guild_id = Some(guild_id.into());
            ctx.shard_id = None;
            ctx.event_sequence = None;
            let target = WelcomeTarget { guild_id, ..TARGET };
            let evidence = WelcomeRoleEvidence {
                guild_id,
                ..roles()
            };
            let result =
                welcome_join_health(guild_id, &event, &ctx, UNIX_EPOCH, &[target], &evidence);
            assert_eq!(result, (guild_id == TARGET.guild_id).then_some(Ready));
        }
    }

    #[test]
    fn reject_foreign_scope_even_with_identical_member_and_role_ids() {
        let event = frame("GUILD_MEMBER_ADD");
        let foreign = "guild-a";
        let target = WelcomeTarget {
            guild_id: foreign,
            ..TARGET
        };
        assert_eq!(check(&event, &[target]), None);
        let mut changed = event.clone();
        changed.guild_id = Some(foreign.into());
        assert_eq!(check(&changed, &[TARGET]), None);
        let mut changed = event.clone();
        changed.payload["guild_id"] = json!(foreign);
        assert_eq!(check(&changed, &[TARGET]), None);
        let evaluate = |guild, ctx: &DispatchContext, evidence: &WelcomeRoleEvidence<'_>| {
            welcome_join_health(guild, &event, ctx, UNIX_EPOCH, &[TARGET], evidence)
        };
        assert_eq!(evaluate(foreign, &context(), &roles()), None);
        let mut ctx = context();
        ctx.guild_id = Some(foreign.into());
        assert_eq!(evaluate(TARGET.guild_id, &ctx, &roles()), None);
        let mut evidence = roles();
        evidence.guild_id = foreign;
        assert_eq!(evaluate(TARGET.guild_id, &context(), &evidence), None);
    }

    #[test]
    fn a_matched_join_still_needs_current_role_checks() {
        let event = frame("GUILD_MEMBER_ADD");
        let evaluate = |ctx: &DispatchContext, evidence: &WelcomeRoleEvidence<'_>| {
            welcome_join_health(
                TARGET.guild_id,
                &event,
                ctx,
                UNIX_EPOCH,
                &[TARGET],
                evidence,
            )
        };
        let mut evidence = roles();
        evidence.bot_position = Some(3);
        assert_eq!(evaluate(&context(), &evidence), Some(RoleHierarchyFailed));
        evidence.guild_members_intent = None;
        assert_eq!(evaluate(&context(), &evidence), Some(IntentRequired));
        evidence.sync_state = SyncState::RequiresSync;
        assert_eq!(evaluate(&context(), &evidence), Some(SyncRequired));
        let mut ctx = context();
        ctx.capabilities = vec![Capability::Custom("discord.roles.manage".into())];
        assert_eq!(evaluate(&ctx, &roles()), Some(MissingPermission));
    }
}
