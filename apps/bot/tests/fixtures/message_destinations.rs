//! A routed diagnostic only. No delivery, grant, queue or Discord session.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_bot::onboarding::messages::{
    message_channel_health, ChannelEvidence, MessageDestination, MessageEvidence,
    MessageKind::{self, Goodbye, Welcome},
};
use tjarvis_discord::gateway::{ModuleHealthState as Health, SyncState};

const MODULE: &str = "onboarding-welcome-and-goodbye";
const ADD: &str = "GUILD_MEMBER_ADD";
const REMOVE: &str = "GUILD_MEMBER_REMOVE";
const SHARED: &str = "shared-channel";

fn now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(86_400)
}

fn target(guild_id: &str, kind: MessageKind) -> MessageDestination<'_> {
    MessageDestination {
        guild_id,
        kind,
        channel_id: SHARED,
    }
}

fn channel(guild_id: &str) -> ChannelEvidence<'_> {
    ChannelEvidence {
        guild_id,
        channel_id: SHARED,
        as_of: now(),
        accessible: Some(true),
        capabilities: &[Capability::DiscordMessagesSend],
    }
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Excluded,
    Blocked,
    Rejected,
    Checked(Vec<(usize, Health)>),
}

struct Diagnostic<'a> {
    guild: &'a str,
    targets: &'a [MessageDestination<'a>],
    evidence: MessageEvidence<'a>,
    outcome: Cell<Option<Outcome>>,
}

impl Dispatcher for Diagnostic<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[Capability::DiscordMessagesSend]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let result = message_channel_health(
            self.guild,
            event,
            context,
            now(),
            self.targets,
            &self.evidence,
        );
        let outcome = result.map_or(Outcome::Rejected, Outcome::Checked);
        assert!(self.outcome.replace(Some(outcome)).is_none());
        DispatchResult::Dispatched
    }
}

