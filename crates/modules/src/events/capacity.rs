//! Private organizer comparison for one scheduled occurrence.

use super::{
    rsvp_change::Member,
    rsvps::{preview_rsvps, RsvpRow, RsvpSnapshot},
    EventInstance,
};
use std::{cmp::Ordering, fmt, time::SystemTime};

/// One complete platform decision for the authenticated editor at this
/// occurrence and instant. Never infer these checks from an RSVP or title.
#[derive(Clone, Copy)]
pub struct CapacityAccess<'a> {
    pub editor: Member<'a>,
    pub events_enabled: bool,
    pub paid_entitled: bool,
    pub organizer_authorized: bool,
    pub private_totals_authorized: bool,
}

#[derive(Clone, Copy)]
pub struct CapacityInstance<'a> {
    pub instance: EventInstance<'a>,
    pub as_of: SystemTime,
    /// None is a confirmed database null. Withhold the read if unknown.
    pub capacity: Option<i32>,
}

/// A complete bounded read. Preserve duplicates and each row's own scope.
/// The roster snapshot also identifies a confirmed empty response set.
pub struct CapacityRead<'a> {
    pub snapshot: RsvpSnapshot<'a>,
    pub instances: &'a [CapacityInstance<'a>],
    pub responses: &'a [RsvpRow<'a>],
}

/// Only recorded Going responses are compared. This cannot establish
/// attendance, available seats, signup eligibility or queue priority.
#[derive(PartialEq, Eq)]
pub enum CapacityPreview {
    Unset { going: usize },
    Below { going: usize, capacity: usize },
    Equal { going: usize, capacity: usize },
    Above { going: usize, capacity: usize },
}

impl fmt::Debug for CapacityPreview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CapacityPreview([redacted])")
    }
}

fn concrete(id: &str) -> bool {
    crate::valid_key_segment(id) && !id.contains(['*', '@', '<', '>', ','])
}

/// Resolve trusted identity, current scope and access independently on every
/// attempt. Return None from lookup for a partial or uncertain read.
pub fn preview_capacity<'a>(
    trusted: Member<'_>,
    decisions: &[CapacityAccess<'_>],
    lookup: impl FnOnce(Member<'_>) -> Option<CapacityRead<'a>>,
) -> Option<CapacityPreview> {
    let [access] = decisions else { return None };
    let scope = trusted.snapshot;
    if !concrete(trusted.user_id)
        || !concrete(scope.guild_id)
        || !concrete(scope.event_instance_id)
        || access.editor != trusted
        || !access.events_enabled
        || !access.paid_entitled
        || !access.organizer_authorized
        || !access.private_totals_authorized
    {
        return None;
    }

    let read = lookup(trusted)?;
    let [row] = read.instances else { return None };
    if read.snapshot != scope
        || row.as_of != scope.as_of
        || row.instance.status != "scheduled"
        || row.capacity.is_some_and(|limit| limit <= 0)
        || read.responses.iter().any(|r| !concrete(r.user_id))
    {
        return None;
    }
    let going = preview_rsvps(scope, row.instance, Some(read.responses))?.going;
    let Some(limit) = row.capacity else {
        return Some(CapacityPreview::Unset { going });
    };
    let capacity = usize::try_from(limit).ok()?;
    Some(match going.cmp(&capacity) {
        Ordering::Less => CapacityPreview::Below { going, capacity },
        Ordering::Equal => CapacityPreview::Equal { going, capacity },
        Ordering::Greater => CapacityPreview::Above { going, capacity },
    })
}
