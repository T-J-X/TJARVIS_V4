//! Synthetic gateway metadata only. Origin and due windows come from the
//! fixture, independently of the payload. No scheduling, sending or deletion.
use std::{
    cell::RefCell,
    time::{Duration, UNIX_EPOCH},
};

use super::{
    dispatch_compiled, frame, json, plan, rows, BTreeSet, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_modules::sticky::{
    select_repost, MessageCreate, MessageOrigin, RepostCandidate, RepostWindow, SendTarget, Sticky,
};

const MODULE: &str = "sticky-messages";
const SEND: Capability = Capability::DiscordMessagesSend;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Observation {
    Unrouted,
    Skipped,
    DifferentSelection,
    First,
    Duplicate,
}
use Observation::*;

struct Probe<'a> {
    sticky: Sticky<'static>,
    origin: MessageOrigin,
    target: SendTarget<'static>,
    window: RepostWindow<'static>,
    keys: &'a RefCell<BTreeSet<String>>,
    accepted: Cell<Option<RepostCandidate>>,
    retry: Option<RepostCandidate>,
    seen: Cell<Observation>,
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[Capability::DiscordMessagesSend]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert_eq!(self.seen.replace(Skipped), Unrouted);
        assert!(event.event_type.as_str() == "MESSAGE_CREATE");
        let trigger = MessageCreate {
            guild_id: event.guild_id.as_deref().unwrap(),
            channel_id: event.payload["channel_id"].as_str().unwrap_or_default(),
            message_id: event.payload["id"].as_str().unwrap_or_default(),
            origin: self.origin,
        };
        let guild = context.guild_id.as_deref().unwrap();
        let target = Some(self.target);
        let fresh = select_repost(guild, self.sticky, trigger, target, self.window);
        if let Some(original) = &self.retry {
            let eligible =
                original.eligible_for_retry(guild, self.sticky, trigger, target, self.window);
            if fresh.is_none() {
                assert!(!eligible);
            } else if !eligible {
                self.seen.set(DifferentSelection);
                return DispatchResult::Ignored;
            }
        }
        let Some(candidate) = fresh else {
            return DispatchResult::Ignored;
        };
        // One shared in-memory observation per returned key, never a real claim.
        if self
            .keys
            .borrow_mut()
            .insert(candidate.idempotency_key().into())
        {
            self.accepted.set(Some(candidate));
            self.seen.set(First);
            DispatchResult::Dispatched
        } else {
            self.seen.set(Duplicate);
            DispatchResult::Ignored
        }
    }
}

impl<'a> Probe<'a> {
    fn due(guild_id: &'static str, keys: &'a RefCell<BTreeSet<String>>) -> Self {
        let sticky = Sticky {
            guild_id,
            channel_id: "board",
            sticky_id: "notice",
            is_current: true,
            paused: false,
        };
        let due_at = UNIX_EPOCH + Duration::from_secs(100);
        Self {
            sticky,
            origin: MessageOrigin::Original,
            target: SendTarget {
                guild_id,
                channel_id: sticky.channel_id,
                is_current: true,
                can_send: true,
            },
            window: RepostWindow {
                guild_id,
                channel_id: sticky.channel_id,
                sticky_id: sticky.sticky_id,
                message_id: "trigger",
                window_start: "window-a",
                due_at,
                now: due_at,
                is_current: true,
            },
            keys,
            accepted: Cell::new(None),
            retry: None,
            seen: Cell::new(Unrouted),
        }
    }

