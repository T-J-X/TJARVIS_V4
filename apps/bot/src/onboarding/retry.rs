//! Offline recheck for a welcome role delayed after a verified member join.
//! No gateway payload, display name or full member role list is needed.

use super::{welcome_role_health, WelcomeRoleEvidence};
use std::time::SystemTime;
use tjarvis_discord::gateway::{DispatchContext, ModuleHealthState};

/// Pin the original assignment across retries. Establish the member and join
/// instant independently when handling a routed `GUILD_MEMBER_ADD`. A gateway
/// sequence, dedupe key or unverified nested user field cannot identify a join.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct WelcomeTarget<'a> {
    pub guild_id: &'a str,
    pub member_id: &'a str,
    pub joined_at: SystemTime,
    pub role_id: &'a str,
}

/// Resolve the current membership and live role setting independently of the
/// pending target. Supply no row on departure, uncertain continuity, ambiguous
/// join times or an incomplete read. Keep these private facts out of logs.
#[derive(Clone, Copy)]
pub struct CurrentWelcome<'a> {
    pub target: WelcomeTarget<'a>,
    /// Every field, including the bot context and positions, must be current
    /// at this trusted instant. Refresh all of them on each attempt.
    pub as_of: SystemTime,
    /// Live module and explicit entitlement for this guild.
    pub module_authorized: bool,
    /// Platform approval for this exact member and safe, assignable role.
    pub assignment_authorized: bool,
    /// Current possession of this role. Unknown cannot establish absence.
    pub already_held: Option<bool>,
    /// Central check for the original operation. A prior claim, completed
    /// grant or uncertain outcome cannot establish clearance.
    pub idempotency_clear: bool,
    pub context: &'a DispatchContext,
    pub roles: &'a WelcomeRoleEvidence<'a>,
}

