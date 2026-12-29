//! Check one explicit reminder channel before a possible platform claim.
//! No payload, calendar data, Discord requests or writes enter this module.

use super::{select_due_reminder, EventInstance, EventReminder, ReminderCandidate};
use std::{fmt, time::SystemTime};

/// The platform supplies a fresh decision for the exact channel. Pass
/// `None` when any evidence is missing, stale or ambiguous. The module
/// does not interpret pricing, Discord roles or rate-limit buckets.
#[derive(Clone, Copy)]
pub struct ReminderTarget<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub as_of: SystemTime,
    pub events_enabled: bool,
    pub entitled: bool,
    pub can_send: bool,
    /// Confirm both route and global clearance through the central layer.
    pub rate_limits_clear: bool,
}

/// One coherent read of a reminder joined to its occurrence. Preserve
/// actual row identifiers. A missing target has no implicit fallback.
#[derive(Clone, Copy)]
pub struct ReminderRow<'a> {
    pub as_of: SystemTime,
    pub instance: EventInstance<'a>,
    pub reminder: EventReminder<'a>,
    pub reminder_id: &'a str,
    pub target_channel_id: Option<&'a str>,
}

/// Keep this comparison in memory across a retry. Contract 04 identifies
/// the occurrence and offset, but its key cannot detect a reschedule, a
/// replacement row or a change of channel.
pub struct CheckedReminder<'a> {
    guild_id: &'a str,
    reminder_id: &'a str,
    channel_id: &'a str,
    due: SystemTime,
    checked_at: SystemTime,
    candidate: ReminderCandidate<'a>,
}

impl fmt::Debug for CheckedReminder<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CheckedReminder([redacted])")
    }
}

fn concrete(id: &str) -> bool {
    crate::valid_key_segment(id) && !id.contains(['*', '@', '<', '>', ','])
}

/// Check a trusted job identity against one current, explicit destination
/// before reading the reminder. Look up the complete set for this exact
/// (guild, reminder) pair, returning an empty slice for any uncertain read.
/// Only one row may match. Use the same trusted instant for both checks.
///
/// This comparison cannot establish payload equality, current ownership
/// of a delivery attempt or an atomic reservation. The platform must check
/// all three, plus access and rate limits, again at the point of use.
pub fn check_reminder<'a>(
    trusted_guild_id: &str,
    reminder_id: &str,
    now: SystemTime,
    target: Option<ReminderTarget<'_>>,
    lookup: impl FnOnce(&str, &str) -> &'a [ReminderRow<'a>],
) -> Option<CheckedReminder<'a>> {
    let target = target?;
    if !concrete(trusted_guild_id)
        || !concrete(reminder_id)
        || !concrete(target.channel_id)
        || target.guild_id != trusted_guild_id
        || target.as_of != now
        || !target.events_enabled
        || !target.entitled
        || !target.can_send
        || !target.rate_limits_clear
    {
        return None;
    }

    let [row] = lookup(trusted_guild_id, reminder_id) else {
        return None;
    };
    let channel_id = row.target_channel_id?;
    if row.as_of != now
        || row.reminder_id != reminder_id
        || channel_id != target.channel_id
        || !concrete(row.instance.id)
    {
        return None;
    }

    let candidate = select_due_reminder(trusted_guild_id, row.instance, row.reminder, now)?;
    Some(CheckedReminder {
        guild_id: row.instance.guild_id,
        reminder_id: row.reminder_id,
        channel_id,
        due: row.reminder.scheduled_at,
        checked_at: now,
        candidate,
    })
}

impl CheckedReminder<'_> {
    /// Original contract 04 key, for comparison only. Never log it.
    pub fn idempotency_key(&self) -> &str {
        self.candidate.idempotency_key()
    }

    /// A new eligible target or due instant needs its own evaluation. Do
    /// not follow it on behalf of the original attempt, even if both are due.
    #[must_use]
    pub fn eligible_for_retry<'a>(
        &self,
        trusted_guild_id: &str,
        now: SystemTime,
        target: Option<ReminderTarget<'_>>,
        lookup: impl FnOnce(&str, &str) -> &'a [ReminderRow<'a>],
    ) -> bool {
        if trusted_guild_id != self.guild_id
            || now < self.checked_at
            || target.map(|t| t.channel_id) != Some(self.channel_id)
        {
            return false;
        }
        check_reminder(trusted_guild_id, self.reminder_id, now, target, lookup)
            .is_some_and(|current| current.due == self.due && current.candidate == self.candidate)
    }
}
