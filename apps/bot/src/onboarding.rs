//! Offline channel diagnostics and welcome role checks for member events.

pub mod departure;
pub mod join;
pub mod messages;
pub mod retry;

use tjarvis_core::is_valid_runtime_guild_id;
use tjarvis_discord::gateway::{Capability, DispatchContext, ModuleHealthState, SyncState};

fn concrete(id: &str) -> bool {
    !id.is_empty()
        && !id.contains(['*', ':', '@', '<', '>', ','])
        && !id.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Current, upstream-verified evidence for one guild. Refresh after role changes.
/// The caller supplies only candidates eligible for manual assignment, excluding
/// managed roles and the default role. Preserve duplicate rows for this check.
pub struct WelcomeRoleEvidence<'a> {
    pub guild_id: &'a str,
    pub sync_state: SyncState,
    /// Confirmed GUILD_MEMBERS availability for the bot, independent of permissions.
    pub guild_members_intent: Option<bool>,
    /// Position of the bot's highest role in this guild.
    pub bot_position: Option<u32>,
    /// Synced role IDs paired with their positions in the same snapshot.
    pub roles: &'a [(&'a str, Option<u32>)],
}

/// Check an independently selected guild and role against its resolved context.
/// `Ready` only reports these diagnostics. It grants no authority to publish,
/// assign roles or send messages. Caller access and module gates remain separate.
#[must_use]
pub fn welcome_role_health(
    guild_id: &str,
    role_id: &str,
    context: &DispatchContext,
    evidence: &WelcomeRoleEvidence<'_>,
) -> ModuleHealthState {
    // The guild's own ID names Discord's default role, never a welcome target.
    if !is_valid_runtime_guild_id(guild_id)
        || !concrete(guild_id)
        || context.guild_id.as_deref() != Some(guild_id)
        || evidence.guild_id != guild_id
        || !concrete(role_id)
        || role_id == guild_id
    {
        return ModuleHealthState::BrokenReference;
    }
    if evidence.sync_state != SyncState::Healthy {
        return ModuleHealthState::SyncRequired;
    }

    let mut matches = evidence
        .roles
        .iter()
        .copied()
        .filter(|(id, _)| *id == role_id);
    let Some((_, position)) = matches.next() else {
        return ModuleHealthState::BrokenReference;
    };
    if matches.next().is_some() {
        return ModuleHealthState::BrokenReference;
    }
    if evidence.guild_members_intent != Some(true) {
        return ModuleHealthState::IntentRequired;
    }
    if !context
        .capabilities
        .contains(&Capability::DiscordRolesManage)
    {
        return ModuleHealthState::MissingPermission;
    }

    match (position, evidence.bot_position) {
        (Some(target), Some(bot)) if target < bot => ModuleHealthState::Ready,
        (Some(_), Some(_)) => ModuleHealthState::RoleHierarchyFailed,
        _ => ModuleHealthState::SyncRequired,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUILD: &str = "guild-A";
    const ROLE: &str = "role-B";

    fn context() -> DispatchContext {
        DispatchContext {
            guild_id: Some(GUILD.into()),
            capabilities: vec![Capability::DiscordRolesManage],
            shard_id: None,
            event_sequence: None,
        }
    }

    fn healthy<'a>() -> WelcomeRoleEvidence<'a> {
        WelcomeRoleEvidence {
            guild_id: GUILD,
            sync_state: SyncState::Healthy,
            guild_members_intent: Some(true),
            bot_position: Some(5),
            roles: &[("other", Some(7)), (ROLE, Some(4))],
        }
    }

    fn check(evidence: &WelcomeRoleEvidence<'_>) -> ModuleHealthState {
        welcome_role_health(GUILD, ROLE, &context(), evidence)
    }

    #[test]
    fn guild_must_match_the_caller_even_if_both_sources_agree() {
        let mut ctx = context();
        let mut evidence = healthy();
        for (context_guild, synced_guild) in [
            (None, GUILD),
            (Some("guild-a"), GUILD),
            (Some(GUILD), "guild-a"),
            (Some("guild-a"), "guild-a"),
        ] {
            ctx.guild_id = context_guild.map(str::to_owned);
            evidence.guild_id = synced_guild;
            assert_eq!(
                welcome_role_health(GUILD, ROLE, &ctx, &evidence),
                ModuleHealthState::BrokenReference
            );
        }
    }

    #[test]
    fn matching_malformed_ids_and_the_default_role_are_still_invalid() {
        let malformed = [
            "",
            " padded",
            "padded ",
            "x\ny",
            "x\0y",
            "*",
            "x*y",
            "x:y",
            "x y",
            "x\u{a0}y",
            "x,y",
            "@everyone",
            "<@&123>",
        ];
        for bad in malformed {
            let mut ctx = context();
            ctx.guild_id = Some(bad.into());
            let evidence = WelcomeRoleEvidence {
                guild_id: bad,
                ..healthy()
            };
            assert_eq!(
                welcome_role_health(bad, ROLE, &ctx, &evidence),
                ModuleHealthState::BrokenReference,
                "guild {bad:?}"
            );
        }
        for bad in malformed.into_iter().chain([GUILD]) {
            let roles = [(bad, Some(1))];
            let evidence = WelcomeRoleEvidence {
                roles: &roles,
                ..healthy()
            };
            assert_eq!(
                welcome_role_health(GUILD, bad, &context(), &evidence),
                ModuleHealthState::BrokenReference,
                "role {bad:?}"
            );
        }
    }

    #[test]
    fn a_single_exact_role_reference_is_required() {
        assert_eq!(check(&healthy()), ModuleHealthState::Ready);
        for roles in [
            &[][..],
            &[("role-b", Some(4))],
            &[(ROLE, Some(4)), (ROLE, Some(4))],
            &[(ROLE, Some(4)), ("other", Some(1)), (ROLE, None)],
            &[(ROLE, Some(7)), (ROLE, Some(4))],
        ] {
            let evidence = WelcomeRoleEvidence { roles, ..healthy() };
            assert_eq!(check(&evidence), ModuleHealthState::BrokenReference);
        }
    }

    #[test]
    fn healthy_sync_and_confirmed_member_intent_are_independent() {
        for sync_state in [
            SyncState::NeverSynced,
            SyncState::Running,
            SyncState::RequiresSync,
            SyncState::Failed,
        ] {
            let evidence = WelcomeRoleEvidence {
                sync_state,
                ..healthy()
            };
            assert_eq!(check(&evidence), ModuleHealthState::SyncRequired);
        }
        for guild_members_intent in [None, Some(false)] {
            let evidence = WelcomeRoleEvidence {
                guild_members_intent,
                ..healthy()
            };
            assert_eq!(check(&evidence), ModuleHealthState::IntentRequired);
        }
    }

    #[test]
    fn a_custom_key_cannot_stand_in_for_the_typed_role_capability() {
        let mut ctx = context();
        for capabilities in [
            vec![],
            vec![Capability::DiscordMessagesSend],
            vec![Capability::Custom("discord.roles.manage".into())],
        ] {
            ctx.capabilities = capabilities;
            assert_eq!(
                welcome_role_health(GUILD, ROLE, &ctx, &healthy()),
                ModuleHealthState::MissingPermission
            );
        }
    }

    #[test]
    fn hierarchy_is_rechecked_after_role_changes_and_requires_both_positions() {
        for (target, bot_position, expected) in [
            (Some(4), Some(5), ModuleHealthState::Ready),
            (Some(5), Some(5), ModuleHealthState::RoleHierarchyFailed),
            (Some(6), Some(5), ModuleHealthState::RoleHierarchyFailed),
            (None, Some(5), ModuleHealthState::SyncRequired),
            (Some(4), None, ModuleHealthState::SyncRequired),
            (None, None, ModuleHealthState::SyncRequired),
        ] {
            let roles = [(ROLE, target)];
            let evidence = WelcomeRoleEvidence {
                roles: &roles,
                bot_position,
                ..healthy()
            };
            assert_eq!(check(&evidence), expected);
        }
    }
}
