//! Synthetic reminder attempts. Selection alone cannot claim a delivery.
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::events::{
    reminder_retry::{check_reminder, CheckedReminder, ReminderRow, ReminderTarget},
    EventInstance, EventReminder,
};

const GUILD: &str = "team-a";
const ID: &str = "reminder-id";
const KEY: &str = "event:reminder:workshop-1:15";
const INSTANCE: EventInstance<'static> = EventInstance {
    guild_id: GUILD,
    id: "workshop-1",
    status: "scheduled",
};
const DUE: EventReminder<'static> = EventReminder {
    event_instance_id: INSTANCE.id,
    offset_minutes: 15,
    status: "scheduled",
    scheduled_at: UNIX_EPOCH,
    sent_at: None,
    idempotency_key: KEY,
};
const CHANNEL: &str = "channel-a";
const ROW: ReminderRow<'static> = ReminderRow {
    as_of: UNIX_EPOCH,
    instance: INSTANCE,
    reminder: DUE,
    reminder_id: ID,
    target_channel_id: Some(CHANNEL),
};
const TARGET: ReminderTarget<'static> = ReminderTarget {
    guild_id: GUILD,
    channel_id: CHANNEL,
    as_of: UNIX_EPOCH,
    events_enabled: true,
    entitled: true,
    can_send: true,
    rate_limits_clear: true,
};
static INITIAL: [ReminderRow<'static>; 1] = [ROW];

fn first() -> CheckedReminder<'static> {
    check_reminder(GUILD, ID, UNIX_EPOCH, Some(TARGET), |guild, id| {
        assert_eq!((guild, id), (GUILD, ID));
        &INITIAL
    })
    .unwrap()
}

fn later() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(120)
}

#[test]
fn two_due_times_with_the_same_key_are_not_the_same_retry() {
    let original = first();
    assert_eq!(original.idempotency_key(), KEY);
    assert_eq!(format!("{original:?}"), "CheckedReminder([redacted])");
    let now = later();
    let target = Some(ReminderTarget {
        as_of: now,
        ..TARGET
    });
    let moved = [ReminderRow {
        as_of: now,
        reminder: EventReminder {
            scheduled_at: now,
            ..DUE
        },
        ..ROW
    }];
    let new = check_reminder(GUILD, ID, now, target, |_, _| &moved).unwrap();
    assert_eq!(new.idempotency_key(), original.idempotency_key());
    assert!(!original.eligible_for_retry(GUILD, now, target, |_, _| &moved));
    let unchanged = [ReminderRow { as_of: now, ..ROW }];
    // Stale evidence is invalid even when every stored value still agrees.
    assert!(!original.eligible_for_retry(GUILD, now, target, |_, _| &INITIAL));
    assert!(!original.eligible_for_retry(GUILD, now, Some(TARGET), |_, _| unreachable!()));
    assert!(!new.eligible_for_retry(GUILD, now, target, |_, _| &unchanged));
    assert!(
        original.eligible_for_retry(GUILD, now, target, |guild, id| {
            assert_eq!((guild, id), (GUILD, ID));
            &unchanged
        })
    );
    assert!(!new.eligible_for_retry(GUILD, UNIX_EPOCH, Some(TARGET), |_, _| unreachable!()));
}

#[test]
fn no_channel_substitution_even_when_both_targets_are_current_and_allowed() {
    let original = first();
    let next = ReminderTarget {
        channel_id: "other",
        ..TARGET
    };
    let changed = [ReminderRow {
        target_channel_id: Some(next.channel_id),
        ..ROW
    }];
    let rerouted = check_reminder(GUILD, ID, UNIX_EPOCH, Some(next), |_, _| &changed).unwrap();
    assert_eq!(rerouted.idempotency_key(), original.idempotency_key());
    assert!(!original.eligible_for_retry(GUILD, UNIX_EPOCH, Some(next), |_, _| unreachable!()));
    assert!(!original.eligible_for_retry(GUILD, UNIX_EPOCH, Some(TARGET), |_, _| &changed));
    assert!(!original.eligible_for_retry(
        "team-b",
        UNIX_EPOCH,
        Some(ReminderTarget {
            guild_id: "team-b",
            ..TARGET
        }),
        |_, _| unreachable!()
    ));
}

