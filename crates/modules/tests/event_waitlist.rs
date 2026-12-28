//! Synthetic complete reads after the caller has verified private access.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::events::{
    rsvps::{preview_rsvps, RsvpRow, RsvpSnapshot},
    waitlist::{preview_waitlist, WaitlistEntry, WaitlistSummary},
    EventInstance,
};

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

fn pair(snapshot: RsvpSnapshot<'static>) -> (RsvpRow<'static>, WaitlistEntry<'static>) {
    let row = RsvpRow {
        snapshot,
        user_id: "member",
        status: "waitlisted",
        source: "dashboard",
    };
    let entry = WaitlistEntry {
        snapshot,
        user_id: row.user_id,
        promoted_at: None,
    };
    (row, entry)
}

#[test]
fn a_matching_user_cannot_bridge_guilds_or_occurrences() {
    let (local, original) = pair(READ);
    for (guild_id, id) in [("guild-b", INSTANCE.id), (INSTANCE.guild_id, "second")] {
        let other = EventInstance {
            guild_id,
            id,
            ..INSTANCE
        };
        let snapshot = RsvpSnapshot {
            guild_id,
            event_instance_id: id,
            ..READ
        };
        let (row, mut entry) = pair(snapshot);
        entry.promoted_at = Some(UNIX_EPOCH);
        assert!(preview_waitlist(READ, INSTANCE, Some(&[row]), Some(&[original])).is_none());
        assert!(preview_waitlist(READ, INSTANCE, Some(&[local]), Some(&[entry])).is_none());
        assert!(preview_waitlist(READ, other, Some(&[row]), Some(&[entry])).is_none());
        assert!(preview_waitlist(READ, other, Some(&[]), Some(&[])).is_none());

        let independent = preview_waitlist(snapshot, other, Some(&[row]), Some(&[entry])).unwrap();
        assert!(independent.paired_promoted == 1);
    }
    let summary = preview_waitlist(READ, INSTANCE, Some(&[local]), Some(&[original])).unwrap();
    assert!(summary.paired_unpromoted == 1 && summary.paired_promoted == 0);
}

#[test]
fn matching_read_times_must_also_match_the_independent_review_instant() {
    let tick = Duration::from_micros(1);
    let trusted = RsvpSnapshot {
        as_of: UNIX_EPOCH + tick,
        ..READ
    };
    let (row, entry) = pair(trusted);
    for as_of in [trusted.as_of - tick, trusted.as_of + tick] {
        let (other_row, other_entry) = pair(RsvpSnapshot { as_of, ..trusted });
        assert!(preview_waitlist(trusted, INSTANCE, Some(&[other_row]), Some(&[entry])).is_none());
        assert!(preview_waitlist(trusted, INSTANCE, Some(&[row]), Some(&[other_entry])).is_none());
        assert!(
            preview_waitlist(trusted, INSTANCE, Some(&[other_row]), Some(&[other_entry])).is_none()
        );
    }

    assert!(preview_waitlist(trusted, INSTANCE, Some(&[row]), None).is_none());
    assert!(preview_waitlist(trusted, INSTANCE, None, Some(&[entry])).is_none());
    let empty = preview_waitlist(trusted, INSTANCE, Some(&[row]), Some(&[])).unwrap();
    assert!(empty.waitlisted_without_entry == 1);
    let complete = preview_waitlist(trusted, INSTANCE, Some(&[row]), Some(&[entry])).unwrap();
    assert!(complete.paired_unpromoted == 1);
}

#[test]
fn changing_the_waitlisted_user_breaks_a_match_even_when_both_totals_stay_constant() {
    let before = RsvpSnapshot {
        as_of: UNIX_EPOCH + Duration::from_secs(1),
        ..READ
    };
    let (row, mut record) = pair(before);
    record.promoted_at = Some(UNIX_EPOCH);
    let first = preview_waitlist(before, INSTANCE, Some(&[row]), Some(&[record])).unwrap();
    assert!(first.paired_promoted == 1);

    let snapshot = RsvpSnapshot {
        as_of: before.as_of + Duration::from_secs(1),
        ..before
    };
    let history = WaitlistEntry { snapshot, ..record };
    let going = RsvpRow {
        snapshot,
        status: "going",
        source: "discord_button",
        ..row
    };
    let waiting = RsvpRow {
        snapshot,
        user_id: "Member",
        ..row
    };
    let rows = [going, waiting];
    let totals = preview_rsvps(snapshot, INSTANCE, Some(&rows)).unwrap();
    assert!(totals.going == 1 && totals.waitlisted == 1);

    // The promotion time is unchanged. Its original read is stale.
    assert!(preview_waitlist(snapshot, INSTANCE, Some(&rows), Some(&[record])).is_none());
    let summary = preview_waitlist(snapshot, INSTANCE, Some(&rows), Some(&[history])).unwrap();
    assert_eq!(
        summary,
        WaitlistSummary {
            paired_unpromoted: 0,
            paired_promoted: 0,
            waitlisted_without_entry: 1,
            entries_without_waitlisted_response: 1,
        }
    );
    assert_eq!(format!("{summary:#?}"), "WaitlistSummary([redacted])");

    // A non-waitlisted answer still belongs to the complete RSVP read.
    let invalid = [
        waiting,
        RsvpRow {
            source: "unknown",
            ..going
        },
    ];
    assert!(preview_waitlist(snapshot, INSTANCE, Some(&invalid), Some(&[history])).is_none());
}
