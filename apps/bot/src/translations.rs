//! Offline comparison of two authorized event previews. No gateway or provider calls.
use std::time::SystemTime;
use tjarvis_core::CompiledRuntimeConfig;
use tjarvis_modules::translations::{
    channel_preview::{ChannelInventory, MeshRead},
    exclusions::MeshCheck,
    timestamps::{check_automatic_reset, ResetPreview},
    MeshTarget,
};

/// Independent, current checks for a particular occurrence notice and
/// destination. A compiled grant alone cannot authorize either view.
#[derive(Clone, Copy)]
pub struct EventMeshAccess<'a> {
    pub as_of: SystemTime,
    pub target: MeshTarget<'a>,
    pub author_id: &'a str,
    pub event_visible: bool,
    pub translation_authorized: bool,
    pub message_content_confirmed: bool,
}

/// Supply complete, current metadata for this edge, never the event text.
/// Refresh every read after a membership, schedule or channel change.
pub struct EventMeshRead<'a> {
    pub check: MeshCheck<'a>,
    pub mesh: Option<MeshRead<'a>>,
    pub channels: Option<ChannelInventory<'a>>,
}

/// Withhold the result on missing evidence, even when timestamps match.
/// The caller authenticates the independent guild, current worker version,
/// audience and eligibility decisions. A match confers no delivery rights.
/// Only the deferred lookup may read text from the current occurrence and
/// exact stored reminder. Return None for a cancelled or uncertain slot.
#[must_use]
pub fn check_compiled_event_times<'a>(
    plan: &CompiledRuntimeConfig,
    guild_id: &str,
    current_version: u64,
    now: SystemTime,
    decisions: &[EventMeshAccess<'_>],
    read: EventMeshRead<'_>,
    lookup: impl FnOnce(MeshTarget<'_>) -> Option<(ResetPreview<'a>, ResetPreview<'a>)>,
) -> bool {
    let [access] = decisions else { return false };
    if access.as_of != now
        || access.target.guild_id != guild_id
        || access.target != read.check.target
        || access.author_id != read.check.author_id
        || !access.event_visible
        || !access.translation_authorized
        || !access.message_content_confirmed
        || crate::events::current_events(plan, current_version, guild_id).is_none()
        || crate::compiled::active_entry(plan, "translations-and-language-mesh").is_none()
    {
        return false;
    }
    check_automatic_reset(guild_id, now, read.check, read.mesh, read.channels, lookup)
}
