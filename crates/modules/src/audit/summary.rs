//! Private, offline review of synthetic webhook alias audit metadata.
//! No actor, target, alias, message or free-form payload is needed.

use std::collections::HashMap;
use std::fmt;
use std::time::SystemTime;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AliasEvent<'a> {
    /// UUID bytes for the audit event itself. A nil ID cannot identify an event.
    pub event_id: [u8; 16],
    pub guild_id: &'a str,
    pub event_name: &'a str,
    pub severity: &'a str,
    pub sensitive: bool,
    pub created_at: SystemTime,
}

/// Confirm completeness only for the attached, caller-bounded snapshot of
/// all five alias actions in this guild and UTC interval [start, end).
#[derive(Clone, Copy)]
pub struct AliasBatch<'a> {
    pub guild_id: &'a str,
    pub start: SystemTime,
    pub end: SystemTime,
    pub complete: bool,
    pub rows: &'a [AliasEvent<'a>],
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct SeverityCounts {
    pub debug: usize,
    pub info: usize,
    pub warning: usize,
    pub error: usize,
    pub critical: usize,
}

impl fmt::Debug for SeverityCounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SeverityCounts([redacted])")
    }
}

fn alias_action(name: &str) -> bool {
    matches!(
        name,
        "webhook.alias_created"
            | "webhook.alias_updated"
            | "webhook.alias_deleted"
            | "webhook.alias_used"
            | "webhook.alias_failed"
    )
}

/// Count one exact contract 21 action. The caller checks access, chooses
/// the guild and time bounds independently and confirms complete coverage.
/// Missing or contradictory evidence yields no counts. Deduplication only
/// applies within this batch. Counts cannot authorize a read or delivery.
pub fn summarize_alias_events(
    trusted_guild_id: &str,
    start: SystemTime,
    end: SystemTime,
    selected_event_name: &str,
    batch: Option<AliasBatch<'_>>,
) -> Option<SeverityCounts> {
    let batch = batch?;
    if !batch.complete
        || !crate::valid_key_segment(trusted_guild_id)
        || batch.guild_id != trusted_guild_id
        || start >= end
        || batch.start != start
        || batch.end != end
        || !alias_action(selected_event_name)
    {
        return None;
    }

    let mut events = HashMap::new();
    for row in batch.rows {
        if row.sensitive
            || row.guild_id != trusted_guild_id
            || row.event_id == [0; 16]
            || !(start..end).contains(&row.created_at)
            || !alias_action(row.event_name)
        {
            return None;
        }
        if events
            .insert(row.event_id, row)
            .is_some_and(|old| old != row)
        {
            return None;
        }
    }

    let mut counts = SeverityCounts::default();
    for row in events.into_values() {
        // Even an unselected action must carry a valid schema severity.
        let bucket = match row.severity {
            "debug" => &mut counts.debug,
            "info" => &mut counts.info,
            "warning" => &mut counts.warning,
            "error" => &mut counts.error,
            "critical" => &mut counts.critical,
            _ => return None,
        };
        if row.event_name == selected_event_name {
            *bucket += 1;
        }
    }
    Some(counts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const GUILD: &str = "guild-a";
    const FAILED: &str = "webhook.alias_failed";
    const SECOND: Duration = Duration::from_secs(1);
    const EVENT: AliasEvent<'static> = AliasEvent {
        event_id: [1; 16],
        guild_id: GUILD,
        event_name: FAILED,
        severity: "error",
        sensitive: false,
        created_at: UNIX_EPOCH,
    };

    fn batch<'a>(rows: &'a [AliasEvent<'a>]) -> AliasBatch<'a> {
        AliasBatch {
            guild_id: GUILD,
            start: UNIX_EPOCH,
            end: UNIX_EPOCH + SECOND * 2,
            complete: true,
            rows,
        }
    }

    fn review(rows: &[AliasEvent<'_>]) -> Option<SeverityCounts> {
        let b = batch(rows);
        summarize_alias_events(GUILD, b.start, b.end, FAILED, Some(b))
    }

    #[test]
    fn only_a_complete_matching_window_can_report_zero() {
        let b = batch(&[]);
        let check = |snapshot| summarize_alias_events(GUILD, b.start, b.end, FAILED, snapshot);
        assert_eq!(check(Some(b)), Some(SeverityCounts::default()));
        assert_eq!(check(None), None);
        let reject = |change: fn(&mut AliasBatch<'static>)| {
            let mut invalid = b;
            change(&mut invalid);
            assert_eq!(check(Some(invalid)), None);
        };
        reject(|snapshot| snapshot.complete = false);
        reject(|snapshot| snapshot.guild_id = "guild-b");
        reject(|snapshot| snapshot.start += SECOND);
        reject(|snapshot| snapshot.end += SECOND);
    }

    #[test]
    fn matching_invalid_scopes_and_unknown_selections_are_unavailable() {
        let b = batch(&[]);
        assert_eq!(
            summarize_alias_events(GUILD, b.start, b.end, "webhook", Some(b)),
            None
        );
        for guild_id in ["", "*", "guild-a "] {
            let invalid = AliasBatch { guild_id, ..b };
            assert_eq!(
                summarize_alias_events(guild_id, b.start, b.end, FAILED, Some(invalid)),
                None
            );
        }
        for end in [b.start, b.start - SECOND] {
            let invalid = AliasBatch { end, ..b };
            assert_eq!(
                summarize_alias_events(GUILD, b.start, end, FAILED, Some(invalid)),
                None
            );
        }
    }

    #[test]
    fn identical_repeats_count_once_and_conflicts_invalidate_the_batch() {
        let second = AliasEvent {
            event_id: [2; 16],
            ..EVENT
        };
        let expected = SeverityCounts {
            error: 2,
            ..SeverityCounts::default()
        };
        assert_eq!(review(&[EVENT, second, EVENT]), Some(expected));
        let reject = |change: fn(&mut AliasEvent<'static>)| {
            let mut conflict = EVENT;
            change(&mut conflict);
            assert_eq!(review(&[EVENT, conflict]), None);
            assert_eq!(review(&[conflict, EVENT]), None);
        };
        reject(|row| row.severity = "critical");
        reject(|row| row.event_name = "webhook.alias_used");
        reject(|row| row.created_at += SECOND);
    }

    #[test]
    fn invalid_unselected_rows_cannot_be_filtered_away() {
        let other = AliasEvent {
            event_id: [2; 16],
            event_name: "webhook.alias_used",
            ..EVENT
        };
        assert_eq!(review(&[other]), Some(SeverityCounts::default()));
        let reject = |change: fn(&mut AliasEvent<'static>)| {
            let mut invalid = other;
            change(&mut invalid);
            assert_eq!(review(&[EVENT, invalid]), None);
        };
        reject(|row| row.sensitive = true);
        reject(|row| row.guild_id = "guild-b");
        reject(|row| row.event_id = [0; 16]);
        reject(|row| row.severity = "warn");
        reject(|row| row.event_name = "webhook.alias_used ");
        reject(|row| row.created_at -= SECOND);
        reject(|row| row.created_at = batch(&[]).end);
    }
}
