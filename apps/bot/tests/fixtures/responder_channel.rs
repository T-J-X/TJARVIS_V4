//! Synthetic, independently confirmed complete human messages. No response or reservation.
use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_modules::auto_responder::{
    channel::{match_in_channel, ChannelScope},
    MatchOutcome::{self, Ineligible, Matched},
    MessageEvent, MessageSource, TriggerContext, TriggerGroup, TriggerRule,
};

const MODULE: &str = "auto-responder-and-triggers";
const MARKER: &str = "fixture-marker";
const LOCAL: ChannelScope<'static> = ChannelScope {
    guild_id: "a",
    group_id: "group",
    trigger_id: "literal",
    channel_id: "room-A",
    ignored_channel_ids: &["room-a"],
};

struct Probe<'a> {
    scopes: &'a [ChannelScope<'a>],
    action: &'a str,
    observed: Cell<Option<(MatchOutcome, usize)>>,
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let guild_id = context.guild_id.as_deref().unwrap();
        let mut reads = 0;
        let outcome = match_in_channel(
            TriggerContext {
                trusted_guild_id: guild_id,
                module_enabled: true,
                message_content_intent: Some(true),
            },
            TriggerGroup {
                guild_id,
                id: "group",
                enabled: true,
            },
            TriggerRule {
                guild_id,
                id: "literal",
                group_id: "group",
                enabled: true,
                trigger_type: "exact",
                pattern: MARKER,
                response_type: self.action,
                cooldown_seconds: 5,
            },
            MessageEvent {
                guild_id: event.guild_id.as_deref().unwrap(),
                event_type: event.event_type.as_str(),
                source: MessageSource::OriginalHuman,
                content_complete: true,
            },
            event.payload["channel_id"].as_str().unwrap_or_default(),
            self.scopes,
            || {
                reads += 1;
                event.payload["content"].as_str()
            },
        );
        assert!(self.observed.replace(Some((outcome, reads))).is_none());
        DispatchResult::Dispatched
    }
}

#[track_caller]
fn check(
    config: &CompiledRuntimeConfig,
    event: &Event,
    scopes: &[ChannelScope<'_>],
    action: &str,
    expected: Option<(MatchOutcome, usize)>,
) {
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let probe = Probe {
        scopes,
        action,
        observed: Cell::new(None),
    };
    let result = dispatch_compiled(config, &probe, event, &context);
    assert_eq!(probe.observed.take(), expected);
    assert!(matches!(
        (result, expected),
        (DispatchResult::Dispatched, Some(_)) | (DispatchResult::Ignored, None)
    ));
}

#[test]
fn matching_message_ids_never_transfer_channel_or_guild_clearance() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let other = plan(rows("b", 1, "live", &["active"]));
    let foreign = ChannelScope {
        guild_id: "b",
        ..LOCAL
    };
    let ignored = ChannelScope {
        ignored_channel_ids: &["room-A"],
        ..LOCAL
    };
    let blocked = Some((Ineligible, 0));
    let allowed = Some((Matched, 1));
    for wire in ["MESSAGE_CREATE", "MESSAGE_UPDATE"] {
        let message = |guild: &str, channel: &str| {
            frame(
                wire,
                json!({
                    "guild_id": guild, "channel_id": channel, "id": "same-message", "content": MARKER
                }),
            )
        };
        let original = message("a", "room-A");
        let changed = message("a", "room-B");
        assert!(original.dedupe_key == changed.dedupe_key);
        check(&active, &original, &[LOCAL], "text", allowed);
        check(&active, &changed, &[LOCAL], "text", blocked);
        let missing = frame(
            wire,
            json!({"guild_id": "a", "id": "room-A", "content": MARKER}),
        );
        check(&active, &missing, &[LOCAL], "text", blocked);
        check(&active, &original, &[ignored], "text", blocked);
        check(&active, &original, &[LOCAL, ignored], "text", blocked);
        check(&active, &original, &[ignored, LOCAL], "text", blocked);
        check(&active, &original, &[], "text", blocked);
        for protected in ["dm", "delete"] {
            check(&active, &original, &[LOCAL], protected, blocked);
        }
        check(&locked, &original, &[LOCAL], "text", None);
        let peer = message("b", "room-A");
        check(&other, &peer, &[LOCAL], "text", blocked);
        check(&other, &peer, &[foreign], "text", allowed);
    }
}
