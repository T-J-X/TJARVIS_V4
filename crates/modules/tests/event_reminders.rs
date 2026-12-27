//! Sequential synthetic queue consumer. The in-memory ledger observes selected
//! keys only. No delivery, durable reservation or event.reminder_sent emission.
use std::collections::BTreeSet;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tjarvis_modules::events::{select_due_reminder, EventInstance, EventReminder};

const GUILD: &str = "guild-a";
const INSTANCE: EventInstance<'static> = EventInstance {
    guild_id: GUILD,
    id: "instance-a",
    status: "scheduled",
};
const JOB: EventReminder<'static> = EventReminder {
    event_instance_id: "instance-a",
    offset_minutes: 30,
    status: "scheduled",
    scheduled_at: UNIX_EPOCH,
    sent_at: None,
    idempotency_key: "event:reminder:instance-a:30",
};

#[derive(Debug, PartialEq, Eq)]
enum Attempt {
    Ineligible,
    Recorded,
    Replay,
}
use Attempt::*;

fn consume(
    ledger: &mut BTreeSet<String>,
    instance: EventInstance<'_>,
    reminder: EventReminder<'_>,
    now: SystemTime,
) -> Attempt {
    let Some(candidate) = select_due_reminder(GUILD, instance, reminder, now) else {
        return Ineligible;
    };
    if ledger.insert(candidate.idempotency_key().to_owned()) {
        Recorded
    } else {
        Replay
    }
}

#[test]
fn interrupted_second_offset_rechecks_current_rows_before_recording_another_key() {
    let mut ledger = BTreeSet::new();
    assert_eq!(consume(&mut ledger, INSTANCE, JOB, UNIX_EPOCH), Recorded);
    let due = UNIX_EPOCH + Duration::from_secs(20 * 60);
    let pending = EventReminder {
        offset_minutes: 10,
        scheduled_at: due,
        idempotency_key: "event:reminder:instance-a:10",
        ..JOB
    };
    // The second job was interrupted after selection, before recording its key.
    assert!(select_due_reminder(GUILD, INSTANCE, pending, due).is_some());
    let retry = due + Duration::from_secs(60);
    let cancelled = EventInstance {
        status: "cancelled",
        ..INSTANCE
    };
    let foreign = EventInstance {
        guild_id: "guild-b",
        ..INSTANCE
    };
    let unknown = EventReminder {
        status: "unrecognized",
        ..pending
    };
    for (instance, reminder) in [
        (foreign, pending),
        (INSTANCE, unknown),
        (cancelled, pending),
        (cancelled, JOB),
    ] {
        assert_eq!(consume(&mut ledger, instance, reminder, retry), Ineligible);
    }
    assert_eq!(ledger.len(), 1);
    assert!(ledger.contains(JOB.idempotency_key));
}

#[test]
fn postponed_job_waits_for_its_new_due_time_and_replays_share_only_its_key() {
    let mut ledger = BTreeSet::new();
    let due = UNIX_EPOCH + Duration::from_secs(600);
    let moved = EventReminder {
        scheduled_at: due,
        ..JOB
    };
    assert_eq!(
        consume(&mut ledger, INSTANCE, moved, UNIX_EPOCH),
        Ineligible
    );
    assert_eq!(consume(&mut ledger, INSTANCE, moved, due), Recorded);

    let later = due + Duration::from_secs(20 * 60);
    let shorter = EventReminder {
        offset_minutes: 10,
        scheduled_at: later,
        idempotency_key: "event:reminder:instance-a:10",
        ..JOB
    };
    let sibling = EventInstance {
        id: "instance-b",
        ..INSTANCE
    };
    let other = EventReminder {
        event_instance_id: "instance-b",
        scheduled_at: later,
        idempotency_key: "event:reminder:instance-b:30",
        ..JOB
    };
    for (instance, reminder, expected) in [
        (INSTANCE, shorter, Recorded),
        (sibling, other, Recorded),
        (INSTANCE, moved, Replay),
        (sibling, other, Replay),
        (INSTANCE, shorter, Replay),
    ] {
        assert_eq!(consume(&mut ledger, instance, reminder, later), expected);
    }
    assert_eq!(ledger.len(), 3);
    for reminder in [moved, shorter, other] {
        assert!(ledger.contains(reminder.idempotency_key));
    }
}
