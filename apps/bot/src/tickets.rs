//! Offline checks for posted panel buttons and recorded ticket destinations.

pub mod button;

use std::collections::{BTreeMap, BTreeSet};
use std::time::SystemTime;
use tjarvis_core::is_valid_runtime_guild_id;
use tjarvis_discord::gateway::{ModuleHealthState, SyncState};

/// Read both references from the same ticket. Only a confirmed null
/// category_id can omit the category check.
#[derive(Clone, Copy)]
pub struct TicketReference<'a> {
    pub guild_id: &'a str,
    pub ticket_id: &'a str,
    pub channel_id: &'a str,
    pub category_id: Option<&'a str>,
    pub as_of: SystemTime,
}

/// Effective bot visibility, including overrides, for this exact target.
/// Unknown kind or visibility cannot establish readiness.
#[derive(Clone, Copy)]
pub struct ChannelCheck<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub as_of: SystemTime,
    pub is_category: Option<bool>,
    pub accessible: Option<bool>,
}

/// Set complete only when the inventory can establish absence for every
/// supplied reference, including any ticket threads. A visibility-filtered
/// list or an incremental change alone cannot establish deletion.
pub struct ChannelSnapshot<'a> {
    pub guild_id: &'a str,
    pub as_of: SystemTime,
    pub sync_state: SyncState,
    pub complete: bool,
    pub channels: &'a [ChannelCheck<'a>],
}

#[derive(Debug, PartialEq, Eq)]
pub struct TicketHealth {
    pub channel: ModuleHealthState,
    pub category: Option<ModuleHealthState>,
}