fn concrete(id: &str) -> bool {
    !id.is_empty()
        && !id.contains(['*', ':', '@', '<', '>', ','])
        && !id.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Check a due retry in an independently selected guild. Pass all matching
/// current observations, preserving duplicates. A later join by the same
/// member cannot inherit the old attempt, even if the role has not changed.
///
/// This repeatable check grants no authority and reserves nothing. The caller
/// owns scheduling, cancellation, atomic replay protection and rate limits.
#[must_use]
pub fn is_retry_candidate(
    trusted_guild_id: &str,
    pending: WelcomeTarget<'_>,
    now: SystemTime,
    current: &[CurrentWelcome<'_>],
) -> bool {
    let [live] = current else {
        return false;
    };
    pending.guild_id == trusted_guild_id
        && [trusted_guild_id, pending.member_id, pending.role_id]
            .into_iter()
            .all(concrete)
        && pending.joined_at <= now
        && live.as_of == now
        && live.target == pending
        && live.module_authorized
        && live.assignment_authorized
        && live.already_held == Some(false)
        && live.idempotency_clear
        && welcome_role_health(trusted_guild_id, pending.role_id, live.context, live.roles)
            == ModuleHealthState::Ready
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};
    use tjarvis_discord::gateway::{Capability, SyncState};

    const JOIN: WelcomeTarget<'static> = WelcomeTarget {
        guild_id: "guild-A",
        member_id: "member-A",
        joined_at: UNIX_EPOCH,
        role_id: "welcome",
    };

    fn now() -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(30)
    }

    fn context() -> DispatchContext {
        DispatchContext {
            guild_id: Some(JOIN.guild_id.into()),
            capabilities: vec![Capability::DiscordRolesManage],
            shard_id: None,
            event_sequence: None,
        }
    }

    fn roles() -> WelcomeRoleEvidence<'static> {
        WelcomeRoleEvidence {
            guild_id: JOIN.guild_id,
            sync_state: SyncState::Healthy,
            guild_members_intent: Some(true),
            bot_position: Some(4),
            roles: &[(JOIN.role_id, Some(3))],
        }
    }

    fn fresh<'a>(
        context: &'a DispatchContext,
        roles: &'a WelcomeRoleEvidence<'a>,
    ) -> CurrentWelcome<'a> {
        CurrentWelcome {
            target: JOIN,
            as_of: now(),
            module_authorized: true,
            assignment_authorized: true,
            already_held: Some(false),
            idempotency_clear: true,
            context,
            roles,
        }
    }

    fn eligible(current: &[CurrentWelcome<'_>]) -> bool {
        is_retry_candidate(JOIN.guild_id, JOIN, now(), current)
    }

    #[test]
    fn a_departure_or_rejoin_stops_the_old_attempt() {
        let (ctx, evidence) = (context(), roles());
        let mut live = fresh(&ctx, &evidence);
        assert!(eligible(&[live]));
        assert!(!eligible(&[]));
        live.target.joined_at += Duration::from_secs(1);
        assert!(!eligible(&[live]));
        assert!(is_retry_candidate(
            JOIN.guild_id,
            live.target,
            now(),
            &[live]
        ));
    }

    #[test]
    fn a_completed_grant_stays_blocked_even_after_the_role_is_removed() {
        let (ctx, evidence) = (context(), roles());
        let mut live = fresh(&ctx, &evidence);
        assert!(eligible(&[live]));
        for held in [Some(true), None] {
            live.already_held = held;
            assert!(!eligible(&[live]));
        }
        live.already_held = Some(false);
        live.idempotency_clear = false;
        assert!(!eligible(&[live]));
    }

    #[test]
    fn changing_between_two_healthy_roles_cannot_redirect_a_pending_retry() {
        let ctx = context();
        let evidence = WelcomeRoleEvidence {
            roles: &[(JOIN.role_id, Some(3)), ("replacement", Some(2))],
            ..roles()
        };
        let mut live = fresh(&ctx, &evidence);
        assert!(eligible(&[live]));
        live.target.role_id = "replacement";
        assert!(!eligible(&[live]));
        assert!(is_retry_candidate(
            JOIN.guild_id,
            live.target,
            now(),
            &[live]
        ));
    }

    #[test]
    fn the_same_member_and_role_in_another_guild_cannot_rescue_a_retry() {
        let (ctx, evidence) = (context(), roles());
        let live = fresh(&ctx, &evidence);
        assert!(!is_retry_candidate("guild-B", JOIN, now(), &[live]));
        let mut foreign = live;
        foreign.target.guild_id = "guild-B";
        assert!(!eligible(&[foreign]));
        let mut other_ctx = context();
        other_ctx.guild_id = Some("guild-B".into());
        let mut other_roles = roles();
        other_roles.guild_id = "guild-B";
        assert!(!eligible(&[fresh(&other_ctx, &evidence)]));
        assert!(!eligible(&[fresh(&ctx, &other_roles)]));
        assert!(!eligible(&[fresh(&other_ctx, &other_roles)]));
    }

    #[test]
    fn the_live_setting_member_and_authority_must_still_match() {
        let (ctx, evidence) = (context(), roles());
        let live = fresh(&ctx, &evidence);
        let mut different = live;
        different.target.member_id = "member-a";
        let mut locked = live;
        locked.module_authorized = false;
        let mut revoked = live;
        revoked.assignment_authorized = false;
        assert!(!eligible(&[live, live]));
        for invalid in [different, locked, revoked] {
            assert!(!eligible(&[invalid]));
            assert!(!eligible(&[invalid, live]));
            assert!(!eligible(&[live, invalid]));
        }
    }

    #[test]
    fn the_retry_uses_current_bot_permissions_intent_sync_and_hierarchy() {
        let (mut ctx, mut evidence) = (context(), roles());
        assert!(eligible(&[fresh(&ctx, &evidence)]));
        ctx.capabilities = vec![Capability::Custom("discord.roles.manage".into())];
        assert!(!eligible(&[fresh(&ctx, &evidence)]));
        ctx = context();
        evidence.guild_members_intent = None;
        assert!(!eligible(&[fresh(&ctx, &evidence)]));
        evidence = roles();
        evidence.sync_state = SyncState::RequiresSync;
        assert!(!eligible(&[fresh(&ctx, &evidence)]));
        for bot_position in [None, Some(3), Some(2)] {
            evidence = roles();
            evidence.bot_position = bot_position;
            assert!(!eligible(&[fresh(&ctx, &evidence)]));
        }
    }

    #[test]
    fn stale_or_future_observations_and_malformed_targets_fail_closed() {
        let (ctx, evidence) = (context(), roles());
        let live = fresh(&ctx, &evidence);
        let tick = Duration::from_millis(1);
        for as_of in [now() - tick, now() + tick] {
            assert!(!eligible(&[CurrentWelcome { as_of, ..live }]));
        }
        let mut future = live;
        future.target.joined_at = now() + tick;
        assert!(!is_retry_candidate(
            JOIN.guild_id,
            future.target,
            now(),
            &[future]
        ));
        for bad in ["", " member", "a b", "m\0x", "*", "m:n", "<@123>", "x,y"] {
            let mut malformed = live;
            malformed.target.member_id = bad;
            assert!(!is_retry_candidate(
                JOIN.guild_id,
                malformed.target,
                now(),
                &[malformed]
            ));
        }
    }
}
