use std::cell::Cell;

use serde_json::json;
use tjarvis_bot::gateway::dispatch_compiled;
use tjarvis_core::{
    CompiledRuntimeConfig, EntitlementInput, GuildModuleInput, ModuleDeploymentState,
    ModuleSettingInput, RawCompilerInput, RuntimeConfigCompiler,
};
use tjarvis_discord::gateway::{
    event::RawGatewayEvent, Capability, DispatchContext, DispatchResult, Dispatcher,
    NormalizedGatewayEvent, NormalizedGatewayEventType,
};

fn runtime(module: &str, route: &str) -> CompiledRuntimeConfig {
    RuntimeConfigCompiler
        .compile(RawCompilerInput {
            guild_id: "guild-a".into(),
            version: 1,
            guild_modules: vec![GuildModuleInput {
                guild_id: "guild-a".into(),
                module_id: module.into(),
                state: ModuleDeploymentState::Live,
            }],
            module_settings: vec![ModuleSettingInput {
                module_id: module.into(),
                feature_key: format!("route:{route}"),
                feature_value: "true".into(),
            }],
            entitlements: vec![EntitlementInput {
                module_id: module.into(),
                entitlement_type: "fixture".into(),
                state: "active".into(),
            }],
        })
        .unwrap()
}

fn frame(wire: &str) -> (NormalizedGatewayEvent, DispatchContext) {
    let raw = RawGatewayEvent::from_json_str(
        &json!({"op":0, "t":wire, "s":7, "d":{"guild_id":"guild-a"}}).to_string(),
    )
    .unwrap();
    let event = NormalizedGatewayEvent::from_raw(raw).unwrap();
    let context = DispatchContext {
        guild_id: event.guild_id.clone(),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    (event, context)
}

struct Rejected(Option<&'static str>);

impl Dispatcher for Rejected {
    fn module_id(&self) -> &'static str {
        self.0
            .expect("tenant validation must precede handler selection")
    }

    fn required_capabilities(&self) -> &[Capability] {
        panic!("must verify the subscription before consulting capabilities")
    }

    fn dispatch(&self, _: &NormalizedGatewayEvent, _: &DispatchContext) -> DispatchResult {
        panic!("unexpected module dispatch")
    }
}

#[test]
fn mismatched_plans_contexts_and_frames_cannot_consult_a_handler() {
    let (event, mut context) = frame("MESSAGE_CREATE");
    let mut config = runtime("utilities", "MESSAGE_CREATE");
    let no_module = Rejected(None);
    config.guild_id = "guild-b".into();
    dispatch_compiled(&config, &no_module, &event, &context);
    config.guild_id = "guild-a".into();
    context.guild_id = Some("guild-b".into());
    dispatch_compiled(&config, &no_module, &event, &context);
    context.guild_id = None;
    dispatch_compiled(&config, &no_module, &event, &context);
    context.guild_id = event.guild_id.clone();
    let mut forged = event.clone();
    forged.payload["guild_id"] = json!("guild-b");
    dispatch_compiled(&config, &no_module, &forged, &context);
    let mut control = event.clone();
    control.source_op = 10;
    dispatch_compiled(&config, &no_module, &control, &context);

    let mut guild = frame("GUILD_UPDATE").0;
    guild.event_type = NormalizedGatewayEventType::Unknown("GUILD_UPDATE".into());
    let config = runtime("server-management-and-automation", "GUILD_UPDATE");
    dispatch_compiled(&config, &no_module, &guild, &context);
}

#[test]
fn scheduled_event_deletion_is_sync_only_even_with_a_compiled_route() {
    let wire = "GUILD_SCHEDULED_EVENT_DELETE";
    let config = runtime("events", wire);
    assert_eq!(config.event_routes[wire], ["events"]);
    let (event, context) = frame(wire);
    assert!(tjarvis_discord::incremental_plan("guild-a", &event).is_some());
    let result = dispatch_compiled(&config, &Rejected(None), &event, &context);
    assert!(matches!(result, DispatchResult::Ignored));
}

#[test]
fn only_declared_discord_events_with_exact_subscriptions_reach_module_checks() {
    for (module, wire, subscription) in [
        ("utilities", "MESSAGE_UPDATE", "MESSAGE_UPDATE"),
        ("utilities", "MESSAGE_CREATE", "message_create"),
        ("utilities", "message_create", "message_create"),
        ("utilities", "MESSAGE_CREATE", "MESSAGE_CREATE "),
        ("time-capsule", "TIMER_TICK", "TIMER_TICK"),
        ("activity-and-audit-logging", "AUDIT_LOG", "AUDIT_LOG"),
        (
            "activity-and-audit-logging",
            "AUDIT_LOG_ENTRY",
            "AUDIT_LOG_ENTRY",
        ),
        (
            "voice-features",
            "GUILD_VOICE_STATE_UPDATE",
            "GUILD_VOICE_STATE_UPDATE",
        ),
        ("utilities", "FUTURE_EVENT", "FUTURE_EVENT"),
        ("music", "VOICE_STATE_UPDATE", "VOICE_STATE_UPDATE"),
        ("unknown", "MESSAGE_CREATE", "MESSAGE_CREATE"),
    ] {
        let config = runtime(module, subscription);
        let (event, context) = frame(wire);
        let result = dispatch_compiled(&config, &Rejected(Some(module)), &event, &context);
        assert!(matches!(result, DispatchResult::Ignored), "{module} {wire}");
    }
}

const MODULE: &str = "utilities";
const EVENT: &str = "MESSAGE_CREATE";
const FLAG: &str = "utilities.route:MESSAGE_CREATE";

struct Utilities(Cell<usize>);

impl Dispatcher for Utilities {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        static REQUIRED: [Capability; 1] = [Capability::DiscordMessagesSend];
        &REQUIRED
    }

    fn dispatch(&self, _: &NormalizedGatewayEvent, _: &DispatchContext) -> DispatchResult {
        self.0.set(self.0.get() + 1);
        DispatchResult::Dispatched
    }
}

