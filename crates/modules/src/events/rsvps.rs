//! Private, offline signup counts for one event occurrence.

use super::EventInstance;
use std::{collections::HashSet, fmt, time::SystemTime};

/// Guild and occurrence at the instant covered by a complete read. The
/// instant identifies the read, independently of each RSVP's edit time.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RsvpSnapshot<'a> {
    pub guild_id: &'a str,
    pub event_instance_id: &'a str,
    pub as_of: SystemTime,
}

/// One current response. Preserve the row's event instance ID and resolve
/// its guild through that instance. Never stamp a requested guild on a row.
#[derive(Clone, Copy)]
pub struct RsvpRow<'a> {
    pub snapshot: RsvpSnapshot<'a>,
    pub user_id: &'a str,
    pub status: &'a str,
    pub source: &'a str,
}

/// Counts reflect recorded responses only. They cannot establish attendance,
/// remaining seats, waitlist order or eligibility for a role.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct RsvpCounts {
    pub going: usize,
    pub maybe: usize,
    pub declined: usize,
    pub waitlisted: usize,
}

impl fmt::Debug for RsvpCounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RsvpCounts([redacted])")
    }
}

fn concrete(id: &str) -> bool {
    id != "*" && crate::valid_key_segment(id)
}

/// The caller checks module access and private visibility before resolving
/// the current instance and its bounded set of responses at the trusted
/// instant. Pass None for any partial or uncertain read. Only a confirmed
/// empty read for this occurrence can supply an empty slice.
///
/// Re-evaluate the whole snapshot on each retry. The schema permits one
/// current response per user and occurrence. Duplicate rows invalidate
/// the result regardless of order or source. No identifiers leave this
/// function and the counts authorize no signup, promotion or publication.
pub fn preview_rsvps(
    trusted: RsvpSnapshot<'_>,
    instance: EventInstance<'_>,
    rows: Option<&[RsvpRow<'_>]>,
) -> Option<RsvpCounts> {
    let rows = rows?;
    if !concrete(trusted.guild_id)
        || !concrete(trusted.event_instance_id)
        || instance.guild_id != trusted.guild_id
        || instance.id != trusted.event_instance_id
        || !matches!(
            instance.status,
            "draft" | "scheduled" | "live" | "cancelled" | "completed"
        )
    {
        return None;
    }

    let mut users = HashSet::new();
    let mut counts = RsvpCounts::default();
    for row in rows {
        if row.snapshot != trusted
            || !concrete(row.user_id)
            || !matches!(row.source, "dashboard" | "discord_button" | "slash_command")
            || !users.insert(row.user_id)
        {
            return None;
        }
        // Each counter is bounded by the length of the input slice.
        match row.status {
            "going" => counts.going += 1,
            "maybe" => counts.maybe += 1,
            "declined" => counts.declined += 1,
            "waitlisted" => counts.waitlisted += 1,
            _ => return None,
        }
    }
    Some(counts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const TARGET: RsvpSnapshot<'static> = RsvpSnapshot {
        guild_id: "guild-A",
        event_instance_id: "instance-01",
        as_of: UNIX_EPOCH,
    };
    const INSTANCE: EventInstance<'static> = EventInstance {
        guild_id: TARGET.guild_id,
        id: TARGET.event_instance_id,
        status: "scheduled",
    };
    const FIRST: RsvpRow<'static> = RsvpRow {
        snapshot: TARGET,
        user_id: "member-A",
        status: "going",
        source: "dashboard",
    };

    fn preview(rows: &[RsvpRow<'_>]) -> Option<RsvpCounts> {
        preview_rsvps(TARGET, INSTANCE, Some(rows))
    }

    #[test]
    fn counts_every_response_once_without_conflating_waitlisted_and_going() {
        let mut rows = [
            FIRST,
            RsvpRow {
                user_id: "member-a",
                source: "discord_button",
                ..FIRST
            },
            RsvpRow {
                user_id: "member-B",
                status: "maybe",
                source: "slash_command",
                ..FIRST
            },
            RsvpRow {
                user_id: "member-C",
                status: "declined",
                ..FIRST
            },
            RsvpRow {
                user_id: "member-D",
                status: "waitlisted",
                ..FIRST
            },
        ];
        let expected = RsvpCounts {
            going: 2,
            maybe: 1,
            declined: 1,
            waitlisted: 1,
        };
        for _ in 0..rows.len() {
            assert_eq!(preview(&rows), Some(expected));
            rows.rotate_left(1);
        }
    }

    #[test]
    fn only_a_complete_read_of_the_requested_occurrence_can_report_zero() {
        assert_eq!(preview(&[]), Some(RsvpCounts::default()));
        assert_eq!(preview_rsvps(TARGET, INSTANCE, None), None);
        for instance in [
            EventInstance {
                guild_id: "guild-a",
                ..INSTANCE
            },
            EventInstance {
                id: "instance-1",
                ..INSTANCE
            },
            EventInstance {
                status: "Scheduled",
                ..INSTANCE
            },
        ] {
            assert_eq!(preview_rsvps(TARGET, instance, Some(&[])), None);
            assert_eq!(preview_rsvps(TARGET, instance, Some(&[FIRST])), None);
        }
    }

    #[test]
    fn a_single_mismatched_response_invalidates_the_whole_snapshot() {
        for snapshot in [
            RsvpSnapshot {
                guild_id: "guild-B",
                ..TARGET
            },
            RsvpSnapshot {
                event_instance_id: "instance-02",
                ..TARGET
            },
            RsvpSnapshot {
                as_of: UNIX_EPOCH + Duration::from_micros(1),
                ..TARGET
            },
        ] {
            let other = RsvpRow {
                snapshot,
                user_id: "member-B",
                ..FIRST
            };
            assert_eq!(preview(&[FIRST, other]), None);
            assert_eq!(preview(&[other, FIRST]), None);
        }
    }

    #[test]
    fn duplicates_fail_even_when_only_the_source_differs() {
        for duplicate in [
            FIRST,
            RsvpRow {
                source: "slash_command",
                ..FIRST
            },
            RsvpRow {
                status: "declined",
                ..FIRST
            },
        ] {
            assert_eq!(preview(&[FIRST, duplicate]), None);
            assert_eq!(preview(&[duplicate, FIRST]), None);
        }
    }

    #[test]
    fn a_fresh_read_replaces_a_prior_response_without_retaining_it() {
        let next = RsvpSnapshot {
            as_of: TARGET.as_of + Duration::from_secs(1),
            ..TARGET
        };
        let changed = RsvpRow {
            snapshot: next,
            status: "declined",
            ..FIRST
        };
        assert_eq!(preview(&[FIRST]).unwrap().going, 1);
        assert_eq!(preview_rsvps(next, INSTANCE, Some(&[FIRST])), None);
        assert_eq!(
            preview_rsvps(next, INSTANCE, Some(&[changed])),
            Some(RsvpCounts {
                declined: 1,
                ..RsvpCounts::default()
            })
        );
    }

    #[test]
    fn invalid_scope_and_user_ids_fail_even_when_keys_match() {
        for bad in ["", "*", " a", "a ", "a:b", "a b", "a\0", "x\u{a0}y"] {
            let invalid = RsvpRow {
                user_id: bad,
                ..FIRST
            };
            assert_eq!(preview(&[invalid]), None);
            for (guild_id, event_instance_id) in
                [(bad, TARGET.event_instance_id), (TARGET.guild_id, bad)]
            {
                let target = RsvpSnapshot {
                    guild_id,
                    event_instance_id,
                    ..TARGET
                };
                let instance = EventInstance {
                    guild_id,
                    id: event_instance_id,
                    ..INSTANCE
                };
                assert_eq!(preview_rsvps(target, instance, Some(&[])), None);
            }
        }
    }

    #[test]
    fn unknown_status_or_source_never_yields_partial_counts() {
        let second = RsvpRow {
            user_id: "member-B",
            ..FIRST
        };
        for status in ["", "Going", "maybe ", "attended", "waitlist"] {
            let row = RsvpRow { status, ..second };
            assert_eq!(preview(&[FIRST, row]), None);
        }
        for source in ["", "Dashboard", "slash_command ", "gateway", "calendar"] {
            let row = RsvpRow { source, ..second };
            assert_eq!(preview(&[FIRST, row]), None);
        }
    }
}
