//! Synthetic ticket references only. Channel events request a refresh.
//! A separate read supplies visibility and bindings. No ticket callback,
//! participant, transcript, role decision or Discord write is involved.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{exercise, frame, json, plan, rows, Unsupported};
use tjarvis_bot::tickets::{
    ticket_channel_health, ChannelCheck, ChannelSnapshot, TicketHealth, TicketReference,
};
use tjarvis_discord::gateway::{
    incremental_plan, GuildSyncTarget, ModuleHealthState as Health, SyncMode, SyncState,
};

fn inventory<'a>(guild_id: &'a str, as_of: SystemTime, shared: &'a str) -> [ChannelCheck<'a>; 6] {
    let channel = |channel_id, category| ChannelCheck {
        guild_id,
        channel_id,
        as_of,
        is_category: Some(category),
        accessible: Some(true),
    };
    [
        channel(shared, true),
        channel("second-room", false),
        channel("other-category", true),
        channel("standalone-room", false),
        channel("first-room", false),
        channel("other-room", false),
    ]
}

fn snapshot<'a>(
    guild_id: &'a str,
    as_of: SystemTime,
    channels: &'a [ChannelCheck<'a>],
) -> ChannelSnapshot<'a> {
    ChannelSnapshot {
        guild_id,
        as_of,
        sync_state: SyncState::Healthy,
        complete: true,
        channels,
    }
}

fn inspect(
    guild_id: &str,
    as_of: SystemTime,
    shared: &str,
    sync: &ChannelSnapshot<'_>,
) -> Option<Vec<TicketHealth>> {
    let ticket = |ticket_id, channel_id, category_id| TicketReference {
        guild_id,
        ticket_id,
        channel_id,
        category_id,
        as_of,
    };
    let tickets = [
        ticket("first", "first-room", Some(shared)),
        ticket("other", "other-room", Some("other-category")),
        ticket("second", "second-room", Some(shared)),
        ticket("standalone", "standalone-room", None),
    ];
    ticket_channel_health(guild_id, as_of, &tickets, sync)
}

fn state(channel: Health, category: Option<Health>) -> TicketHealth {
    TicketHealth { channel, category }
}

#[test]
fn shared_category_changes_require_fresh_guild_local_evidence_without_ticket_dispatch() {
    use Health::{BrokenReference, MissingPermission, Ready, SyncRequired};

    const MODULE: &str = "tickets-and-transcripts";
    let mut input = rows("guild-a", 1, "live", &["active"]);
    input.entitlements.retain(|row| row.module_id == MODULE);
    let config = plan(input);
    assert_eq!(config.enabled_modules, [MODULE]);
    let guild = config.guild_id.as_str();
    let peer = "guild-b";
    let refresh = |wire: &str, id: &str| {
        let event = frame(wire, json!({"guild_id": guild, "id": id}));
        exercise(&config, MODULE, &event, guild, Unsupported);
        assert!(incremental_plan(peer, &event).is_none());
        let plan = incremental_plan(guild, &event).unwrap();
        assert_eq!(plan.guild_id, guild);
        assert_eq!(plan.sync_mode, SyncMode::Incremental);
        assert_eq!(plan.targets, [GuildSyncTarget::Channels]);
    };
    // Even explicit worker settings cannot turn these into ticket callbacks.
    for wire in ["CHANNEL_DELETE", "CHANNEL_UPDATE"] {
        assert_eq!(config.event_routes[wire], [MODULE]);
    }

    let tick = Duration::from_secs(1);
    let before = inventory(guild, UNIX_EPOCH, "shared");
    let original = snapshot(guild, UNIX_EPOCH, &before);
    let healthy = Some(vec![
        state(Ready, Some(Ready)),
        state(Ready, Some(Ready)),
        state(Ready, Some(Ready)),
        state(Ready, None),
    ]);
    assert_eq!(inspect(guild, UNIX_EPOCH, "shared", &original), healthy);

    refresh("CHANNEL_DELETE", "shared");
    let now = UNIX_EPOCH + tick;
    let pending = Some(vec![
        state(SyncRequired, Some(SyncRequired)),
        state(SyncRequired, Some(SyncRequired)),
        state(SyncRequired, Some(SyncRequired)),
        state(SyncRequired, None),
    ]);
    assert_eq!(inspect(guild, now, "shared", &original), pending);
    let current = inventory(guild, now, "shared");
    let mut deleted = snapshot(guild, now, &current[1..]);
    deleted.complete = false;
    assert_eq!(inspect(guild, now, "shared", &deleted), pending);
    deleted.complete = true;
    let broken = Some(vec![
        state(Ready, Some(BrokenReference)),
        state(Ready, Some(Ready)),
        state(Ready, Some(BrokenReference)),
        state(Ready, None),
    ]);
    assert_eq!(inspect(guild, now, "shared", &deleted), broken);

    // Every resource and ticket ID collides. Neither inventory can cross guilds.
    let intact = inventory(peer, now, "shared");
    let foreign = snapshot(peer, now, &intact);
    assert_eq!(inspect(peer, now, "shared", &foreign), healthy);
    assert_eq!(inspect(guild, now, "shared", &foreign), None);
    assert_eq!(inspect(peer, now, "shared", &deleted), None);

    // Creating another category cannot silently redirect either old reference.
    refresh("CHANNEL_CREATE", "replacement");
    let later = now + tick;
    let restored = inventory(guild, later, "replacement");
    let updated = snapshot(guild, later, &restored);
    assert_eq!(inspect(guild, later, "shared", &updated), broken);
    assert_eq!(inspect(guild, later, "replacement", &updated), healthy);

    refresh("CHANNEL_UPDATE", "second-room");
    let last = later + tick;
    let mut changed = inventory(guild, last, "replacement");
    changed[1].accessible = Some(false);
    let restricted = snapshot(guild, last, &changed);
    assert_eq!(
        inspect(guild, last, "replacement", &restricted),
        Some(vec![
            state(Ready, Some(Ready)),
            state(Ready, Some(Ready)),
            state(MissingPermission, Some(Ready)),
            state(Ready, None),
        ])
    );
}
