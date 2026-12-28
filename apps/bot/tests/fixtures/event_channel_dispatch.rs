//! A routed diagnostic for configured occurrence channels. No posting or
//! event-management capability is requested by this metadata-only probe.
use std::time::UNIX_EPOCH;

use super::{
    dispatch_compiled, exercise, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, Excluded, InvalidScope, Unsupported,
};
use tjarvis_bot::events::{event_channel_health, ChannelCheck, ChannelSnapshot, OccurrenceChannel};
use tjarvis_discord::gateway::{
    incremental_plan, GuildSyncTarget, ModuleHealthState as Health, SyncMode, SyncState,
};
use tjarvis_modules::events::references::ScheduledEventLink;

type Report = Option<Vec<(usize, Health)>>;

struct Diagnostic<'a> {
    guild: &'a str,
    sync: &'a ChannelSnapshot<'a>,
    called: Cell<bool>,
    report: Cell<Report>,
}

impl Dispatcher for Diagnostic<'_> {
    fn module_id(&self) -> &'static str {
        "events"
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert!(!self.called.replace(true));
        // The same local configuration and Discord IDs are reused in both guilds.
        let occurrence = OccurrenceChannel {
            link: ScheduledEventLink {
                guild_id: self.guild,
                event_instance_id: "instance",
                discord_scheduled_event_id: Some("shared-event"),
            },
            channel_id: Some("configured"),
            as_of: UNIX_EPOCH,
        };
        self.report.set(event_channel_health(
            self.guild,
            event,
            context,
            UNIX_EPOCH,
            &[occurrence],
            self.sync,
        ));
        DispatchResult::Dispatched
    }
}

fn inspect(config: &CompiledRuntimeConfig, event: &Event, sync: &ChannelSnapshot<'_>) -> Report {
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let probe = Diagnostic {
        guild: &config.guild_id,
        sync,
        called: Cell::new(false),
        report: Cell::new(None),
    };
    let result = dispatch_compiled(config, &probe, event, &context);
    assert!(matches!(result, DispatchResult::Dispatched));
    assert!(probe.called.get());
    probe.report.take()
}

#[test]
fn scheduled_changes_use_the_selected_guilds_configured_channel_inventory() {
    use Health::{BrokenReference, MissingPermission, Ready, SyncRequired};
    let a = plan(rows("guild-a", 1, "live", &["active"]));
    let b = plan(rows("guild-b", 1, "live", &["active"]));
    let locked = plan(rows("guild-a", 2, "live", &[]));
    let change = |wire, guild: &str| {
        frame(
            wire,
            json!({
                "guild_id": guild, "id": "shared-event", "channel_id": "payload-only"
            }),
        )
    };
    let visible = ChannelCheck {
        guild_id: "guild-a",
        channel_id: "configured",
        as_of: UNIX_EPOCH,
        accessible: Some(true),
    };
    let current = ChannelSnapshot {
        guild_id: "guild-a",
        as_of: UNIX_EPOCH,
        sync_state: SyncState::Healthy,
        channels: &[visible],
    };
    let restricted = ChannelSnapshot {
        guild_id: "guild-b",
        as_of: UNIX_EPOCH,
        sync_state: SyncState::Healthy,
        channels: &[ChannelCheck {
            guild_id: "guild-b",
            accessible: Some(false),
            ..visible
        }],
    };
    for wire in [
        "GUILD_SCHEDULED_EVENT_CREATE",
        "GUILD_SCHEDULED_EVENT_UPDATE",
    ] {
        let local = change(wire, "guild-a");
        let other = change(wire, "guild-b");
        assert_eq!(inspect(&a, &local, &current), Some(vec![(0, Ready)]));
        assert_eq!(
            inspect(&b, &other, &restricted),
            Some(vec![(0, MissingPermission)])
        );
        assert_eq!(inspect(&b, &other, &current), None);
        exercise(&a, "events", &other, "guild-a", InvalidScope);
        exercise(&locked, "events", &local, "guild-a", Excluded);
    }

    let update = change("GUILD_SCHEDULED_EVENT_UPDATE", "guild-a");
    let mut empty = ChannelSnapshot {
        channels: &[],
        sync_state: SyncState::Running,
        ..current
    };
    assert_eq!(inspect(&a, &update, &empty), Some(vec![(0, SyncRequired)]));
    empty.sync_state = SyncState::Healthy;
    assert_eq!(
        inspect(&a, &update, &empty),
        Some(vec![(0, BrokenReference)])
    );

    let deletion = change("GUILD_SCHEDULED_EVENT_DELETE", "guild-a");
    exercise(&a, "events", &deletion, "guild-a", Unsupported);
    let refresh = incremental_plan(&a.guild_id, &deletion).unwrap();
    assert_eq!(refresh.guild_id, a.guild_id);
    assert_eq!(refresh.sync_mode, SyncMode::Incremental);
    assert_eq!(refresh.targets, [GuildSyncTarget::ScheduledEvents]);
    assert!(incremental_plan(&b.guild_id, &deletion).is_none());
}
