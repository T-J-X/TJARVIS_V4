//! Resolve one mesh plan against a current guild inventory for display.
//! The result contains no addresses, message content or provider decisions.
use super::{
    concrete_id, single_route::RouteSnapshot, MeshNode, MeshSkip, MeshTarget, MessageCreate,
};
use std::{collections::BTreeMap, time::SystemTime};

/// One coherent, complete read of the selected mesh and guild-wide copy
/// index, including disabled nodes and copies from non-mesh routes.
pub struct MeshRead<'a> {
    pub mesh_id: &'a str,
    pub as_of: SystemTime,
    pub nodes: &'a [MeshNode<'a>],
    pub mappings: &'a RouteSnapshot<'a>,
}

/// Bot visibility in the exact channel including overrides. Visibility
/// does not establish the right to send or to use a particular alias.
#[derive(Clone, Copy)]
pub struct ChannelRead<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub as_of: SystemTime,
    pub visible: Option<bool>,
}

/// Supply only a complete authoritative snapshot. Missing rows in a
/// partial read must not be interpreted as deleted channels.
pub struct ChannelInventory<'a> {
    pub guild_id: &'a str,
    pub as_of: SystemTime,
    pub channels: &'a [ChannelRead<'a>],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeState {
    Source,
    Candidate,
    AlreadyMapped,
    Disabled,
    Missing,
    NotVisible,
    VisibilityUnknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewIssue {
    RefreshMesh,
    RefreshChannels,
    Planning(MeshSkip),
}

/// Verify access to the selected guild and mesh, and check message origin
/// first. Pass None for an incomplete mesh, mapping or inventory
/// read. Match the output to the input node positions and discard both on
/// any change. Never replace a missing channel or treat a candidate as a
/// delivery instruction. Provider support, permission, usage and throttling
/// are independent checks.
///
/// The existing route-aware planner owns identity, source exclusion,
/// intent, duplicate and loop checks. For a valid plan its only omitted
/// enabled destinations are the copies already recorded for this message.
pub fn preview_mesh_channels(
    trusted_guild_id: &str,
    now: SystemTime,
    source: MessageCreate<'_>,
    message_content_confirmed: bool,
    mesh: Option<MeshRead<'_>>,
    inventory: Option<ChannelInventory<'_>>,
) -> Result<Vec<NodeState>, PreviewIssue> {
    map_preview(
        trusted_guild_id,
        now,
        source,
        message_content_confirmed,
        mesh,
        inventory,
        |state, _| state,
    )
}

// Only expose a planner target to other local checks after both the
// channel sync and the copy index have accepted that exact destination.
pub(super) fn map_preview<'a, T>(
    trusted_guild_id: &str,
    now: SystemTime,
    source: MessageCreate<'a>,
    message_content_confirmed: bool,
    mesh: Option<MeshRead<'a>>,
    inventory: Option<ChannelInventory<'_>>,
    describe: impl Fn(NodeState, Option<MeshTarget<'a>>) -> T,
) -> Result<Vec<T>, PreviewIssue> {
    use PreviewIssue::{Planning, RefreshChannels, RefreshMesh};
    if source.guild_id != trusted_guild_id {
        return Err(Planning(MeshSkip::ScopeMismatch));
    }
    if !message_content_confirmed {
        return Err(Planning(MeshSkip::MessageContentRequired));
    }
    let mesh = mesh.filter(|read| read.as_of == now).ok_or(RefreshMesh)?;
    // A hidden source must not reveal whether its message was a translated copy.
    let sync = inventory
        .filter(|read| read.guild_id == trusted_guild_id && read.as_of == now)
        .ok_or(RefreshChannels)?;
    let mut visibility = BTreeMap::new();
    for channel in sync.channels {
        if channel.guild_id != trusted_guild_id
            || channel.as_of != now
            || !concrete_id(channel.channel_id)
            || visibility
                .insert(channel.channel_id, channel.visible)
                .is_some()
        {
            return Err(RefreshChannels);
        }
    }
    if visibility.get(source.channel_id) != Some(&Some(true)) {
        return Err(Planning(MeshSkip::SourceUnavailable));
    }

    let targets = match mesh.mappings.plan_mesh_create(
        trusted_guild_id,
        mesh.mesh_id,
        message_content_confirmed,
        source,
        mesh.nodes,
    ) {
        Ok(targets) => targets,
        Err(MeshSkip::NoTargets) => Vec::new(),
        Err(reason) => return Err(Planning(reason)),
    };
    let destinations: BTreeMap<_, _> = targets
        .into_iter()
        .map(|target| (target.target_channel_id, target))
        .collect();

    Ok(mesh
        .nodes
        .iter()
        .map(|node| match visibility.get(node.channel_id) {
            None => describe(NodeState::Missing, None),
            Some(None) => describe(NodeState::VisibilityUnknown, None),
            Some(Some(false)) => describe(NodeState::NotVisible, None),
            _ if node.channel_id == source.channel_id => describe(NodeState::Source, None),
            _ if !node.enabled => describe(NodeState::Disabled, None),
            _ => match destinations.get(node.channel_id) {
                Some(target) => describe(NodeState::Candidate, Some(*target)),
                None => describe(NodeState::AlreadyMapped, None),
            },
        })
        .collect())
}