fn probe(config: &CompiledRuntimeConfig, capabilities: Vec<Capability>) -> (DispatchResult, usize) {
    let dispatcher = Utilities(Cell::new(0));
    let (event, mut context) = frame(EVENT);
    context.capabilities = capabilities;
    let result = dispatch_compiled(config, &dispatcher, &event, &context);
    (result, dispatcher.0.get())
}

#[test]
fn compiled_dispatch_checks_the_envelope_before_selecting_a_handler() {
    let config = runtime(MODULE, EVENT);
    for (shard, sequence) in [(None, None), (Some([0, 2]), Some(0))] {
        let mut event = NormalizedGatewayEvent::from_raw(RawGatewayEvent {
            op: 0,
            event_type: Some(EVENT.into()),
            sequence,
            shard,
            d: json!({"guild_id": "guild-a"}),
        })
        .unwrap();
        let context = DispatchContext {
            guild_id: Some("guild-a".into()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![Capability::DiscordMessagesSend],
        };
        let handler = Utilities(Cell::new(0));
        let result = dispatch_compiled(&config, &handler, &event, &context);
        assert!(matches!(result, DispatchResult::Dispatched));
        assert_eq!(handler.0.get(), 1);
        for op in [-1, 1, 10, 11] {
            event.source_op = op;
            let result = dispatch_compiled(&config, &Rejected(None), &event, &context);
            assert!(matches!(result, DispatchResult::Ignored));
        }
    }
    let (mut event, mut context) = frame(EVENT);
    event.source_shard = Some(0);
    for (shard, sequence) in [
        (Some(1), Some(7)),
        (Some(0), Some(6)),
        (Some(0), Some(8)),
        (Some(1), None),
        (None, Some(6)),
    ] {
        context.shard_id = shard;
        context.event_sequence = sequence;
        let result = dispatch_compiled(&config, &Rejected(None), &event, &context);
        assert!(matches!(result, DispatchResult::Error(_)));
    }
}

#[test]
fn consistent_subscription_still_requires_the_dispatchers_capability() {
    let config = runtime(MODULE, EVENT);
    assert!(matches!(
        probe(&config, vec![Capability::DiscordMessagesSend]),
        (DispatchResult::Dispatched, 1)
    ));
    assert!(matches!(
        probe(&config, vec![]),
        (DispatchResult::BlockedByCapability, 0)
    ));
}

#[track_caller]
fn rejects(change: impl FnOnce(&mut CompiledRuntimeConfig)) {
    let mut config = runtime(MODULE, EVENT);
    change(&mut config);
    let outcome = probe(&config, vec![Capability::DiscordMessagesSend]);
    assert!(
        matches!(
            outcome,
            (DispatchResult::Ignored | DispatchResult::Error(_), 0)
        ),
        "inconsistent snapshot reached dispatch: {outcome:?}"
    );
}

#[test]
fn module_status_must_be_unambiguous_in_both_views() {
    rejects(|c| c.version = 0);
    rejects(|c| c.compiled_modules.clear());
    rejects(|c| c.compiled_modules.push(c.compiled_modules[0].clone()));
    rejects(|c| c.compiled_modules[0].enabled = false);
    rejects(|c| c.compiled_modules[0].locked_by_entitlement = true);
    rejects(|c| c.enabled_modules.clear());
    rejects(|c| c.enabled_modules.push(MODULE.into()));
    rejects(|c| c.disabled_modules.push(MODULE.into()));
    rejects(|c| c.entitlement_locked_modules.push(MODULE.into()));
}

#[test]
fn subscriber_route_and_flag_must_agree_in_both_views() {
    rejects(|c| c.event_routes.clear());
    rejects(|c| c.event_routes.get_mut(EVENT).unwrap().clear());
    rejects(|c| c.event_routes.get_mut(EVENT).unwrap().push(MODULE.into()));
    rejects(|c| c.compiled_modules[0].event_routes.clear());
    rejects(|c| c.compiled_modules[0].event_routes.push(EVENT.into()));
    rejects(|c| c.feature_flags.clear());
    rejects(|c| *c.feature_flags.get_mut(FLAG).unwrap() = false);
    rejects(|c| c.compiled_modules[0].feature_flags.clear());
    rejects(|c| *c.compiled_modules[0].feature_flags.get_mut(FLAG).unwrap() = false);
}

#[test]
fn ambiguous_wire_fields_cannot_reach_a_matching_compiled_handler() {
    let config = runtime(MODULE, EVENT);
    let dispatcher = Utilities(Cell::new(0));
    let deliver = |members: &str| {
        // Keep duplicate keys intact until the wire decoder sees them.
        let input = format!(r#"{{"op":0,"t":"MESSAGE_CREATE","s":7,"d":{{{members}}}}}"#);
        RawGatewayEvent::from_json_str(&input).map(|raw| {
            let event = NormalizedGatewayEvent::from_raw(raw).unwrap();
            let context = DispatchContext {
                guild_id: Some("guild-a".into()),
                shard_id: event.source_shard,
                event_sequence: event.sequence,
                capabilities: vec![Capability::DiscordMessagesSend],
            };
            dispatch_compiled(&config, &dispatcher, &event, &context)
        })
    };

    for members in [
        r#""guild_id":"guild-b","guild_id":"guild-a""#,
        r#""guild_id":"guild-a","guild_id":"guild-b""#,
        r#""guild_id":null,"guild\u005fid":"guild-a""#,
        r#""id":"message-b","id":"message-a","guild_id":"guild-a""#,
        r#""id":"message-a","guild_id":"guild-a","content":null,"content":"synthetic""#,
        r#""id":"message-a","guild_id":"guild-a","content":"synthetic","con\u0074ent":null"#,
    ] {
        let result = deliver(members);
        assert_eq!(dispatcher.0.get(), 0);
        assert!(result.is_err());
    }
    assert!(matches!(
        deliver(r#""id":"message-a","guild_id":"guild-a","content":"synthetic""#),
        Ok(DispatchResult::Dispatched)
    ));
    assert_eq!(dispatcher.0.get(), 1);
}
