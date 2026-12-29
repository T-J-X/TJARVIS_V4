//! Offline projection of one member changing an existing scheduled RSVP.

use super::{
    rsvps::{preview_rsvps, RsvpCounts, RsvpRow, RsvpSnapshot},
    EventInstance,
};
use std::{fmt, time::SystemTime};

/// The platform supplies the authenticated member, trusted occurrence
/// and evaluation instant independently of the submitted answer.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Member<'a> {
    pub snapshot: RsvpSnapshot<'a>,
    pub user_id: &'a str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Answer<'a> {
    pub status: &'a str,
    pub source: &'a str,
}

impl Answer<'_> {
    pub(super) fn known(self) -> bool {
        matches!(self.status, "going" | "maybe" | "declined" | "waitlisted")
            && matches!(
                self.source,
                "dashboard" | "discord_button" | "slash_command"
            )
    }
}

/// The prior answer and its stored update instant identify the edit's
/// starting point. Neither supplies permission or chooses another member.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RsvpChange<'a> {
    pub expected: Answer<'a>,
    pub expected_updated_at: SystemTime,
    pub selected: Answer<'a>,
}

#[derive(Clone, Copy)]
pub struct ChangeAccess<'a> {
    pub member: Member<'a>,
    pub events_enabled: bool,
    pub entitled: bool,
    pub can_change_own: bool,
}

/// Independent, current approval for this exact transition and source.
/// The platform must resolve all applicable restrictions, including any
/// capacity or queue decision, before setting `response_authorized`.
#[derive(Clone, Copy)]
pub struct SignupEligibility<'a> {
    pub member: Member<'a>,
    pub change: RsvpChange<'a>,
    pub signups_open: bool,
    pub eligible: bool,
    pub response_authorized: bool,
}

/// Separately verified private review access for this same member.
#[derive(Clone, Copy)]
pub struct TotalsAccess<'a> {
    pub member: Member<'a>,
    pub authorized: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReadScope {
    Own,
    PrivateTotals,
}

/// Preserve the original instance, user and update time of every row.
#[derive(Clone, Copy)]
pub struct RecordedRsvp<'a> {
    pub row: RsvpRow<'a>,
    pub updated_at: SystemTime,
}

/// A coherent current read. Preserve the source's actual scope. Own contains
/// only the member's row. PrivateTotals covers the whole bounded roster.
pub struct RsvpRead<'a> {
    pub scope: ReadScope,
    pub snapshot: RsvpSnapshot<'a>,
    pub instance: EventInstance<'a>,
    pub responses: &'a [RecordedRsvp<'a>],
}

pub struct PrivateTotals {
    pub before: RsvpCounts,
    pub after: RsvpCounts,
}

/// Only the member's answers and, with separate access, aggregate totals.
/// No response, seat or queue position has been reserved.
pub struct ChangePreview<'a> {
    pub before: Answer<'a>,
    pub after: Answer<'a>,
    pub totals: Option<PrivateTotals>,
}

impl fmt::Debug for ChangePreview<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChangePreview([redacted])")
    }
}

pub(super) fn concrete(id: &str) -> bool {
    crate::valid_key_segment(id) && !id.contains(['*', '@', '<', '>', ','])
}

/// Use fresh platform decisions on every attempt. Missing or ambiguous
/// change access or eligibility must supply None. Omit review for a member
/// read. An explicit but invalid review request fails before any lookup.
/// Return None from the lookup on an incomplete or ambiguous read.
///
/// Even a repeat answer must match the current prior status, source and
/// update time. Selecting the same status preserves the original source.
pub fn preview_rsvp_change<'a, 'b>(
    trusted: Member<'_>,
    change: RsvpChange<'a>,
    access: Option<ChangeAccess<'_>>,
    eligibility: Option<SignupEligibility<'_>>,
    review: Option<TotalsAccess<'_>>,
    lookup: impl FnOnce(Member<'_>, ReadScope) -> Option<RsvpRead<'b>>,
) -> Option<ChangePreview<'a>> {
    let access = access?;
    let eligibility = eligibility?;
    let snapshot = trusted.snapshot;
    let ids = [
        snapshot.guild_id,
        snapshot.event_instance_id,
        trusted.user_id,
    ];
    if !ids.into_iter().all(concrete)
        || access.member != trusted
        || !access.events_enabled
        || !access.entitled
        || !access.can_change_own
        || eligibility.member != trusted
        || eligibility.change != change
        || !eligibility.signups_open
        || !eligibility.eligible
        || !eligibility.response_authorized
        || !change.expected.known()
        || !change.selected.known()
        || change.expected_updated_at > snapshot.as_of
    {
        return None;
    }
    let scope = match review {
        None => ReadScope::Own,
        Some(view) if view.member == trusted && view.authorized => ReadScope::PrivateTotals,
        Some(_) => return None,
    };
    let read = lookup(trusted, scope)?;
    if read.scope != scope
        || read.snapshot != snapshot
        || read.instance.guild_id != snapshot.guild_id
        || read.instance.id != snapshot.event_instance_id
        || read.instance.status != "scheduled"
        || (scope == ReadScope::Own && read.responses.len() != 1)
        || read
            .responses
            .iter()
            .any(|record| record.updated_at > snapshot.as_of || !concrete(record.row.user_id))
    {
        return None;
    }

    let index = read
        .responses
        .iter()
        .position(|record| record.row.user_id == trusted.user_id)?;
    let current = read.responses[index];
    if current.row.snapshot != snapshot
        || current.updated_at != change.expected_updated_at
        || current.row.status != change.expected.status
        || current.row.source != change.expected.source
    {
        return None;
    }
    let after = if change.selected.status == current.row.status {
        change.expected
    } else {
        change.selected
    };
    let totals = if scope == ReadScope::PrivateTotals {
        Some(compare_totals(read, index, after)?)
    } else {
        None
    };
    Some(ChangePreview {
        before: change.expected,
        after,
        totals,
    })
}

fn compare_totals<'a>(
    read: RsvpRead<'a>,
    index: usize,
    answer: Answer<'a>,
) -> Option<PrivateTotals> {
    let mut rows: Vec<_> = read.responses.iter().map(|record| record.row).collect();
    // Validate the entire original roster before projecting exactly one replacement.
    let before = preview_rsvps(read.snapshot, read.instance, Some(&rows))?;
    rows[index].status = answer.status;
    rows[index].source = answer.source;
    let after = preview_rsvps(read.snapshot, read.instance, Some(&rows))?;
    Some(PrivateTotals { before, after })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    #[test]
    fn own_answer_vocabulary_matches_the_private_counter() {
        let snapshot = RsvpSnapshot {
            guild_id: "guild",
            event_instance_id: "one",
            as_of: UNIX_EPOCH,
        };
        let instance = EventInstance {
            guild_id: "guild",
            id: "one",
            status: "scheduled",
        };
        for status in [
            "going",
            "maybe",
            "declined",
            "waitlisted",
            "Going",
            "unknown",
            "",
        ] {
            for source in [
                "dashboard",
                "slash_command",
                "discord_button",
                "gateway",
                "",
            ] {
                let row = RsvpRow {
                    snapshot,
                    user_id: "member",
                    status,
                    source,
                };
                assert_eq!(
                    Answer { status, source }.known(),
                    preview_rsvps(snapshot, instance, Some(&[row])).is_some(),
                );
            }
        }
    }
}
