//! Offline check for scheduled event links after a guild sync.

use crate::valid_key_segment;
use std::{collections::BTreeSet, time::SystemTime};

/// One local occurrence. Only a confirmed null link should be supplied as None.
#[derive(Clone, Copy)]
pub struct ScheduledEventLink<'a> {
    pub guild_id: &'a str,
    pub event_instance_id: &'a str,
    pub discord_scheduled_event_id: Option<&'a str>,
}

/// Preserve the source guild and read instant of each synced Discord event.
#[derive(Clone, Copy)]
pub struct SyncedScheduledEvent<'a> {
    pub guild_id: &'a str,
    pub as_of: SystemTime,
    pub discord_scheduled_event_id: &'a str,
}

/// A complete guild inventory must cover every configured link. A gateway
/// notification, pending refresh or visibility-limited read cannot supply it.
#[derive(Clone, Copy)]
pub struct ScheduledEventSync<'a> {
    pub guild_id: &'a str,
    pub as_of: SystemTime,
    pub current_and_complete: bool,
    pub events: &'a [SyncedScheduledEvent<'a>],
}

/// Supply the current, complete occurrence list in its original order after
/// verifying access. Resolve sync independently at the trusted instant.
/// Preserve duplicate rows on both sides so ambiguity can be detected.
///
/// Returns zero-based positions of missing links, or None if the check
/// cannot be trusted. Discard positions on any edit or refresh. A missing
/// link cannot establish cancellation or authorize a state change.
pub fn check_scheduled_events(
    trusted_guild_id: &str,
    as_of: SystemTime,
    links: &[ScheduledEventLink<'_>],
    sync: Option<ScheduledEventSync<'_>>,
) -> Option<Vec<usize>> {
    let sync = sync?;
    if !valid_key_segment(trusted_guild_id)
        || sync.guild_id != trusted_guild_id
        || sync.as_of != as_of
        || !sync.current_and_complete
    {
        return None;
    }

    let mut events = BTreeSet::new();
    for event in sync.events {
        if event.guild_id != trusted_guild_id
            || event.as_of != as_of
            || !valid_key_segment(event.discord_scheduled_event_id)
            || !events.insert(event.discord_scheduled_event_id)
        {
            return None;
        }
    }

    let mut instances = BTreeSet::new();
    let mut missing = Vec::new();
    for (position, link) in links.iter().enumerate() {
        if link.guild_id != trusted_guild_id
            || !valid_key_segment(link.event_instance_id)
            || !instances.insert(link.event_instance_id)
        {
            return None;
        }
        if let Some(id) = link.discord_scheduled_event_id {
            if !valid_key_segment(id) {
                return None;
            }
            if !events.contains(id) {
                missing.push(position);
            }
        }
    }
    Some(missing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const LINK: ScheduledEventLink<'static> = ScheduledEventLink {
        guild_id: "guild-A",
        event_instance_id: "instance-1",
        discord_scheduled_event_id: Some("event-A"),
    };
    const EVENT: SyncedScheduledEvent<'static> = SyncedScheduledEvent {
        guild_id: LINK.guild_id,
        as_of: UNIX_EPOCH,
        discord_scheduled_event_id: "event-A",
    };
    const SYNC: ScheduledEventSync<'static> = ScheduledEventSync {
        guild_id: LINK.guild_id,
        as_of: UNIX_EPOCH,
        current_and_complete: true,
        events: &[EVENT],
    };

    fn check(
        links: &[ScheduledEventLink<'_>],
        events: &[SyncedScheduledEvent<'_>],
    ) -> Option<Vec<usize>> {
        let sync = ScheduledEventSync { events, ..SYNC };
        check_scheduled_events(LINK.guild_id, UNIX_EPOCH, links, Some(sync))
    }

    #[test]
    fn preserves_positions_and_rechecks_shared_links_after_refresh() {
        let unlinked = ScheduledEventLink {
            event_instance_id: "instance-2",
            discord_scheduled_event_id: None,
            ..LINK
        };
        let other = ScheduledEventLink {
            event_instance_id: "instance-3",
            discord_scheduled_event_id: Some("event-a"),
            ..LINK
        };
        let shared = ScheduledEventLink {
            event_instance_id: "instance-4",
            ..LINK
        };
        let present = SyncedScheduledEvent {
            discord_scheduled_event_id: "event-a",
            ..EVENT
        };
        let links = [unlinked, LINK, other, shared];
        assert_eq!(check(&links, &[]), Some(vec![1, 2, 3]));
        assert_eq!(check(&links, &[present]), Some(vec![1, 3]));
        assert_eq!(check(&links, &[present, EVENT]), Some(vec![]));
        assert_eq!(check(&[unlinked], &[]), Some(vec![]));
        assert_eq!(check(&[], &[]), Some(vec![]));
    }

    #[test]
    fn an_incomplete_or_mismatched_read_cannot_establish_absence() {
        let now = UNIX_EPOCH + Duration::from_secs(1);
        let empty = ScheduledEventSync {
            as_of: now,
            events: &[],
            ..SYNC
        };
        let partial = ScheduledEventSync {
            current_and_complete: false,
            ..empty
        };
        let foreign = ScheduledEventSync {
            guild_id: "guild-B",
            ..empty
        };
        let stale = ScheduledEventSync {
            as_of: UNIX_EPOCH,
            ..empty
        };
        for sync in [None, Some(partial), Some(foreign), Some(stale)] {
            assert_eq!(
                check_scheduled_events(LINK.guild_id, now, &[LINK], sync),
                None
            );
        }
        let mixed = SyncedScheduledEvent {
            as_of: now,
            ..EVENT
        };
        let elsewhere = SyncedScheduledEvent {
            guild_id: "guild-B",
            ..EVENT
        };
        assert_eq!(check(&[LINK], &[mixed]), None);
        assert_eq!(check(&[LINK], &[elsewhere]), None);
    }

    #[test]
    fn ambiguity_or_a_foreign_occurrence_discards_prior_diagnostics() {
        let conflicting = ScheduledEventLink {
            discord_scheduled_event_id: None,
            ..LINK
        };
        let foreign = ScheduledEventLink {
            guild_id: "guild-B",
            event_instance_id: "instance-2",
            ..LINK
        };
        for extra in [LINK, conflicting, foreign] {
            assert_eq!(check(&[LINK, extra], &[]), None);
        }
        assert_eq!(check(&[LINK], &[EVENT, EVENT]), None);
    }

    #[test]
    fn invalid_identifiers_never_become_missing_links() {
        for bad in ["", "*", " a", "a:b", "a\0b", "a\u{a0}b"] {
            let sync = ScheduledEventSync {
                guild_id: bad,
                events: &[],
                ..SYNC
            };
            assert_eq!(
                check_scheduled_events(bad, UNIX_EPOCH, &[], Some(sync)),
                None
            );
            let instance = ScheduledEventLink {
                event_instance_id: bad,
                ..LINK
            };
            let link = ScheduledEventLink {
                discord_scheduled_event_id: Some(bad),
                ..LINK
            };
            let event = SyncedScheduledEvent {
                discord_scheduled_event_id: bad,
                ..EVENT
            };
            assert_eq!(check(&[instance], &[]), None);
            assert_eq!(check(&[link], &[]), None);
            assert_eq!(check(&[LINK], &[event]), None);
        }
    }
}
