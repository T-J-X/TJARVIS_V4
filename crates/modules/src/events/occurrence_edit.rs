//! Preview one exception to an existing UTC series. No stored changes or jobs.

use super::{
    conflicts::ScheduleRow,
    recurrence::{preview_series, Occurrence, SeriesDraft},
    EventInstance,
};
use std::{fmt, time::SystemTime};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EditAction {
    /// Supply the entire replacement. A known end must remain explicit.
    Move(Occurrence),
    Cancel,
}

/// Bind the request to a stored occurrence and the exact slot the editor saw.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct OccurrenceEdit<'a> {
    pub series_id: &'a str,
    pub event_instance_id: &'a str,
    pub original: Occurrence,
    pub action: EditAction,
}

/// Trusted editor context resolved separately from the requested change.
#[derive(Clone, Copy)]
pub struct Editor<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub as_of: SystemTime,
}

/// Independent platform decision for this editor, input and exact action.
/// Preserve all matches. Supply an empty slice for incomplete decisions.
#[derive(Clone, Copy)]
pub struct EditAccess<'a> {
    pub editor_user_id: &'a str,
    pub as_of: SystemTime,
    pub series: SeriesDraft<'a>,
    pub edit: OccurrenceEdit<'a>,
    pub events_enabled: bool,
    pub entitled: bool,
    pub can_view_series: bool,
    pub action_authorized: bool,
}

/// Preserve each observed identity, link, time and state from the source.
/// A detached instance has no series link and cannot supply the original.
#[derive(Clone, Copy)]
pub struct ScheduledOccurrence<'a> {
    pub series: ScheduleRow<'a>,
    pub series_status: &'a str,
    pub instance: EventInstance<'a>,
    pub instance_series_id: Option<&'a str>,
    pub instance_timezone: &'a str,
    pub instance_as_of: SystemTime,
    pub slot: Occurrence,
}

pub struct EditPreview {
    /// Position in the original visible expansion, valid only for this read.
    pub original_index: usize,
    /// Original series order. A move keeps its position even across another
    /// start. A cancellation omits that slot without extending COUNT.
    pub slots: Vec<Occurrence>,
}

impl fmt::Debug for EditPreview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EditPreview([redacted])")
    }
}

fn concrete(id: &str) -> bool {
    crate::valid_key_segment(id) && !id.contains(['*', '@', '<', '>', ','])
}

fn same_series(a: SeriesDraft<'_>, b: SeriesDraft<'_>) -> bool {
    a.guild_id == b.guild_id
        && a.timezone == b.timezone
        && a.start_at == b.start_at
        && a.end_at == b.end_at
        && a.recurrence_rule == b.recurrence_rule
}

/// Use a trusted guild, authenticated editor and current observation time.
/// Look up the complete current series and instance by their own IDs. Preserve
/// duplicate matches. Return no rows for uncertain reads or existing exceptions
/// that a plain rule expansion cannot represent.
///
/// None withholds the entire preview. Only the selected series participates.
/// Matching another start in that series would be ambiguous. Overlapping
/// intervals and other schedules are outside this check.
pub fn preview_occurrence_edit<'a>(
    editor: Editor<'_>,
    edit: OccurrenceEdit<'_>,
    decisions: &[EditAccess<'_>],
    lookup: impl FnOnce(&str, &str, &str) -> &'a [ScheduledOccurrence<'a>],
) -> Option<EditPreview> {
    let [access] = decisions else {
        return None;
    };
    let Editor {
        guild_id: trusted_guild_id,
        user_id: editor_user_id,
        as_of: now,
    } = editor;
    let ids = [
        trusted_guild_id,
        editor_user_id,
        edit.series_id,
        edit.event_instance_id,
    ];
    if !ids.into_iter().all(concrete)
        || access.series.guild_id != trusted_guild_id
        || access.editor_user_id != editor_user_id
        || access.as_of != now
        || access.edit != edit
        || !access.events_enabled
        || !access.entitled
        || !access.can_view_series
        || !access.action_authorized
    {
        return None;
    }

    let [row] = lookup(trusted_guild_id, edit.series_id, edit.event_instance_id) else {
        return None;
    };
    if row.series.schedule_id != edit.series_id
        || row.series.as_of != now
        || row.series_status != "active"
        || !same_series(row.series.draft, access.series)
        || row.instance.guild_id != trusted_guild_id
        || row.instance.id != edit.event_instance_id
        || row.instance.status != "scheduled"
        || row.instance_series_id != Some(edit.series_id)
        || row.instance_timezone != "UTC"
        || row.instance_as_of != now
        || row.slot != edit.original
    {
        return None;
    }

    let mut slots = preview_series(trusted_guild_id, row.series.draft, now)?;
    let original_index = slots.iter().position(|slot| *slot == edit.original)?;
    match edit.action {
        EditAction::Cancel => {
            slots.remove(original_index);
        }
        EditAction::Move(next) => {
            // Validate this one replacement with the planner's existing UTC
            // calendar and start window. Never expand from the moved anchor.
            let replacement = SeriesDraft {
                start_at: next.start_at,
                end_at: next.end_at,
                recurrence_rule: "FREQ=DAILY;COUNT=1",
                ..row.series.draft
            };
            if (edit.original.end_at.is_some() && next.end_at.is_none())
                || preview_series(trusted_guild_id, replacement, now)? != [next]
                || slots
                    .iter()
                    .enumerate()
                    .any(|(i, slot)| i != original_index && slot.start_at == next.start_at)
            {
                return None;
            }
            slots[original_index] = next;
        }
    }
    Some(EditPreview {
        original_index,
        slots,
    })
}
