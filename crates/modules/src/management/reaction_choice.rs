//! Offline comparison of one confirmed member choice with a configured reaction role.
//! Only opaque references and pre-resolved decisions enter this check.

use super::{
    concrete, recheck_reaction_roles, ReactionRoleHealth, ReactionRoleRead, ReactionRoleRef,
    ReactionRoleReview,
};
use std::time::SystemTime;

/// The platform resolves the panel and role from the active configuration.
/// Preserve the choice's original position in the complete ordered review.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ConfiguredChoice<'a> {
    pub review: ReactionRoleReview<'a>,
    pub reference_index: usize,
    pub reference: ReactionRoleRef<'a>,
    pub panel_id: &'a str,
    pub message_id: &'a str,
    /// A canonical opaque key supplied by the platform. Never infer one from
    /// an emoji name, display text or a gateway payload here.
    pub emoji_key: &'a str,
}

/// The platform independently resolves access to this exact choice for
/// the authenticated member at the trusted evaluation instant.
#[derive(Clone, Copy)]
pub struct ChoiceAccess<'a> {
    pub choice: ConfiguredChoice<'a>,
    pub user_id: &'a str,
    pub as_of: SystemTime,
    pub module_enabled: bool,
    pub entitled: bool,
    pub member_authorized: bool,
}

/// A separate, current confirmation of the member's selection. Preserve
/// the original panel binding, including the role it referred to then.
/// The member cannot supply or override the role.
#[derive(Clone, Copy)]
pub struct ConfirmedChoice<'a> {
    pub choice: ConfiguredChoice<'a>,
    pub user_id: &'a str,
    pub as_of: SystemTime,
    pub confirmed: bool,
}

/// Compare one independently selected member and review with all candidate
/// rows for this choice. Supply an empty slice for incomplete evidence.
/// Recheck on every retry, with a fresh review attempt. No message content,
/// reaction list or membership record is needed. A match grants no authority
/// to assign or remove a role and provides no replay protection.
#[must_use]
pub fn matches_reaction_choice(
    expected: ReactionRoleReview<'_>,
    authenticated_user_id: &str,
    now: SystemTime,
    configured: &[ConfiguredChoice<'_>],
    access: &[ChoiceAccess<'_>],
    reads: &[ReactionRoleRead<'_>],
    confirmations: &[ConfirmedChoice<'_>],
) -> bool {
    let ([choice], [decision]) = (configured, access) else {
        return false;
    };
    if !decision.module_enabled
        || !decision.entitled
        || !decision.member_authorized
        || decision.as_of != now
        || decision.user_id != authenticated_user_id
        || decision.choice != *choice
        || choice.review != expected
        // An active version must be representable by the worker.
        || i64::try_from(expected.runtime_version).is_err()
        || expected.references.get(choice.reference_index) != Some(&choice.reference)
        || ![
            authenticated_user_id,
            expected.guild_id,
            choice.reference.channel_id,
            choice.reference.role_id,
            choice.panel_id,
            choice.message_id,
            choice.emoji_key,
        ]
        .into_iter()
        .all(|id| concrete(id) && !id.contains(['*', '@', '<', '>', ',']))
        || recheck_reaction_roles(expected, reads) != ReactionRoleHealth::ReferencesClear
    {
        return false;
    }

    let [confirmation] = confirmations else {
        return false;
    };
    confirmation.confirmed
        && confirmation.as_of == now
        && confirmation.user_id == authenticated_user_id
        && confirmation.choice == *choice
}