fn run(
    config: &CompiledRuntimeConfig,
    wire: &str,
    targets: &[MessageDestination<'_>],
    channels: &[ChannelEvidence<'_>],
    intent: Option<bool>,
) -> Outcome {
    with_capabilities(
        config,
        wire,
        targets,
        channels,
        intent,
        vec![Capability::DiscordMessagesSend],
    )
}

fn with_capabilities(
    config: &CompiledRuntimeConfig,
    wire: &str,
    targets: &[MessageDestination<'_>],
    channels: &[ChannelEvidence<'_>],
    intent: Option<bool>,
    capabilities: Vec<Capability>,
) -> Outcome {
    let guild = config.guild_id.as_str();
    let event = frame(
        wire,
        json!({"guild_id": guild, "user": {"id": "same-member"}}),
    );
    let context = DispatchContext {
        guild_id: Some(guild.into()),
        event_sequence: event.sequence,
        shard_id: event.source_shard,
        capabilities,
    };
    let probe = Diagnostic {
        guild,
        targets,
        evidence: MessageEvidence {
            guild_id: guild,
            as_of: now(),
            sync_state: SyncState::Healthy,
            guild_members_intent: intent,
            channels,
        },
        outcome: Cell::new(None),
    };
    let result = dispatch_compiled(config, &probe, &event, &context);
    match (result, probe.outcome.take()) {
        (DispatchResult::Ignored, None) => Outcome::Excluded,
        (DispatchResult::BlockedByCapability, None) => Outcome::Blocked,
        (DispatchResult::Dispatched, Some(outcome)) => outcome,
        pair => panic!("unexpected dispatch for {wire} in {guild}: {pair:?}"),
    }
}

#[test]
fn healthy_channel_cannot_replace_a_missing_dispatch_capability() {
    let live = plan(rows("a", 1, "live", &["active"]));
    let targets = [target("a", Welcome), target("a", Goodbye)];
    let channels = [channel("a")];
    for wire in [ADD, REMOVE] {
        let label = Capability::DiscordMessagesSend.as_str();
        for capabilities in [vec![], vec![Capability::Custom(label.into())]] {
            assert_eq!(
                with_capabilities(&live, wire, &targets, &channels, Some(true), capabilities),
                Outcome::Blocked
            );
        }
        assert!(matches!(
            run(&live, wire, &targets, &channels, Some(true)),
            Outcome::Checked(result) if result.len() == 1 && result[0].1 == Health::Ready
        ));
    }
}

#[test]
fn member_wires_select_original_indices_and_never_borrow_another_guilds_channels() {
    use Outcome::{Checked, Rejected};
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let targets = [target("a", Goodbye), target("a", Welcome)];
    let channels = [channel("a")];
    let local = [target("b", Goodbye), target("b", Welcome)];
    let local_channels = [channel("b")];
    for (wire, index) in [(ADD, 1), (REMOVE, 0)] {
        let expected = Checked(vec![(index, Health::Ready)]);
        assert_eq!(run(&a, wire, &targets, &channels, Some(true)), expected);
        assert_eq!(run(&b, wire, &local, &local_channels, Some(true)), expected);
        assert_eq!(run(&b, wire, &local, &channels, Some(true)), Rejected);
        assert_eq!(
            run(&b, wire, &targets, &local_channels, Some(true)),
            Rejected
        );
    }
    assert_eq!(
        run(&a, REMOVE, &targets[1..], &channels, Some(true)),
        Checked(vec![])
    );
}

#[test]
fn one_good_channel_cannot_mask_a_bad_reference_or_lend_its_send_capability() {
    use Health::{BrokenReference, IntentRequired, MissingPermission, Ready, SyncRequired};
    use Outcome::Checked;
    let config = plan(rows("a", 1, "live", &["active"]));
    let targets = [
        MessageDestination {
            channel_id: "other",
            ..target("a", Welcome)
        },
        target("a", Welcome),
    ];
    let check = |channels: &[ChannelEvidence<'_>], expected| {
        assert_eq!(
            run(&config, ADD, &targets, channels, Some(true)),
            Checked(vec![(0, Ready), (1, expected)])
        );
    };
    let other = || ChannelEvidence {
        channel_id: "other",
        ..channel("a")
    };
    check(&[channel("a"), other()], Ready);
    check(&[other()], BrokenReference);
    check(&[channel("a"), other(), channel("a")], BrokenReference);
    let mut stale = channel("a");
    stale.as_of = UNIX_EPOCH;
    check(&[other(), stale], SyncRequired);
    let send = Capability::DiscordMessagesSend;
    let custom = [Capability::Custom(send.as_str().into())];
    let mut lookalike = channel("a");
    lookalike.capabilities = &custom;
    check(&[lookalike, other()], MissingPermission);
    let mut denied = channel("a");
    denied.accessible = Some(false);
    check(&[other(), denied], MissingPermission);
    assert_eq!(
        run(&config, ADD, &targets, &[other(), channel("a")], None),
        Checked(vec![(0, IntentRequired), (1, IntentRequired)])
    );
}

#[test]
fn disabled_or_unentitled_messages_and_unsubscribed_wires_skip_the_callback() {
    let mut input = rows("a", 1, "live", &["active"]);
    let live = plan(input.clone());
    let mut disabled = input.clone();
    disabled
        .guild_modules
        .iter_mut()
        .find(|m| m.module_id == MODULE)
        .unwrap()
        .state = "disabled".into();
    input.entitlements.retain(|row| row.module_id != MODULE);
    let targets = [target("a", Welcome), target("a", Goodbye)];
    let check = |config: &CompiledRuntimeConfig, wire: &str| {
        assert_eq!(
            run(config, wire, &targets, &[channel("a")], Some(true)),
            Outcome::Excluded
        );
    };
    for blocked in [plan(disabled), plan(input)] {
        check(&blocked, ADD);
        check(&blocked, REMOVE);
    }
    for wire in [
        "GUILD_MEMBER_UPDATE",
        "MESSAGE_CREATE",
        "GUILD_MEMBERS_CHUNK",
    ] {
        check(&live, wire);
    }
}