#[test]
fn missing_ambiguous_stale_replaced_and_foreign_rows_never_survive_a_retry() {
    let job = first();
    let retry = |rows: &[ReminderRow<'_>]| {
        job.eligible_for_retry(GUILD, UNIX_EPOCH, Some(TARGET), |_, _| rows)
    };
    assert!(!retry(&[]));
    assert!(!retry(&[ROW, ROW]));
    assert!(!retry(&[ReminderRow {
        target_channel_id: None,
        ..ROW
    }]));
    assert!(!retry(&[ReminderRow {
        as_of: later(),
        ..ROW
    }]));
    assert!(!retry(&[ReminderRow {
        reminder_id: "replacement",
        ..ROW
    }]));
    let foreign = ReminderRow {
        instance: EventInstance {
            guild_id: "team-b",
            ..INSTANCE
        },
        ..ROW
    };
    assert!(!retry(&[foreign]));
    assert!(!retry(&[ROW, foreign]));
    assert!(!retry(&[foreign, ROW]));
    assert!(retry(&INITIAL));
}

#[test]
fn fresh_read_must_still_be_the_exact_scheduled_unsent_occurrence_and_offset() {
    let job = first();
    let retry = |row| {
        let rows = [row];
        job.eligible_for_retry(GUILD, UNIX_EPOCH, Some(TARGET), |_, _| &rows)
    };
    for status in ["live", "cancelled", "completed", "draft", "unknown"] {
        assert!(!retry(ReminderRow {
            instance: EventInstance { status, ..INSTANCE },
            ..ROW
        }));
    }
    for reminder in [
        EventReminder {
            sent_at: Some(UNIX_EPOCH),
            ..DUE
        },
        EventReminder {
            status: "cancelled",
            ..DUE
        },
        EventReminder {
            scheduled_at: later(),
            ..DUE
        },
        EventReminder {
            offset_minutes: 5,
            idempotency_key: "event:reminder:workshop-1:5",
            ..DUE
        },
        EventReminder {
            idempotency_key: "forged",
            ..DUE
        },
    ] {
        assert!(!retry(ReminderRow { reminder, ..ROW }));
    }
    let sibling = EventInstance {
        id: "workshop-2",
        ..INSTANCE
    };
    assert!(!retry(ReminderRow {
        instance: sibling,
        reminder: EventReminder {
            event_instance_id: sibling.id,
            idempotency_key: "event:reminder:workshop-2:15",
            ..DUE
        },
        ..ROW
    }));
}

#[test]
fn invalid_target_and_missing_or_revoked_checks_stop_before_lookup() {
    let job = first();
    for target in [
        None,
        Some(ReminderTarget {
            as_of: later(),
            ..TARGET
        }),
        Some(ReminderTarget {
            guild_id: "team-b",
            ..TARGET
        }),
        Some(ReminderTarget {
            events_enabled: false,
            ..TARGET
        }),
        Some(ReminderTarget {
            entitled: false,
            ..TARGET
        }),
        Some(ReminderTarget {
            can_send: false,
            ..TARGET
        }),
        Some(ReminderTarget {
            rate_limits_clear: false,
            ..TARGET
        }),
    ] {
        assert!(check_reminder(GUILD, ID, UNIX_EPOCH, target, |_, _| unreachable!()).is_none());
        assert!(!job.eligible_for_retry(GUILD, UNIX_EPOCH, target, |_, _| unreachable!()));
    }
    for bad in [
        "",
        "*",
        "prefix*",
        "a:b",
        "two words",
        "<#channel>",
        "@everyone",
        "a,b",
        "a\nb",
    ] {
        for (guild, id, channel_id) in [(bad, ID, CHANNEL), (GUILD, bad, CHANNEL), (GUILD, ID, bad)]
        {
            let target = ReminderTarget {
                guild_id: guild,
                channel_id,
                ..TARGET
            };
            assert!(
                check_reminder(guild, id, UNIX_EPOCH, Some(target), |_, _| unreachable!())
                    .is_none()
            );
        }
    }
}
