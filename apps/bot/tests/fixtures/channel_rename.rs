//! Synthetic render, channel checks and platform windows. No scheduler, queue,
//! REST operation or inference of bucket boundaries from elapsed time.
use std::{
    cell::RefCell,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use super::{
    dispatch_compiled, frame, json, plan, rows, scoped, BTreeSet, Capability, Cell,
    CompiledRuntimeConfig, DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_discord::gateway::{incremental_plan, GuildSyncTarget, SyncState};
use tjarvis_modules::dynamic_channels::{
    rename_cadence, select_rename, ChannelTemplate, RenderedName, SyncedChannel, UpdateWindow,
};

const MODULE: &str = "dynamic-channel-names";
const GUILD: &str = "guild-a";
const TARGET: SyncedChannel<'static> = SyncedChannel {
    guild_id: GUILD,
    channel_id: "display",
    current_name: "previous",
    is_current: true,
    can_manage: true,
};

fn last_success() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1199)
}

fn template() -> ChannelTemplate<'static> {
    ChannelTemplate {
        guild_id: GUILD,
        channel_id: TARGET.channel_id,
        template_hash: "template-a",
        enabled: true,
        is_current: true,
        min_refresh_seconds: 600,
        last_rendered_name: Some(TARGET.current_name),
        last_updated_at: Some(last_success()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Observation {
    Unrouted,
    Skipped,
    First,
    Duplicate,
}
use Observation::*;

struct Probe {
    sync: SyncState,
    channel: Option<SyncedChannel<'static>>,
    render: RenderedName<'static>,
    window: UpdateWindow<'static>,
    keys: RefCell<BTreeSet<String>>,
    seen: Cell<Observation>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[Capability::DiscordChannelsManage]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert_eq!(self.seen.replace(Skipped), Unrouted);
        assert!(matches!(
            event.event_type.as_str(),
            "GUILD_UPDATE" | "VOICE_STATE_UPDATE"
        ));
        let target = self.channel.map(|mut channel| {
            channel.is_current &= self.sync == SyncState::Healthy;
            channel
        });
        let Some(candidate) = select_rename(
            context.guild_id.as_deref().unwrap(),
            template(),
            target,
            self.render,
            self.window,
        ) else {
            return DispatchResult::Ignored;
        };
        // Only observe the returned key. A selection is never a completed rename.
        if self
            .keys
            .borrow_mut()
            .insert(candidate.idempotency_key().into())
        {
            self.seen.set(First);
            DispatchResult::Dispatched
        } else {
            self.seen.set(Duplicate);
            DispatchResult::Ignored
        }
    }
}

impl Probe {
    fn due() -> Self {
        Self {
            sync: SyncState::Healthy,
            channel: Some(TARGET),
            render: RenderedName {
                guild_id: GUILD,
                channel_id: TARGET.channel_id,
                template_hash: "template-a",
                bucket_time: "window-b",
                name: "changed",
            },
            window: UpdateWindow {
                guild_id: GUILD,
                channel_id: TARGET.channel_id,
                template_hash: "template-a",
                now: last_success() + Duration::from_secs(600),
                bucket_time: "window-b",
                rate_limits_clear: true,
            },
            keys: RefCell::default(),
            seen: Cell::new(Unrouted),
        }
    }

    fn send(
        &self,
        config: &CompiledRuntimeConfig,
        event: &Event,
        capabilities: Vec<Capability>,
    ) -> (DispatchResult, Observation) {
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities,
        };
        let result = dispatch_compiled(config, self, event, &context);
        (result, self.seen.replace(Unrouted))
    }

    #[track_caller]
    fn check(&self, config: &CompiledRuntimeConfig, event: &Event, expected: Observation) {
        let (result, seen) = self.send(config, event, vec![Capability::DiscordChannelsManage]);
        assert_eq!(seen, expected);
        if expected == First {
            assert!(matches!(result, DispatchResult::Dispatched));
        } else {
            assert!(matches!(result, DispatchResult::Ignored));
        }
    }
}

#[test]
fn a_new_window_does_not_reset_elapsed_time_or_multiply_candidates() {
    let config = plan(rows(GUILD, 1, "live", &["active"]));
    let guild = scoped("GUILD_UPDATE", GUILD);
    let voice = frame(
        "VOICE_STATE_UPDATE",
        json!({"guild_id": GUILD, "channel_id": "voice", "user_id":"fixture"}),
    );
    let mut probe = Probe::due();
    // The synthetic window changes one second after the previous success.
    probe.window.now = last_success();
    probe.window.bucket_time = "window-a";
    probe.render.bucket_time = "window-a";
    probe.check(&config, &guild, Skipped);
    probe.window.bucket_time = "window-b";
    probe.render.bucket_time = "window-b";
    for elapsed in [1, 599] {
        probe.window.now = last_success() + Duration::from_secs(elapsed);
        probe.check(&config, &voice, Skipped);
    }
    probe.window.now = last_success() + Duration::from_secs(600);
    probe.window.rate_limits_clear = false;
    probe.check(&config, &guild, Skipped);
    probe.window.rate_limits_clear = true;
    probe.render.bucket_time = "window-a";
    probe.check(&config, &guild, Skipped);
    probe.render.bucket_time = "window-b";
    probe.render.name = TARGET.current_name;
    probe.check(&config, &voice, Skipped);
    assert!(probe.keys.borrow().is_empty());

    probe.render.name = "changed";
    probe.check(&config, &voice, First);
    probe.check(&config, &voice, Duplicate);
    probe.render.name = "changed-again";
    probe.check(&config, &guild, Duplicate);
    let keys = probe.keys.borrow();
    assert_eq!(keys.len(), 1);
    let expected_key = "dynamic_channel:update:guild-a:display:template-a:window-b";
    assert!(keys.contains(expected_key));
}

