//! Offline series, reminder, scheduled event link and private signup checks.

pub mod attendee_role;
pub mod capacity;
pub mod conflicts;
pub mod first_signup;
pub mod occurrence_edit;
pub mod recurrence;
pub mod references;
pub mod reminder_retry;
pub mod rsvp_change;
pub mod rsvps;
pub mod upcoming;
pub mod waitlist;

use std::{fmt, time::SystemTime};

/// Current event instance. The ID identifies one occurrence, independent of
/// its series or Discord scheduled event ID.
#[derive(Clone, Copy)]
pub struct EventInstance<'a> {
    pub guild_id: &'a str,
    pub id: &'a str,
    pub status: &'a str,
}

/// Current reminder row. The stored timestamp determines when it becomes due.
#[derive(Clone, Copy)]
pub struct EventReminder<'a> {
    pub event_instance_id: &'a str,
    pub offset_minutes: i32,
    pub status: &'a str,
    pub scheduled_at: SystemTime,
    pub sent_at: Option<SystemTime>,
    pub idempotency_key: &'a str,
}

/// A verified reminder key for further checks. No delivery has been reserved.
#[derive(PartialEq, Eq)]
pub struct ReminderCandidate<'a> {
    key: &'a str,
}

impl ReminderCandidate<'_> {
    /// The stored contract 04 key contains an identifier. Keep it out of logs.
    pub fn idempotency_key(&self) -> &str {
        self.key
    }
}

impl fmt::Debug for ReminderCandidate<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReminderCandidate([redacted])")
    }
}

