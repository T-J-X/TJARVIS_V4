//! Synthetic, private counts for one occurrence. A due reminder supplies
//! neither review rights nor a complete RSVP read. No promotion or delivery.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tjarvis_modules::events::{
    rsvps::{preview_rsvps, RsvpCounts, RsvpRow, RsvpSnapshot},
    select_due_reminder, EventInstance, EventReminder,
};

const INSTANCE: EventInstance<'static> = EventInstance {
    guild_id: "a",
    id: "first",
    status: "scheduled",
};
const DUE: EventReminder<'static> = EventReminder {
    event_instance_id: INSTANCE.id,
    offset_minutes: 15,
    status: "scheduled",
    scheduled_at: UNIX_EPOCH,
    sent_at: None,
    idempotency_key: "event:reminder:first:15",
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Read {
    guild: &'static str,
    occurrence: &'static str,
    reviewer: &'static str,
    at: SystemTime,
}
const FIRST: Read = Read {
    guild: "a",
    occurrence: "first",
    reviewer: "viewer",
    at: UNIX_EPOCH,
};

impl Read {
    fn scope(self) -> RsvpSnapshot<'static> {
        RsvpSnapshot {
            guild_id: self.guild,
            event_instance_id: self.occurrence,
            as_of: self.at,
        }
    }

    fn row(
        self,
        user_id: &'static str,
        status: &'static str,
        source: &'static str,
    ) -> RsvpRow<'static> {
        RsvpRow {
            snapshot: self.scope(),
            user_id,
            status,
            source,
        }
    }

    // The test caller receives an independent decision for this exact read.
    fn authorized<'a>(
        self,
        decision: Option<(Read, bool)>,
        lookup: impl FnOnce(Read) -> (EventInstance<'static>, Option<&'a [RsvpRow<'static>]>),
    ) -> Option<RsvpCounts> {
        let concrete = |id: &str| {
            !id.is_empty()
                && id != "*"
                && !id
                    .chars()
                    .any(|c| c == ':' || c.is_control() || c.is_whitespace())
        };
        if ![self.guild, self.occurrence, self.reviewer]
            .into_iter()
            .all(concrete)
            || decision != Some((self, true))
        {
            return None;
        }
        let (instance, rows) = lookup(self);
        preview_rsvps(self.scope(), instance, rows)
    }
}

#[test]
fn a_positive_fixture_decision_still_requires_concrete_subjects() {
    for bad in ["", "*", "a:b", "a ", "a\n"] {
        for request in [
            Read {
                guild: bad,
                ..FIRST
            },
            Read {
                occurrence: bad,
                ..FIRST
            },
            Read {
                reviewer: bad,
                ..FIRST
            },
        ] {
            assert!(request
                .authorized(Some((request, true)), |_| {
                    panic!("invalid RSVP scope reached lookup")
                })
                .is_none());
        }
    }
}

#[test]
fn debug_output_does_not_disclose_private_totals() {
    let rows = [FIRST.row("member", "waitlisted", "dashboard")];
    let counts = FIRST
        .authorized(Some((FIRST, true)), |_| (INSTANCE, Some(&rows)))
        .unwrap();
    assert_eq!(counts.waitlisted, 1);
    assert_eq!(format!("{counts:?}"), "RsvpCounts([redacted])");
}

#[test]
fn a_due_reminder_never_unlocks_a_read_or_implies_zero_responses() {
    assert!(select_due_reminder(FIRST.guild, INSTANCE, DUE, FIRST.at).is_some());
    let denied = |decision| {
        let result = FIRST.authorized(decision, |_| panic!("unauthorized RSVP lookup"));
        assert!(result.is_none());
    };
    denied(None);
    denied(Some((FIRST, false)));
    for other in [
        Read {
            reviewer: "other",
            ..FIRST
        },
        Read {
            occurrence: "second",
            ..FIRST
        },
        Read {
            guild: "b",
            ..FIRST
        },
    ] {
        denied(Some((other, true)));
    }
    let allowed = Some((FIRST, true));
    assert!(FIRST.authorized(allowed, |_| (INSTANCE, None)).is_none());
    let zero = FIRST
        .authorized(allowed, |scope| {
            assert!(scope == FIRST);
            (INSTANCE, Some(&[]))
        })
        .unwrap();
    assert!([zero.going, zero.maybe, zero.declined, zero.waitlisted] == [0; 4]);
}

#[test]
fn a_retry_refetches_current_answers_without_merging_snapshots_or_sources() {
    let later = Read {
        at: UNIX_EPOCH + Duration::from_secs(1),
        ..FIRST
    };
    let stale = later.authorized(Some((FIRST, true)), |_| panic!("stale authorization"));
    assert!(stale.is_none());
    let before = [
        FIRST.row("one", "maybe", "dashboard"),
        FIRST.row("two", "waitlisted", "discord_button"),
    ];
    let first = FIRST
        .authorized(Some((FIRST, true)), |_| (INSTANCE, Some(&before)))
        .unwrap();
    assert!([first.going, first.maybe, first.declined, first.waitlisted] == [0, 1, 0, 1]);
    let current = [
        later.row("one", "going", "slash_command"),
        later.row("two", "declined", "dashboard"),
    ];
    // An authorized read of recorded responses can survive cancellation.
    // It cannot make the reminder eligible again.
    let cancelled = EventInstance {
        status: "cancelled",
        ..INSTANCE
    };
    let read = |rows: &[RsvpRow<'static>]| {
        later.authorized(Some((later, true)), |_| (cancelled, Some(rows)))
    };
    assert!(read(&before).is_none());
    assert!(read(&[current[0], before[1]]).is_none());
    let conflict = later.row("one", "maybe", "dashboard");
    for duplicate in [current[0], conflict] {
        assert!(read(&[current[0], current[1], duplicate]).is_none());
        assert!(read(&[duplicate, current[1], current[0]]).is_none());
    }
    let updated = read(&current).unwrap();
    assert!(
        [
            updated.going,
            updated.maybe,
            updated.declined,
            updated.waitlisted
        ] == [1, 0, 1, 0]
    );
    assert!(select_due_reminder(later.guild, cancelled, DUE, later.at).is_none());
}

#[test]
fn a_sibling_occurrence_or_foreign_tenant_cannot_supply_the_selected_counts() {
    for other in [
        Read {
            occurrence: "second",
            ..FIRST
        },
        Read {
            guild: "b",
            ..FIRST
        },
    ] {
        let instance = EventInstance {
            id: other.occurrence,
            guild_id: other.guild,
            ..INSTANCE
        };
        assert!(select_due_reminder(FIRST.guild, instance, DUE, FIRST.at).is_none());
        let other_rows = [other.row("one", "going", "dashboard")];
        let grant = Some((FIRST, true));
        assert!(FIRST
            .authorized(grant, |_| (instance, Some(&other_rows)))
            .is_none());
        assert!(FIRST
            .authorized(grant, |_| (INSTANCE, Some(&other_rows)))
            .is_none());
        let local = [FIRST.row("one", "going", "dashboard")];
        assert!(FIRST
            .authorized(grant, |_| (instance, Some(&local)))
            .is_none());
        let independent = other
            .authorized(Some((other, true)), |_| (instance, Some(&other_rows)))
            .unwrap();
        assert!(independent.going == 1);
    }
}
