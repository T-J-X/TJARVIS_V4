//! Check resolved opt-outs for one automatic mesh destination. No message
//! body, role inheritance, stored policy or delivery enters this check.

use super::{
    channel_preview::{map_preview, ChannelInventory, MeshRead},
    concrete_id, MeshTarget, MessageCreate,
};
use std::{collections::BTreeSet, time::SystemTime};

/// Keep the original scope of each independent read. Never relabel a result
/// for another author, event, destination or evaluation instant.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Scope<'a> {
    pub as_of: SystemTime,
    pub target: MeshTarget<'a>,
    pub author_id: &'a str,
}

#[derive(Clone, Copy)]
pub struct Authorization<'a> {
    pub scope: Scope<'a>,
    /// The caller independently confirms origin, identity, activation,
    /// entitlement and access to this exact selection.
    pub authorized: bool,
    pub message_content_confirmed: bool,
}

#[derive(Clone, Copy)]
pub struct AuthorRoles<'a> {
    pub scope: Scope<'a>,
    /// Complete independently verified membership for this author. An
    /// empty slice confirms there are no roles. Omit an incomplete read.
    pub role_ids: &'a [&'a str],
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Subject<'a> {
    Channel(&'a str),
    User(&'a str),
    Role(&'a str),
}

#[derive(Clone, Copy)]
pub struct OptOut<'a> {
    pub scope: Scope<'a>,
    pub subject: Subject<'a>,
    /// An externally resolved decision for this edge. False requires a
    /// confirmed absence of an applicable opt-out, never a failed lookup.
    pub opted_out: bool,
}

/// Supply the trusted original and author separately from the selected
/// candidate. Pass None for any partial or uncertain evidence set.
#[derive(Clone, Copy)]
pub struct MeshCheck<'a> {
    pub source: MessageCreate<'a>,
    pub author_id: &'a str,
    pub target: MeshTarget<'a>,
    pub authorizations: Option<&'a [Authorization<'a>]>,
    pub roles: Option<&'a [AuthorRoles<'a>]>,
    pub observations: Option<&'a [OptOut<'a>]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Withheld,
    Excluded,
    Clear,
}

fn exact(id: &str) -> bool {
    concrete_id(id) && !id.contains(['*', '@', '<', '>', ','])
}

/// Use fresh complete reads on every attempt. Require one decision for
/// the author, each current role and each channel endpoint. The caller
/// resolves applicability independently for this destination. A conflicting
/// or incomplete set withholds even the reason for exclusion.
///
/// Only a clear selection reaches the local continuation. Defer any content
/// access until then. This comparison never grants permission to send.
#[must_use]
pub fn guard_mesh_target<'a>(
    trusted_guild_id: &str,
    now: SystemTime,
    check: MeshCheck<'a>,
    mesh: Option<MeshRead<'_>>,
    channels: Option<ChannelInventory<'_>>,
    on_clear: impl FnOnce(MeshTarget<'a>),
) -> Decision {
    use Subject::{Channel, Role, User};
    let (Some([access]), Some([roles]), Some(observations)) =
        (check.authorizations, check.roles, check.observations)
    else {
        return Decision::Withheld;
    };
    let target = check.target;
    let scope = Scope {
        as_of: now,
        target,
        author_id: check.author_id,
    };
    if access.scope != scope
        || !access.authorized
        || roles.scope != scope
        || ![
            trusted_guild_id,
            check.author_id,
            target.mesh_id,
            target.source_message_id,
            target.source_channel_id,
            target.target_channel_id,
        ]
        .into_iter()
        .all(exact)
    {
        return Decision::Withheld;
    }
    let current = map_preview(
        trusted_guild_id,
        now,
        check.source,
        access.message_content_confirmed,
        mesh,
        channels,
        |_, candidate| candidate == Some(target),
    );
    if !current.is_ok_and(|matches| matches.contains(&true)) {
        return Decision::Withheld;
    }

    let mut required = BTreeSet::from([
        Channel(target.source_channel_id),
        Channel(target.target_channel_id),
        User(check.author_id),
    ]);
    for &id in roles.role_ids {
        if !exact(id) || !required.insert(Role(id)) {
            return Decision::Withheld;
        }
    }
    if observations.len() != required.len() {
        return Decision::Withheld;
    }
    let mut excluded = false;
    for row in observations {
        // Removing each required subject once rejects repeats, substitutions
        // and foreign rows in either order, including identical duplicates.
        if row.scope != scope || !required.remove(&row.subject) {
            return Decision::Withheld;
        }
        excluded |= row.opted_out;
    }
    if excluded {
        return Decision::Excluded;
    }
    on_clear(target);
    Decision::Clear
}