fn concrete(id: &str) -> bool {
    !id.is_empty()
        && !id.contains(['*', ':', '@', '<', '>', ','])
        && !id.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Call after platform access checks with current, authorized ticket metadata.
/// Results follow ticket order and expire on any edit or refresh. None rejects
/// an unverified binding. A pending or incomplete sync requires a fresh read.
/// Ready checks only existence, category kind and supplied visibility. It
/// establishes neither parentage nor permission to read or send messages.
pub fn ticket_channel_health(
    trusted_guild_id: &str,
    now: SystemTime,
    tickets: &[TicketReference<'_>],
    sync: &ChannelSnapshot<'_>,
) -> Option<Vec<TicketHealth>> {
    use ModuleHealthState::{BrokenReference, MissingPermission, Ready, SyncRequired};

    if !is_valid_runtime_guild_id(trusted_guild_id)
        || !concrete(trusted_guild_id)
        || sync.guild_id != trusted_guild_id
    {
        return None;
    }

    let mut current = sync.complete && sync.sync_state == SyncState::Healthy && sync.as_of == now;
    let mut channels = BTreeMap::new();
    for row in sync.channels {
        if row.guild_id != trusted_guild_id
            || !concrete(row.channel_id)
            || channels.insert(row.channel_id, row).is_some()
        {
            return None;
        }
        current &= row.as_of == now;
    }

    let check = |id: &str, category: bool| {
        if !current {
            return SyncRequired;
        }
        let Some(row) = channels.get(id) else {
            return BrokenReference;
        };
        match (row.is_category, row.accessible) {
            (Some(kind), _) if kind != category => BrokenReference,
            (Some(_), Some(false)) => MissingPermission,
            (Some(_), Some(true)) => Ready,
            _ => SyncRequired,
        }
    };

    let mut seen = BTreeSet::new();
    let mut report = Vec::with_capacity(tickets.len());
    for ticket in tickets {
        if ticket.guild_id != trusted_guild_id
            || ticket.as_of != now
            || !concrete(ticket.ticket_id)
            || !seen.insert(ticket.ticket_id)
            || !concrete(ticket.channel_id)
            || ticket
                .category_id
                .is_some_and(|id| !concrete(id) || id == ticket.channel_id)
        {
            return None;
        }
        report.push(TicketHealth {
            channel: check(ticket.channel_id, false),
            category: ticket.category_id.map(|id| check(id, true)),
        });
    }
    Some(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};
    use ModuleHealthState::*;

    const GUILD: &str = "guild-A";
    const TICKET: TicketReference<'static> = TicketReference {
        guild_id: GUILD,
        ticket_id: "ticket",
        channel_id: "room",
        category_id: Some("support"),
        as_of: UNIX_EPOCH,
    };
    const ROOM: ChannelCheck<'static> = ChannelCheck {
        guild_id: GUILD,
        channel_id: "room",
        as_of: UNIX_EPOCH,
        is_category: Some(false),
        accessible: Some(true),
    };
    const CATEGORY: ChannelCheck<'static> = ChannelCheck {
        channel_id: "support",
        is_category: Some(true),
        ..ROOM
    };

    fn snapshot<'a>(channels: &'a [ChannelCheck<'a>]) -> ChannelSnapshot<'a> {
        ChannelSnapshot {
            guild_id: GUILD,
            as_of: UNIX_EPOCH,
            sync_state: SyncState::Healthy,
            complete: true,
            channels,
        }
    }

    fn health(channel: ModuleHealthState, category: Option<ModuleHealthState>) -> TicketHealth {
        TicketHealth { channel, category }
    }

    #[test]
    fn shared_category_absence_preserves_ticket_order_and_independent_channel_results() {
        let tickets = [
            TicketReference {
                ticket_id: "other",
                channel_id: "gone",
                ..TICKET
            },
            TicketReference {
                ticket_id: "standalone",
                channel_id: "own",
                category_id: None,
                ..TICKET
            },
            TICKET,
        ];
        let rows = [
            ROOM,
            ChannelCheck {
                channel_id: "own",
                ..ROOM
            },
        ];
        assert_eq!(
            ticket_channel_health(GUILD, UNIX_EPOCH, &tickets, &snapshot(&rows)),
            Some(vec![
                health(BrokenReference, Some(BrokenReference)),
                health(Ready, None),
                health(Ready, Some(BrokenReference)),
            ])
        );
    }

    #[test]
    fn kind_and_visibility_are_specific_to_each_target() {
        let mut hidden_room = ROOM;
        hidden_room.accessible = Some(false);
        let mut hidden_category = CATEGORY;
        hidden_category.accessible = Some(false);
        let mut wrong_room = ROOM;
        wrong_room.is_category = Some(true);
        let mut wrong_category = CATEGORY;
        wrong_category.is_category = Some(false);
        let mut unknown_room = ROOM;
        unknown_room.accessible = None;
        let mut unknown_category = CATEGORY;
        unknown_category.is_category = None;
        for (room, category, expected) in [
            (ROOM, CATEGORY, health(Ready, Some(Ready))),
            (
                hidden_room,
                CATEGORY,
                health(MissingPermission, Some(Ready)),
            ),
            (
                ROOM,
                hidden_category,
                health(Ready, Some(MissingPermission)),
            ),
            (wrong_room, CATEGORY, health(BrokenReference, Some(Ready))),
            (ROOM, wrong_category, health(Ready, Some(BrokenReference))),
            (
                ROOM,
                ChannelCheck {
                    accessible: None,
                    ..wrong_category
                },
                health(Ready, Some(BrokenReference)),
            ),
            (unknown_room, CATEGORY, health(SyncRequired, Some(Ready))),
            (ROOM, unknown_category, health(Ready, Some(SyncRequired))),
        ] {
            assert_eq!(
                ticket_channel_health(GUILD, UNIX_EPOCH, &[TICKET], &snapshot(&[room, category])),
                Some(vec![expected])
            );
        }
    }

    #[test]
    fn a_parent_channel_cannot_substitute_for_a_ticket_thread() {
        let thread = TicketReference {
            channel_id: "thread",
            category_id: None,
            ..TICKET
        };
        let parent_only = [ROOM];
        let mut sync = snapshot(&parent_only);
        for (complete, expected) in [(false, SyncRequired), (true, BrokenReference)] {
            sync.complete = complete;
            assert_eq!(
                ticket_channel_health(GUILD, UNIX_EPOCH, &[thread], &sync),
                Some(vec![health(expected, None)])
            );
        }
        let both = [
            ROOM,
            ChannelCheck {
                channel_id: thread.channel_id,
                accessible: Some(false),
                ..ROOM
            },
        ];
        assert_eq!(
            ticket_channel_health(GUILD, UNIX_EPOCH, &[thread], &snapshot(&both)),
            Some(vec![health(MissingPermission, None)])
        );
    }

    #[test]
    fn partial_pending_or_mixed_time_reads_cannot_establish_readiness_or_deletion() {
        let other_time = UNIX_EPOCH + Duration::from_secs(1);
        let rows = [ROOM];
        let mixed = [ChannelCheck {
            as_of: other_time,
            ..ROOM
        }];
        for sync in [
            ChannelSnapshot {
                complete: false,
                ..snapshot(&rows)
            },
            ChannelSnapshot {
                sync_state: SyncState::Running,
                ..snapshot(&rows)
            },
            ChannelSnapshot {
                as_of: other_time,
                ..snapshot(&rows)
            },
            snapshot(&mixed),
        ] {
            assert_eq!(
                ticket_channel_health(GUILD, UNIX_EPOCH, &[TICKET], &sync),
                Some(vec![health(SyncRequired, Some(SyncRequired))])
            );
        }
    }

    #[test]
    fn rejects_foreign_evidence_and_conflicting_or_repeated_records_as_a_whole() {
        let rows = [ROOM, CATEGORY];
        let sync = snapshot(&rows);
        let foreign = "guild-B";
        assert!(ticket_channel_health(foreign, UNIX_EPOCH, &[TICKET], &sync).is_none());
        let foreign_sync = ChannelSnapshot {
            guild_id: foreign,
            ..snapshot(&rows)
        };
        assert!(ticket_channel_health(GUILD, UNIX_EPOCH, &[TICKET], &foreign_sync).is_none());
        for ticket in [
            TICKET,
            TicketReference {
                channel_id: "changed",
                ..TICKET
            },
            TicketReference {
                ticket_id: "other",
                guild_id: foreign,
                ..TICKET
            },
            TicketReference {
                ticket_id: "other",
                as_of: UNIX_EPOCH + Duration::from_secs(1),
                ..TICKET
            },
        ] {
            assert!(ticket_channel_health(GUILD, UNIX_EPOCH, &[TICKET, ticket], &sync).is_none());
        }
        for row in [
            ROOM,
            ChannelCheck {
                accessible: Some(false),
                ..ROOM
            },
            ChannelCheck {
                guild_id: foreign,
                channel_id: "other",
                ..ROOM
            },
        ] {
            assert!(ticket_channel_health(
                GUILD,
                UNIX_EPOCH,
                &[TICKET],
                &snapshot(&[ROOM, CATEGORY, row])
            )
            .is_none());
        }
    }

    #[test]
    fn rejects_ambiguous_or_malformed_ids_without_normalization() {
        let rows = [ROOM, CATEGORY];
        let sync = snapshot(&rows);
        let alias = TicketReference {
            category_id: Some("room"),
            ..TICKET
        };
        assert!(ticket_channel_health(GUILD, UNIX_EPOCH, &[alias], &sync).is_none());
        for bad in ["", "*", "a:b", "all@", "<channel>", "a,b", "a b", "id\0"] {
            for ticket in [
                TicketReference {
                    ticket_id: bad,
                    ..TICKET
                },
                TicketReference {
                    channel_id: bad,
                    ..TICKET
                },
                TicketReference {
                    category_id: Some(bad),
                    ..TICKET
                },
            ] {
                assert!(ticket_channel_health(GUILD, UNIX_EPOCH, &[ticket], &sync).is_none());
            }
            let row = ChannelCheck {
                channel_id: bad,
                ..ROOM
            };
            assert!(
                ticket_channel_health(GUILD, UNIX_EPOCH, &[TICKET], &snapshot(&[row])).is_none()
            );
            let bad_sync = ChannelSnapshot {
                guild_id: bad,
                ..snapshot(&[])
            };
            assert!(ticket_channel_health(bad, UNIX_EPOCH, &[], &bad_sync).is_none());
        }
    }
}
