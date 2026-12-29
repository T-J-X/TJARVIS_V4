//! Synthetic departure review through the raw frame and compiled dispatcher.
use super::{
    dispatch_compiled, json, plan, rows, Capability, Cell, CompiledRuntimeConfig, DispatchContext,
    DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_bot::onboarding::{
    departure::{goodbye_channel_health, CurrentDeparture, Departure, DepartureScope},
    messages::{ChannelEvidence, MessageDestination, MessageEvidence, MessageKind},
};
use tjarvis_discord::gateway::{ModuleHealthState, SyncState};

const MODULE: &str = "onboarding-welcome-and-goodbye";
const GUILD: &str = "guild-a";

struct Goodbye {
    verified_guild: &'static str,
    still_absent: Option<bool>,
    reads: Cell<usize>,
    ready: Cell<bool>,
}

impl Dispatcher for Goodbye {
    fn module_id(&self) -> &'static str {
        MODULE
    }
    fn required_capabilities(&self) -> &[Capability] {
        &[Capability::DiscordMessagesSend]
    }
    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let now = UNIX_EPOCH + Duration::from_secs(30);
        let scope = DepartureScope {
            guild_id: GUILD,
            gateway_epoch: "stream-a",
            now,
        };
        let original = Departure {
            guild_id: self.verified_guild,
            member_id: "member",
            joined_at: UNIX_EPOCH,
            left_at: UNIX_EPOCH + Duration::from_secs(20),
            gateway_epoch: "stream-a",
            shard_id: 1,
            sequence: 17,
        };
        let observation = [CurrentDeparture {
            departure: original,
            as_of: now,
            still_absent: self.still_absent,
        }];
        let channel = ChannelEvidence {
            guild_id: GUILD,
            channel_id: "departure",
            as_of: now,
            accessible: Some(true),
            capabilities: &[Capability::DiscordMessagesSend],
        };
        let result = goodbye_channel_health(
            scope,
            event,
            context,
            &[original],
            &[MessageDestination {
                guild_id: GUILD,
                channel_id: channel.channel_id,
                kind: MessageKind::Goodbye,
            }],
            &MessageEvidence {
                guild_id: GUILD,
                as_of: now,
                sync_state: SyncState::Healthy,
                guild_members_intent: Some(true),
                channels: &[channel],
            },
            |guild, user| {
                assert_eq!((guild, user), (GUILD, "member"));
                self.reads.set(self.reads.get() + 1);
                &observation
            },
        );
        self.ready
            .set(result == Some(vec![(0, ModuleHealthState::Ready)]));
        DispatchResult::Dispatched
    }
}

fn route(
    config: &CompiledRuntimeConfig,
    verified_guild: &'static str,
    absent: Option<bool>,
) -> (bool, usize, bool) {
    let input = json!({"op":0, "s":17, "shard":[1,2], "t":"GUILD_MEMBER_REMOVE",
        "d":{"guild_id": GUILD, "user":{"id":"member"}}});
    let normalized =
        Event::from_raw(RawGatewayEvent::from_json_str(&input.to_string()).unwrap()).unwrap();
    let context = DispatchContext {
        shard_id: Some(1),
        event_sequence: Some(17),
        guild_id: Some(GUILD.into()),
        capabilities: vec![Capability::DiscordMessagesSend],
    };
    let probe = Goodbye {
        verified_guild,
        still_absent: absent,
        reads: Cell::new(0),
        ready: Cell::new(false),
    };
    let result = dispatch_compiled(config, &probe, &normalized, &context);
    (
        matches!(result, DispatchResult::Dispatched),
        probe.reads.get(),
        probe.ready.get(),
    )
}

#[test]
fn replay_after_rejoin_or_revocation_cannot_clear_a_goodbye_channel() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    assert_eq!(route(&active, GUILD, Some(true)), (true, 1, true));
    for absent in [Some(false), None] {
        assert_eq!(route(&active, GUILD, absent), (true, 1, false));
    }
    assert_eq!(route(&active, "guild-b", Some(true)), (true, 0, false));
    let mut removed = rows(GUILD, 2, "live", &["active"]);
    removed.entitlements.retain(|row| row.module_id != MODULE);
    let revoked = plan(removed);
    assert!(!revoked.enabled_modules.is_empty());
    assert_eq!(route(&revoked, GUILD, Some(true)), (false, 0, false));
}