    fn run(
        &self,
        plan: &CompiledRuntimeConfig,
        event: &Event,
        capabilities: Vec<Capability>,
    ) -> (DispatchResult, Observation) {
        let context = DispatchContext {
            guild_id: Some(plan.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities,
        };
        let result = dispatch_compiled(plan, self, event, &context);
        (result, self.seen.replace(Unrouted))
    }

    #[track_caller]
    fn check(&self, plan: &CompiledRuntimeConfig, event: &Event, expected: Observation) {
        let (result, observed) = self.run(plan, event, vec![SEND]);
        assert_eq!(observed, expected);
        if expected == First {
            assert!(matches!(result, DispatchResult::Dispatched));
        } else {
            assert!(matches!(result, DispatchResult::Ignored));
        }
    }
}

fn create(guild: &str, sequence: u64, id: &str) -> Event {
    let raw = json!({
        "op":0, "t":"MESSAGE_CREATE", "s":sequence,
        "d":{"guild_id":guild, "id":id, "channel_id":"board"}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

#[test]
fn a_retry_rechecks_pause_and_channel_access_without_changing_the_window() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let keys = RefCell::default();
    let mut probe = Probe::due("a", &keys);
    let first = create("a", 17, "trigger");
    let replay = create("a", 18, "trigger");
    assert!(first.payload == replay.payload);
    assert_ne!(first.dedupe_key, replay.dedupe_key);
    probe.window.now -= Duration::from_millis(1);
    probe.check(&a, &first, Skipped);
    probe.window.now = probe.window.due_at;
    probe.check(&a, &first, First);
    probe.retry = Some(probe.accepted.take().expect("first routed selection"));
    probe.sticky.paused = true;
    probe.check(&a, &replay, Skipped);
    probe.sticky.paused = false;
    probe.target.can_send = false;
    probe.check(&a, &replay, Skipped);
    probe.target.can_send = true;
    probe.window.is_current = false;
    probe.check(&a, &replay, Skipped);
    probe.window.is_current = true;
    probe.check(&a, &create("a", 18, "other-trigger"), Skipped);
    probe.check(&a, &replay, Duplicate);

    // A new window or sticky can be selected independently of the pending retry.
    probe.window.now += Duration::from_secs(1);
    probe.window.window_start = "window-b";
    probe.check(&a, &replay, DifferentSelection);
    probe.window.window_start = "window-a";
    probe.sticky.sticky_id = "other-notice";
    probe.window.sticky_id = "other-notice";
    probe.check(&a, &replay, DifferentSelection);
    probe.sticky.sticky_id = "notice";
    probe.window.sticky_id = "notice";
    probe.check(&a, &replay, Duplicate);
    assert_eq!(keys.borrow().len(), 1);
    probe.retry = None;

    // Even a later, otherwise eligible window cannot admit our own output.
    let echo = create("a", 19, "echo");
    probe.window.message_id = "echo";
    probe.window.window_start = "window-b";
    probe.window.due_at = UNIX_EPOCH + Duration::from_secs(391);
    probe.window.now = probe.window.due_at;
    for origin in [MessageOrigin::OwnEcho, MessageOrigin::Unconfirmed] {
        probe.origin = origin;
        probe.check(&a, &echo, Skipped);
    }
    assert_eq!(keys.borrow().len(), 1);

    let other = Probe::due("b", &keys);
    let local = create("b", 17, "trigger");
    other.check(&b, &local, First);
    other.check(&b, &local, Duplicate);
    let keys = keys.borrow();
    assert_eq!(keys.len(), 2);
    for expected in [
        "sticky:repost:a:board:notice:window-a",
        "sticky:repost:b:board:notice:window-a",
    ] {
        assert!(keys.contains(expected));
    }
}

#[test]
fn only_a_granted_create_with_the_typed_send_capability_reaches_selection() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|row| row.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows("a", 1, "disabled", &["active"]));
    let keys = RefCell::default();
    let probe = Probe::due("a", &keys);
    let first = create("a", 17, "trigger");
    probe.check(&locked, &first, Unrouted);
    probe.check(&disabled, &first, Unrouted);
    assert_eq!(SEND.as_str(), "discord.messages.send");
    for capabilities in [vec![], vec![Capability::Custom(SEND.as_str().into())]] {
        assert!(matches!(
            probe.run(&active, &first, capabilities),
            (DispatchResult::BlockedByCapability, Unrouted)
        ));
    }
    let foreign = create("b", 17, "trigger");
    // Even a valid route in another guild cannot reuse this sticky.
    let other_plan = plan(rows("b", 1, "live", &["active"]));
    probe.check(&other_plan, &foreign, Skipped);
    for payload in [
        json!({"guild_id":"a","id":"trigger","channel_id":"other"}),
        json!({"guild_id":"a","id":"trigger"}),
        json!({"guild_id":"a","channel_id":"board"}),
    ] {
        probe.check(&active, &frame("MESSAGE_CREATE", payload), Skipped);
    }
    assert!(matches!(
        probe.run(&active, &foreign, vec![SEND]),
        (DispatchResult::Error(_), Unrouted)
    ));
    for wire in [
        "MESSAGE_UPDATE",
        "MESSAGE_DELETE",
        "MESSAGE_DELETE_BULK",
        "MESSAGE_REACTION_ADD",
        "MESSAGE_REACTION_REMOVE",
        "INTERACTION_CREATE",
        "CHANNEL_PINS_UPDATE",
    ] {
        probe.check(&active, &frame(wire, first.payload.clone()), Unrouted);
    }
    assert!(keys.borrow().is_empty());
}
