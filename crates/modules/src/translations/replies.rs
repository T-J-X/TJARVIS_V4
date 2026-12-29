//! An offline check for one reply to an original in the same mesh channel.
//! No message body, author, provider, webhook or delivery instruction.

use super::{
    channel_preview::{map_preview, ChannelInventory, MeshRead},
    concrete_id,
    single_route::{RouteMapping, RouteSnapshot},
    MeshNode, MeshSkip, MeshTarget, MessageCreate, MessageMapping,
};
use std::{collections::BTreeMap, fmt, time::SystemTime};

/// A single coherent read of the selected mesh and the entire guild's
/// retained translation mappings. Replace it after any change.
pub struct MeshReplyRead<'a> {
    mesh_id: &'a str,
    as_of: SystemTime,
    nodes: &'a [MeshNode<'a>],
    mappings: RouteSnapshot<'a>,
    // (parent original, destination) -> (original channel, recorded copy)
    parents: BTreeMap<(&'a str, &'a str), (&'a str, &'a str)>,
}

impl fmt::Debug for MeshReplyRead<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MeshReplyRead([redacted])")
    }
}

impl<'a> MeshReplyRead<'a> {
    /// Include disabled nodes and current mappings from every route and mesh.
    /// The caller verifies retention and historical copy provenance before
    /// projecting rows. Withhold a missing, stale or incomplete read.
    pub fn new(
        trusted_guild_id: &'a str,
        mesh_id: &'a str,
        as_of: SystemTime,
        nodes: &'a [MeshNode<'a>],
        rows: &[RouteMapping<'a>],
    ) -> Result<Self, MeshSkip> {
        if !concrete_id(mesh_id) {
            return Err(MeshSkip::InvalidIdentifier);
        }
        // The shared index rejects duplicate addresses, chained copies and
        // mixed claims before we retain exact parent IDs for this mesh.
        let mappings = RouteSnapshot::new(trusted_guild_id, rows)?;
        let parents = rows
            .iter()
            .map(|row| row.mapping)
            .filter(|row| row.mesh_id == Some(mesh_id))
            .map(|row| {
                (
                    (row.source_message_id, row.target_channel_id),
                    (row.source_channel_id, row.target_message_id),
                )
            })
            .collect();
        Ok(Self {
            mesh_id,
            as_of,
            nodes,
            mappings,
            parents,
        })
    }
}

/// Independent caller evidence for this exact reply, reference and destination.
/// Confirm both originals and their relationship outside the planner. Supply
/// authorization only after verifying access, activation, permissions and
/// reply mirroring for this selection. Visibility alone cannot establish them.
#[derive(Clone, Copy)]
pub struct ReplyObservation<'a> {
    pub as_of: SystemTime,
    pub candidate: MeshTarget<'a>,
    pub parent: MessageCreate<'a>,
    pub origins_confirmed: bool,
    pub authorized: bool,
}

/// An opaque comparison result. Keep the private addressing metadata local.
#[derive(Clone, Copy)]
pub struct ReplyPreview<'a> {
    as_of: SystemTime,
    selected: MeshTarget<'a>,
    parent_id: &'a str,
    copy_id: &'a str,
}

impl fmt::Debug for ReplyPreview<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReplyPreview([redacted])")
    }
}

impl ReplyPreview<'_> {
    pub(super) fn bound_to(&self, as_of: SystemTime, selected: MeshTarget<'_>) -> bool {
        self.as_of == as_of && self.selected == selected
    }

    /// Compare an independently supplied address without exposing any IDs.
    #[must_use]
    pub fn matches(&self, selected: MeshTarget<'_>, parent_copy: MessageMapping<'_>) -> bool {
        selected == self.selected
            && parent_copy.guild_id == selected.guild_id
            && parent_copy.mesh_id == Some(selected.mesh_id)
            && parent_copy.source_channel_id == selected.source_channel_id
            && parent_copy.source_message_id == self.parent_id
            && parent_copy.target_channel_id == selected.target_channel_id
            && parent_copy.target_message_id == self.copy_id
    }
}

/// Recheck one exact destination against fresh nodes, visibility and loop
/// evidence. None always means no preview. Never choose a sibling copy or
/// fall back to posting an unthreaded message.
pub fn preview_mesh_reply<'a>(
    trusted_guild_id: &str,
    now: SystemTime,
    selected: MeshTarget<'a>,
    message_content_confirmed: bool,
    observations: Option<&[ReplyObservation<'a>]>,
    mesh: Option<&'a MeshReplyRead<'a>>,
    channels: Option<ChannelInventory<'_>>,
) -> Option<ReplyPreview<'a>> {
    let [evidence] = observations? else {
        return None;
    };
    let parent = evidence.parent;
    if !evidence.authorized
        || !evidence.origins_confirmed
        || evidence.as_of != now
        || evidence.candidate != selected
        || parent.guild_id != trusted_guild_id
        || parent.channel_id != selected.source_channel_id
        || !concrete_id(parent.message_id)
        || parent.message_id == selected.source_message_id
    {
        return None;
    }
    let mesh = mesh?;
    let reply = MessageCreate {
        guild_id: selected.guild_id,
        channel_id: selected.source_channel_id,
        message_id: selected.source_message_id,
    };
    let eligible = map_preview(
        trusted_guild_id,
        now,
        reply,
        message_content_confirmed,
        Some(MeshRead {
            mesh_id: mesh.mesh_id,
            as_of: mesh.as_of,
            nodes: mesh.nodes,
            mappings: &mesh.mappings,
        }),
        channels,
        |_, target| target == Some(selected),
    )
    .ok()?;
    if !eligible.contains(&true) {
        return None;
    }
    let &(channel, copy_id) = mesh
        .parents
        .get(&(parent.message_id, selected.target_channel_id))?;
    (channel == parent.channel_id).then_some(ReplyPreview {
        as_of: now,
        selected,
        parent_id: parent.message_id,
        copy_id,
    })
}
