//! Compare only the two synthetic reset views. Neither the planner nor
//! the result receives any translated text, and nothing is scheduled.

use super::{
    channel_preview::{map_preview, ChannelInventory, MeshRead},
    exclusions::{guard_mesh_target, Decision, MeshCheck},
    MeshTarget, MessageCreate,
};
use std::time::SystemTime;

/// One rendered event card and its separate reminder for one mesh edge.
/// Each plain preview field contains one full-date Discord timestamp.
/// Use the original event output as the trusted reference, never a clock
/// label, a translated value or an offset recalculated from the card.
#[derive(Clone, Copy)]
pub struct ResetPreview<'a> {
    pub as_of: SystemTime,
    pub target: MeshTarget<'a>,
    pub event_card: &'a str,
    pub reminder: &'a str,
}

// Match discordEventTimestamp's canonical whole seconds and years 1–9999.
// This template has plain labels only. Reject extra or malformed brackets,
// escaped tokens and code spans instead of trying to interpret Markdown.
fn full_date(field: &str) -> Option<i64> {
    let (before, tail) = field.split_once("<t:")?;
    let (digits, after) = tail.split_once(":F>")?;
    if [before, after]
        .iter()
        .any(|label| label.contains(['<', '>', '\\', '`']))
    {
        return None;
    }
    let seconds = digits.parse::<i64>().ok()?;
    ((-62_135_596_800..=253_402_300_799).contains(&seconds) && seconds.to_string() == digits)
        .then_some(seconds)
}

/// Confirm both modules' access, the original occurrence and its reminder,
/// and the message origin before supplying these views. Replace both after
/// an edit. The check neither grants access nor establishes delivery safety.
#[must_use]
pub fn preserves_reset_timestamps(
    trusted_guild_id: &str,
    now: SystemTime,
    message_content_confirmed: bool,
    original: ResetPreview<'_>,
    translated: ResetPreview<'_>,
    mesh: Option<MeshRead<'_>>,
    channels: Option<ChannelInventory<'_>>,
) -> bool {
    let target = original.target;
    if original.as_of != now || translated.as_of != now || translated.target != target {
        return false;
    }
    let source = MessageCreate {
        guild_id: target.guild_id,
        channel_id: target.source_channel_id,
        message_id: target.source_message_id,
    };
    let current = map_preview(
        trusted_guild_id,
        now,
        source,
        message_content_confirmed,
        mesh,
        channels,
        |_, candidate| candidate == Some(target),
    );
    if !current.is_ok_and(|matches| matches.contains(&true)) {
        return false;
    }
    same_instants(original, translated)
}

/// For an automatic mesh preview, check the original author, current roles
/// and both endpoints before reading either pair of plain text fields.
/// The caller must independently authorize both modules and the audience.
#[must_use]
pub fn check_automatic_reset<'a>(
    guild_id: &str,
    now: SystemTime,
    check: MeshCheck<'_>,
    mesh: Option<MeshRead<'_>>,
    channels: Option<ChannelInventory<'_>>,
    read: impl FnOnce(MeshTarget<'_>) -> Option<(ResetPreview<'a>, ResetPreview<'a>)>,
) -> bool {
    let mut matches = false;
    let decision = guard_mesh_target(guild_id, now, check, mesh, channels, |target| {
        if let Some((original, translated)) = read(target) {
            matches = original.as_of == now
                && translated.as_of == now
                && original.target == target
                && translated.target == target
                && same_instants(original, translated);
        }
    });
    decision == Decision::Clear && matches
}

fn same_instants(original: ResetPreview<'_>, translated: ResetPreview<'_>) -> bool {
    let (Some(start), Some(due)) = (full_date(original.event_card), full_date(original.reminder))
    else {
        return false;
    };
    // The reset example has a pre-event reminder. Preserve its own instant
    // even when the local wall clock repeats or skips an hour.
    due < start
        && full_date(translated.event_card) == Some(start)
        && full_date(translated.reminder) == Some(due)
}