/// Select a scheduled, unsent reminder at or after its stored due instant.
/// The offset only identifies the reminder. No calendar calculation or
/// late-delivery decision is made here.
///
/// Resolve both rows afresh for the independently trusted guild on every
/// attempt. A snapshot cannot detect a subsequent cancellation or reschedule.
/// The caller still needs to recheck current state, access, capabilities and
/// rate limits and atomically claim the key before any delivery. Selection
/// alone neither sends nor guarantees delivery.
/// For a channel reminder that must survive a retry, keep the original
/// [target and due instant](reminder_retry::check_reminder) as well.
pub fn select_due_reminder<'a>(
    trusted_guild_id: &str,
    instance: EventInstance<'_>,
    reminder: EventReminder<'a>,
    now: SystemTime,
) -> Option<ReminderCandidate<'a>> {
    if !crate::valid_key_segment(trusted_guild_id)
        || !crate::valid_key_segment(instance.id)
        || instance.guild_id != trusted_guild_id
        || reminder.event_instance_id != instance.id
        || instance.status != "scheduled"
        || reminder.status != "scheduled"
        || reminder.sent_at.is_some()
        || reminder.scheduled_at > now
    {
        return None;
    }

    let expected = format!("event:reminder:{}:{}", instance.id, reminder.offset_minutes);
    (reminder.idempotency_key == expected).then_some(ReminderCandidate {
        key: reminder.idempotency_key,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const GUILD: &str = "guild-A";
    const INSTANCE: EventInstance<'static> = EventInstance {
        guild_id: GUILD,
        id: "instance-01",
        status: "scheduled",
    };
    const REMINDER: EventReminder<'static> = EventReminder {
        event_instance_id: INSTANCE.id,
        offset_minutes: 15,
        status: "scheduled",
        scheduled_at: UNIX_EPOCH,
        sent_at: None,
        idempotency_key: "event:reminder:instance-01:15",
    };

    #[test]
    fn exact_due_instant_and_replay_preserve_the_stored_key() {
        let due = UNIX_EPOCH + Duration::from_secs(5);
        let reminder = EventReminder {
            scheduled_at: due,
            ..REMINDER
        };
        let tick = Duration::from_micros(1);
        assert!(select_due_reminder(GUILD, INSTANCE, reminder, due - tick).is_none());
        let candidate = select_due_reminder(GUILD, INSTANCE, reminder, due).unwrap();
        assert_eq!(candidate.idempotency_key(), REMINDER.idempotency_key);
        assert_eq!(
            select_due_reminder(GUILD, INSTANCE, reminder, due + tick),
            Some(candidate)
        );
    }

    #[test]
    fn rechecking_current_rows_suppresses_cancelled_rescheduled_and_sent_reminders() {
        let now = REMINDER.scheduled_at;
        assert!(select_due_reminder(GUILD, INSTANCE, REMINDER, now).is_some());
        let cancelled = EventInstance {
            status: "cancelled",
            ..INSTANCE
        };
        let rescheduled = EventReminder {
            scheduled_at: now + Duration::from_secs(60),
            ..REMINDER
        };
        let sent = EventReminder {
            sent_at: Some(now),
            ..REMINDER
        };
        let changed_offset = EventReminder {
            offset_minutes: 5,
            ..REMINDER
        };
        assert!(select_due_reminder(GUILD, cancelled, REMINDER, now).is_none());
        assert!(select_due_reminder(GUILD, INSTANCE, rescheduled, now).is_none());
        assert!(select_due_reminder(GUILD, INSTANCE, sent, now).is_none());
        assert!(select_due_reminder(GUILD, INSTANCE, changed_offset, now).is_none());
    }

    #[test]
    fn only_exact_scheduled_states_qualify_on_both_rows() {
        for status in [
            "draft",
            "live",
            "cancelled",
            "completed",
            "sent",
            "unknown",
            "Scheduled",
            "scheduled ",
            "",
        ] {
            let instance = EventInstance { status, ..INSTANCE };
            let reminder = EventReminder { status, ..REMINDER };
            assert!(select_due_reminder(GUILD, instance, REMINDER, UNIX_EPOCH).is_none());
            assert!(select_due_reminder(GUILD, INSTANCE, reminder, UNIX_EPOCH).is_none());
        }
    }

    #[test]
    fn a_matching_key_cannot_override_guild_or_occurrence_scope() {
        let other = EventInstance {
            id: "instance-1",
            ..INSTANCE
        };
        let stale = EventReminder {
            event_instance_id: other.id,
            ..REMINDER
        };
        assert!(select_due_reminder("guild-a", INSTANCE, REMINDER, UNIX_EPOCH).is_none());
        assert!(select_due_reminder(GUILD, other, REMINDER, UNIX_EPOCH).is_none());
        assert!(select_due_reminder(GUILD, INSTANCE, stale, UNIX_EPOCH).is_none());
    }

    #[test]
    fn malformed_identifiers_fail_even_when_the_rows_and_key_agree() {
        for bad in ["", " a", "a ", "a b", "a:b", "a\nb", "a\0b", "a\u{a0}b"] {
            let foreign = EventInstance {
                guild_id: bad,
                ..INSTANCE
            };
            assert!(select_due_reminder(bad, foreign, REMINDER, UNIX_EPOCH).is_none());

            let instance = EventInstance {
                id: bad,
                ..INSTANCE
            };
            let key = format!("event:reminder:{bad}:15");
            let reminder = EventReminder {
                event_instance_id: bad,
                idempotency_key: &key,
                ..REMINDER
            };
            assert!(select_due_reminder(GUILD, instance, reminder, UNIX_EPOCH).is_none());
        }
    }

    #[test]
    fn stored_key_must_match_the_current_instance_and_decimal_offset_exactly() {
        for idempotency_key in [
            "",
            "event:reminder:instance-1:15",
            "event:reminder:instance-01:16",
            "event:reminder:instance-01:015",
            "event:reminder:instance-01:+15",
            "event:reminder:instance-01:15 ",
            "event:reminder:instance-01:15:extra",
        ] {
            let reminder = EventReminder {
                idempotency_key,
                ..REMINDER
            };
            assert!(select_due_reminder(GUILD, INSTANCE, reminder, UNIX_EPOCH).is_none());
        }
    }

    #[test]
    fn offset_is_a_key_component_without_time_arithmetic() {
        for offset_minutes in [i32::MIN, -15, 0, i32::MAX] {
            let key = format!("event:reminder:instance-01:{offset_minutes}");
            let reminder = EventReminder {
                offset_minutes,
                idempotency_key: &key,
                ..REMINDER
            };
            let candidate = select_due_reminder(GUILD, INSTANCE, reminder, UNIX_EPOCH).unwrap();
            assert_eq!(candidate.idempotency_key(), key);
        }
    }

    #[test]
    fn candidate_debug_output_does_not_reveal_the_key() {
        let candidate = select_due_reminder(GUILD, INSTANCE, REMINDER, UNIX_EPOCH).unwrap();
        assert_eq!(format!("{candidate:?}"), "ReminderCandidate([redacted])");
        assert_eq!(format!("{candidate:#?}"), "ReminderCandidate([redacted])");
    }
}
