//! Private checks for an already verified choice. No reaction subscription.

use std::time::SystemTime;
use tjarvis_core::{is_valid_runtime_guild_id, CompiledRuntimeConfig};
use tjarvis_discord::gateway::{Capability, DispatchContext};
use tjarvis_modules::management::{
    reaction_choice::{matches_reaction_choice, ChoiceAccess, ConfiguredChoice, ConfirmedChoice},
    ReactionRoleRead, ReactionRoleReview,
};

/// Already authorized observations. Preserve all matching rows, even
/// duplicates. Never use a member's submitted value to resolve the role.
pub struct ChoiceEvidence<'a> {
    pub configured: &'a [ConfiguredChoice<'a>],
    pub decisions: &'a [ChoiceAccess<'a>],
    pub references: &'a [ReactionRoleRead<'a>],
    pub confirmations: &'a [ConfirmedChoice<'a>],
}

/// The platform provides the current version, review, member and effective
/// bot capabilities independently. Refresh them all for each comparison.
/// The result cannot authorize assigning or removing the role.
#[must_use]
pub fn check_compiled_choice(
    plan: &CompiledRuntimeConfig,
    current_version: u64,
    context: &DispatchContext,
    review: ReactionRoleReview<'_>,
    authenticated_user_id: &str,
    now: SystemTime,
    evidence: ChoiceEvidence<'_>,
) -> bool {
    is_valid_runtime_guild_id(review.guild_id)
        && plan.guild_id == review.guild_id
        && context.guild_id.as_deref() == Some(review.guild_id)
        && plan.version == current_version
        && review.runtime_version == current_version
        && crate::compiled::active_entry(plan, "server-management-and-automation").is_some()
        && context
            .capabilities
            .contains(&Capability::DiscordRolesManage)
        && matches_reaction_choice(
            review,
            authenticated_user_id,
            now,
            evidence.configured,
            evidence.decisions,
            evidence.references,
            evidence.confirmations,
        )
}
