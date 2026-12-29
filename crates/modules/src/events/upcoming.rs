//! Private selection of current scheduled starts for one digest preview.

use super::{
    recurrence::{anniversary, ordinal},
    EventInstance,
};
use std::{collections::BTreeSet, fmt, time::SystemTime};

/// One authenticated viewer and an explicit UTC interval [from, until).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct UpcomingWindow<'a> {
    pub guild_id: &'a str,
    pub viewer_user_id: &'a str,
    pub as_of: SystemTime,
    pub from: SystemTime,
    pub until: SystemTime,
}

/// Fresh platform decision independent of the per-occurrence checks.
#[derive(Clone, Copy)]
pub struct UpcomingAccess<'a> {
    pub window: UpcomingWindow<'a>,
    pub events_enabled: bool,
    pub paid_entitled: bool,
}

/// Include any private or restricted visibility checks for this viewer.
#[derive(Clone, Copy)]
pub struct OccurrenceView<'a> {
    pub window: UpcomingWindow<'a>,
    pub event_instance_id: &'a str,
    pub view_authorized: bool,
}

/// Minimal projection of a stored instance, including its current start
/// after any edit. Never reconstruct a missing row from the series rule.
#[derive(Clone, Copy)]
pub struct UpcomingRow<'a> {
    pub instance: EventInstance<'a>,
    pub as_of: SystemTime,
    pub start_at: SystemTime,
}

/// Positions refer only to the original explicit selection for this read.
#[derive(PartialEq, Eq)]
pub struct UpcomingStart {
    pub selection_index: usize,
    pub start_at: SystemTime,
}

pub struct UpcomingPreview {
    pub starts: Vec<UpcomingStart>,
}

impl fmt::Debug for UpcomingPreview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UpcomingPreview([redacted])")
    }
}

fn concrete(id: &str) -> bool {
    crate::valid_key_segment(id) && !id.contains(['*', '@', '<', '>', ','])
}

/// Supply a bounded, nonempty selection and every matching current decision.
/// All access checks precede the first detail read. Preserve duplicate matches
/// and return no rows for an incomplete read. Recheck everything on retry.
///
/// A valid preview can be empty. Only starts in both the requested interval
/// and the UTC planner's rolling window participate. Ties retain input order.
/// This preview grants no publication authority and schedules no deliveries.
pub fn preview_upcoming<'a>(
    trusted: UpcomingWindow<'_>,
    selected_ids: &[&str],
    access: &[UpcomingAccess<'_>],
    views: &[OccurrenceView<'_>],
    mut lookup: impl FnMut(&str, &str) -> &'a [UpcomingRow<'a>],
) -> Option<UpcomingPreview> {
    let [access] = access else { return None };
    if !concrete(trusted.guild_id)
        || !concrete(trusted.viewer_user_id)
        || trusted.from < trusted.as_of
        || trusted.until <= trusted.from
        || access.window != trusted
        || !access.events_enabled
        || !access.paid_entitled
        || selected_ids.is_empty()
        || selected_ids.len() != views.len()
    {
        return None;
    }
    // Resolve the same exclusive ceiling once for the whole preview. These
    // rows are already individual occurrences, including detached edits.
    let until = trusted.until.min(anniversary(trusted.as_of)?);
    ordinal(trusted.from)?;
    let mut pending = BTreeSet::new();
    for &id in selected_ids {
        if !concrete(id) || !pending.insert(id) {
            return None;
        }
    }
    for view in views {
        if view.window != trusted
            || !view.view_authorized
            || !pending.remove(view.event_instance_id)
        {
            return None;
        }
    }

    let mut starts = Vec::new();
    for (selection_index, &id) in selected_ids.iter().enumerate() {
        let [row] = lookup(trusted.guild_id, id) else {
            return None;
        };
        if row.as_of != trusted.as_of
            || row.instance.guild_id != trusted.guild_id
            || row.instance.id != id
        {
            return None;
        }
        ordinal(row.start_at)?;
        match row.instance.status {
            "scheduled" => {}
            "draft" | "live" | "cancelled" | "completed" => continue,
            _ => return None,
        }
        if row.start_at >= trusted.from && row.start_at < until {
            starts.push(UpcomingStart {
                selection_index,
                start_at: row.start_at,
            });
        }
    }
    starts.sort_by_key(|start| start.start_at);
    Some(UpcomingPreview { starts })
}
