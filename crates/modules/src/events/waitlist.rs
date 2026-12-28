//! Private comparison of waitlisted responses and waitlist records for one occurrence.

use super::{
    rsvps::{preview_rsvps, RsvpRow, RsvpSnapshot},
    EventInstance,
};
use std::{collections::HashMap, fmt, time::SystemTime};

/// Resolve each entry's guild through its own event instance. Only a
/// confirmed null promotion timestamp can supply `None` here.
#[derive(Clone, Copy)]
pub struct WaitlistEntry<'a> {
    pub snapshot: RsvpSnapshot<'a>,
    pub user_id: &'a str,
    /// A recorded promotion must have occurred by the snapshot instant.
    pub promoted_at: Option<SystemTime>,
}

/// Each user with a waitlisted response or a waitlist record contributes
/// once. Recorded promotions are historical evidence. These counts cannot
/// establish queue membership, priority, eligibility or available seats.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct WaitlistSummary {
    /// Waitlisted response paired with a record lacking a promotion timestamp.
    pub paired_unpromoted: usize,
    /// Waitlisted response paired with a record bearing a promotion timestamp.
    pub paired_promoted: usize,
    pub waitlisted_without_entry: usize,
    /// Includes missing responses and responses with any other known status.
    pub entries_without_waitlisted_response: usize,
}

impl fmt::Debug for WaitlistSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WaitlistSummary([redacted])")
    }
}