#[test]
fn a_prior_preview_cannot_hold_a_route_or_rate_clearance_open() {
    let mut probe = Probe::due();
    let view =
        rename_cadence(GUILD, template(), probe.channel, probe.render, probe.window).unwrap();
    assert!(view.remaining.is_zero() && view.name_changed && view.rate_limits_clear);
    assert!(probe.keys.borrow().is_empty());

    let event = scoped("GUILD_UPDATE", GUILD);
    let mut revoked = rows(GUILD, 2, "live", &["active"]);
    revoked.entitlements.retain(|row| row.module_id != MODULE);
    probe.check(&plan(revoked), &event, Unrouted);

    let restored = plan(rows(GUILD, 3, "live", &["active"]));
    probe.window.rate_limits_clear = false;
    probe.check(&restored, &event, Skipped);
    probe.window.rate_limits_clear = true;
    probe.channel.as_mut().unwrap().can_manage = false;
    probe.check(&restored, &event, Skipped);
    assert!(probe.keys.borrow().is_empty());
    probe.channel = Some(TARGET);
    probe.check(&restored, &event, First);
    probe.check(&restored, &event, Duplicate);
    assert_eq!(probe.keys.borrow().len(), 1);
}

#[test]
fn the_route_and_current_channel_must_both_allow_management() {
    let mut input = rows(GUILD, 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let mut probe = Probe::due();
    let event = scoped("GUILD_UPDATE", GUILD);
    let manage = Capability::DiscordChannelsManage;
    assert_eq!(manage.as_str(), "discord.channels.manage");
    for caps in [vec![], vec![Capability::Custom(manage.as_str().into())]] {
        assert!(matches!(
            probe.send(&active, &event, caps),
            (DispatchResult::BlockedByCapability, Unrouted)
        ));
    }
    probe.check(&locked, &event, Unrouted);
    let disabled = plan(rows(GUILD, 1, "disabled", &["active"]));
    probe.check(&disabled, &event, Unrouted);
    let foreign = scoped("GUILD_UPDATE", "guild-b");
    assert!(matches!(
        probe.send(&active, &foreign, vec![manage]),
        (DispatchResult::Error(_), Unrouted)
    ));
    for wire in ["TIMER_TICK", "INTERACTION_CREATE"] {
        probe.check(&active, &scoped(wire, GUILD), Unrouted);
    }
    for wire in ["CHANNEL_UPDATE", "CHANNEL_DELETE"] {
        let echo = frame(wire, json!({"guild_id":GUILD, "id":TARGET.channel_id}));
        let sync = incremental_plan(GUILD, &echo).unwrap();
        assert_eq!(sync.targets, [GuildSyncTarget::Channels]);
        probe.check(&active, &echo, Unrouted);
    }
    probe.sync = SyncState::RequiresSync;
    probe.check(&active, &event, Skipped);
    probe.sync = SyncState::Healthy;
    for target in [
        None, // Deleted from the synthetic sync snapshot.
        Some(SyncedChannel {
            guild_id: "guild-b",
            ..TARGET
        }),
        Some(SyncedChannel {
            channel_id: "other",
            ..TARGET
        }),
        Some(SyncedChannel {
            is_current: false,
            ..TARGET
        }),
        Some(SyncedChannel {
            can_manage: false,
            ..TARGET
        }),
    ] {
        probe.channel = target;
        probe.check(&active, &event, Skipped);
    }
    assert!(probe.keys.borrow().is_empty());
}

#[test]
fn a_clear_window_for_another_rename_leaves_the_retry_key_unused() {
    let config = plan(rows(GUILD, 1, "live", &["active"]));
    let voice = frame(
        "VOICE_STATE_UPDATE",
        json!({"guild_id": GUILD, "channel_id": "voice", "user_id": "fixture"}),
    );
    let guild = scoped("GUILD_UPDATE", GUILD);
    let current = Probe::due().window;
    // Keep the bucket and instant fixed. The voice event prompts a check for display.
    for other in [
        UpdateWindow {
            guild_id: "guild-b",
            ..current
        },
        UpdateWindow {
            channel_id: "voice",
            ..current
        },
        UpdateWindow {
            template_hash: "template-b",
            ..current
        },
    ] {
        let mut probe = Probe::due();
        probe.window = other;
        probe.check(&config, &voice, Skipped);
        assert!(probe.keys.borrow().is_empty());

        probe.window = current;
        probe.check(&config, &voice, First);
        probe.check(&config, &guild, Duplicate);
        let keys = probe.keys.borrow();
        assert_eq!(keys.len(), 1);
        assert!(keys.contains("dynamic_channel:update:guild-a:display:template-a:window-b"));
    }
}
