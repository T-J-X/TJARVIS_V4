//! Deletion requests a refresh. Only a separately supplied snapshot can
//! establish whether a local occurrence still has its Discord reference.
use std::time::{Duration, UNIX_EPOCH};

use super::{exercise, frame, json, plan, rows, Subscribed, Unsupported};
use tjarvis_discord::gateway::{incremental_plan, GuildSyncTarget, SyncMode};
use tjarvis_modules::events::references::{
    check_scheduled_events, ScheduledEventLink, ScheduledEventSync, SyncedScheduledEvent,
};

#[test]
fn deletion_refreshes_the_selected_guild_without_dispatching_events() {
    const DELETE: &str = "GUILD_SCHEDULED_EVENT_DELETE";
    let config = plan(rows("guild-a", 1, "live", &["active"]));
    let guild = config.guild_id.as_str();
    // The resource ID happens to match the other guild's ID.
    let data = json!({"guild_id": guild, "id": "guild-b"});
    let update = frame("GUILD_SCHEDULED_EVENT_UPDATE", data.clone());
    exercise(&config, "events", &update, guild, Subscribed);
    assert!(config.event_routes[DELETE].iter().any(|id| id == "events"));
    let deleted = frame(DELETE, data);
    exercise(&config, "events", &deleted, guild, Unsupported);
    assert!(incremental_plan("guild-b", &deleted).is_none());
    let refresh = incremental_plan(guild, &deleted).unwrap();
    assert_eq!(refresh.guild_id, guild);
    assert_eq!(refresh.sync_mode, SyncMode::Incremental);
    assert_eq!(refresh.targets, [GuildSyncTarget::ScheduledEvents]);

    let occurrence = |event_instance_id, discord_scheduled_event_id| ScheduledEventLink {
        guild_id: guild,
        event_instance_id,
        discord_scheduled_event_id,
    };
    let links = [
        occurrence("local-only", None),
        occurrence("first", Some("guild-b")),
        occurrence("second", Some("other-event")),
    ];
    let check = |at, snapshot: Option<ScheduledEventSync<'_>>| {
        check_scheduled_events(guild, at, &links, snapshot)
    };
    let now = UNIX_EPOCH + Duration::from_secs(10);
    assert_eq!(check(now, None), None);
    let remaining = SyncedScheduledEvent {
        guild_id: guild,
        as_of: now,
        discord_scheduled_event_id: "other-event",
    };
    let current = ScheduledEventSync {
        guild_id: guild,
        as_of: now,
        current_and_complete: true,
        events: &[remaining],
    };
    let pending = ScheduledEventSync {
        current_and_complete: false,
        ..current
    };
    assert_eq!(check(now, Some(pending)), None);
    // Even one unrelated row from another guild or instant invalidates
    // an otherwise plausible diagnosis of a missing reference.
    for (guild_id, as_of) in [("guild-b", now), (guild, UNIX_EPOCH)] {
        let unrelated = SyncedScheduledEvent {
            guild_id,
            as_of,
            discord_scheduled_event_id: "unrelated",
        };
        let mixed = ScheduledEventSync {
            events: &[remaining, unrelated],
            ..current
        };
        assert_eq!(check(now, Some(mixed)), None);
    }
    assert_eq!(check(now, Some(current)), Some(vec![1]));

    let later = now + Duration::from_secs(1);
    assert_eq!(check(later, Some(current)), None);
    let restored = ScheduledEventSync {
        as_of: later,
        events: &[
            SyncedScheduledEvent {
                as_of: later,
                ..remaining
            },
            SyncedScheduledEvent {
                as_of: later,
                discord_scheduled_event_id: "guild-b",
                ..remaining
            },
        ],
        ..current
    };
    assert_eq!(check(later, Some(restored)), Some(vec![]));
}