/// Check private access before reading either set. Supply complete, bounded
/// rows at one trusted instant, preserving duplicates. Pass `None` for any
/// uncertain or partial read. Refresh both sets together on every retry.
/// Unmatched records are observations, never instructions to change state.
pub fn preview_waitlist(
    trusted: RsvpSnapshot<'_>,
    instance: EventInstance<'_>,
    responses: Option<&[RsvpRow<'_>]>,
    entries: Option<&[WaitlistEntry<'_>]>,
) -> Option<WaitlistSummary> {
    let responses = responses?;
    let entries = entries?;
    preview_rsvps(trusted, instance, Some(responses))?;

    let mut unmatched = HashMap::new();
    for entry in entries {
        if entry.snapshot != trusted
            || !crate::valid_key_segment(entry.user_id)
            || entry.promoted_at.is_some_and(|at| at > trusted.as_of)
            || unmatched
                .insert(entry.user_id, entry.promoted_at.is_some())
                .is_some()
        {
            return None;
        }
    }

    let mut summary = WaitlistSummary::default();
    for row in responses.iter().filter(|row| row.status == "waitlisted") {
        match unmatched.remove(row.user_id) {
            Some(false) => summary.paired_unpromoted += 1,
            Some(true) => summary.paired_promoted += 1,
            None => summary.waitlisted_without_entry += 1,
        }
    }
    summary.entries_without_waitlisted_response = unmatched.len();
    Some(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const INSTANCE: EventInstance<'static> = EventInstance {
        guild_id: "guild-a",
        id: "first",
        status: "scheduled",
    };
    const READ: RsvpSnapshot<'static> = RsvpSnapshot {
        guild_id: INSTANCE.guild_id,
        event_instance_id: INSTANCE.id,
        as_of: UNIX_EPOCH,
    };
    const RSVP: RsvpRow<'static> = RsvpRow {
        snapshot: READ,
        user_id: "one",
        status: "waitlisted",
        source: "dashboard",
    };
    const ENTRY: WaitlistEntry<'static> = WaitlistEntry {
        snapshot: READ,
        user_id: RSVP.user_id,
        promoted_at: None,
    };

    #[test]
    fn a_promotion_cannot_postdate_the_read_even_for_an_unmatched_entry() {
        let tick = Duration::from_micros(1);
        let snapshot = RsvpSnapshot {
            as_of: UNIX_EPOCH + tick,
            ..READ
        };
        let responses = [RsvpRow { snapshot, ..RSVP }];
        for (user_id, paired) in [(RSVP.user_id, 1), ("other", 0)] {
            let compare = |at| {
                let entry = WaitlistEntry {
                    snapshot,
                    user_id,
                    promoted_at: Some(at),
                };
                preview_waitlist(snapshot, INSTANCE, Some(&responses), Some(&[entry]))
            };
            for at in [snapshot.as_of - tick, snapshot.as_of] {
                let result = compare(at).unwrap();
                assert_eq!(result.paired_promoted, paired);
                assert_eq!(result.entries_without_waitlisted_response, 1 - paired);
            }
            assert_eq!(compare(snapshot.as_of + tick), None);
        }
    }

    #[test]
    fn equal_totals_can_hide_different_people_and_historical_promotions() {
        let responses = [
            RSVP,
            RsvpRow {
                user_id: "two",
                ..RSVP
            },
            RsvpRow {
                user_id: "three",
                ..RSVP
            },
            RsvpRow {
                user_id: "four",
                status: "going",
                ..RSVP
            },
            RsvpRow {
                user_id: "five",
                ..RSVP
            },
        ];
        let entries = [
            WaitlistEntry {
                user_id: "four",
                promoted_at: Some(UNIX_EPOCH),
                ..ENTRY
            },
            ENTRY,
            WaitlistEntry {
                user_id: "two",
                promoted_at: Some(UNIX_EPOCH),
                ..ENTRY
            },
            WaitlistEntry {
                user_id: "five",
                ..ENTRY
            },
        ];
        let summary = preview_waitlist(READ, INSTANCE, Some(&responses), Some(&entries)).unwrap();
        assert_eq!(
            summary,
            WaitlistSummary {
                paired_unpromoted: 2,
                paired_promoted: 1,
                waitlisted_without_entry: 1,
                entries_without_waitlisted_response: 1,
            }
        );
        assert_eq!(format!("{summary:?}"), "WaitlistSummary([redacted])");
    }

    #[test]
    fn distinguishes_missing_reads_from_confirmed_empty_sets() {
        assert!(preview_waitlist(READ, INSTANCE, None, Some(&[])).is_none());
        assert!(preview_waitlist(READ, INSTANCE, Some(&[]), None).is_none());
        assert_eq!(
            preview_waitlist(READ, INSTANCE, Some(&[]), Some(&[])),
            Some(WaitlistSummary::default())
        );
        let summary = preview_waitlist(READ, INSTANCE, Some(&[]), Some(&[ENTRY])).unwrap();
        assert_eq!(summary.entries_without_waitlisted_response, 1);
    }

    #[test]
    fn any_foreign_or_out_of_sync_entry_withholds_the_whole_report() {
        for snapshot in [
            RsvpSnapshot {
                guild_id: "guild-b",
                ..READ
            },
            RsvpSnapshot {
                event_instance_id: "second",
                ..READ
            },
            RsvpSnapshot {
                as_of: READ.as_of + Duration::from_secs(1),
                ..READ
            },
        ] {
            let other = WaitlistEntry {
                snapshot,
                user_id: "other",
                ..ENTRY
            };
            assert!(
                preview_waitlist(READ, INSTANCE, Some(&[RSVP]), Some(&[ENTRY, other])).is_none()
            );
        }
    }

    #[test]
    fn invalid_and_duplicate_rows_cannot_disappear_during_matching() {
        let check = |rows: &[RsvpRow<'_>], entries: &[WaitlistEntry<'_>]| {
            preview_waitlist(READ, INSTANCE, Some(rows), Some(entries))
        };
        for user_id in ["", "*", "one ", "a:b", "bad\n"] {
            let bad = WaitlistEntry { user_id, ..ENTRY };
            assert!(check(&[RSVP], &[ENTRY, bad]).is_none());
        }
        for promoted_at in [None, Some(UNIX_EPOCH)] {
            let duplicate = WaitlistEntry {
                promoted_at,
                ..ENTRY
            };
            assert!(check(&[RSVP], &[ENTRY, duplicate]).is_none());
        }
        let unknown = RsvpRow {
            user_id: "other",
            status: "unknown",
            ..RSVP
        };
        assert!(check(&[RSVP, unknown], &[ENTRY]).is_none());
        assert!(check(&[RSVP, RSVP], &[ENTRY]).is_none());
    }
}
