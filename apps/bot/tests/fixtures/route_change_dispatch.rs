//! Synthetic copy addresses only. The caller verifies origin, access and
//! mapping freshness. No message content, provider call or delivery.
use super::{
    dispatch_compiled, exercise, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, Subscribed,
};
use tjarvis_modules::translations::{
    mapped_changes::{ChangeKind, MessageChange},
    single_route::{
        changes::{plan_route_change, RouteCopyTarget},
        DisplayMode, RouteMapping, RouteSkip, RouteSnapshot, SingleRoute,
    },
    MessageMapping,
};

const MODULE: &str = "translations-and-language-mesh";
type Selection = Result<Vec<RouteCopyTarget<'static>>, RouteSkip>;

struct Probe<'a> {
    current: &'a RouteSnapshot<'static>,
    intent: bool,
    seen: Cell<Option<Selection>>,
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // Metadata only.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let guild = context.guild_id.as_deref().unwrap();
        let change = MessageChange {
            guild_id: event.guild_id.as_deref().unwrap(),
            channel_id: event.payload["channel_id"].as_str().unwrap(),
            message_id: event.payload["id"].as_str().unwrap(),
            kind: match event.event_type.as_str() {
                "MESSAGE_UPDATE" => ChangeKind::Update,
                "MESSAGE_DELETE" => ChangeKind::Delete,
                _ => panic!("unexpected wire in a changes-only plan"),
            },
        };
        let routes =
            [("route-es", "es"), ("route-de", "de")].map(|(route_id, language)| SingleRoute {
                guild_id: guild,
                route_id,
                source_channel_id: "in",
                target_channel_id: "out",
                source_language: Some("en"),
                target_language: language,
                display: DisplayMode::Embedded,
                enabled: true,
            });
        let result = plan_route_change(
            guild,
            self.intent,
            change,
            &routes,
            Some(self.current),
            |_, _, _, _| panic!("embedded copies need no alias lookup"),
        );
        assert!(self.seen.replace(Some(result)).is_none());
        DispatchResult::Dispatched
    }
}

#[test]
fn edits_and_deletes_require_the_original_guild_grant_intent_and_recorded_copy() {
    // Keep normal create traffic for other modules, but exclude it from this probe.
    let changes = |guild: &str| {
        let mut input = rows(guild, 1, "live", &["active"]);
        input
            .module_settings
            .retain(|s| s.module_id != MODULE || s.setting_key != "route:MESSAGE_CREATE");
        input
    };
    let a = plan(changes("a"));
    let b = plan(changes("b"));
    let mut revoked = changes("a");
    revoked.entitlements.retain(|g| g.module_id != MODULE);
    let locked = plan(revoked);

    // The second language has a copy only for a neighboring original.
    let records = [
        ("route-es", "post", "copy"),
        ("route-de", "post-next", "neighbor"),
    ]
    .map(|(route, source, target)| RouteMapping {
        route_id: Some(route),
        mapping: MessageMapping {
            guild_id: "a",
            mesh_id: None,
            source_channel_id: "in",
            source_message_id: source,
            target_channel_id: "out",
            target_message_id: target,
        },
    });
    let current = RouteSnapshot::new("a", &records).unwrap();
    let observe = |config: &CompiledRuntimeConfig, event: &Event, intent| {
        let probe = Probe {
            current: &current,
            intent,
            seen: Cell::new(None),
        };
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![],
        };
        let result = dispatch_compiled(config, &probe, event, &context);
        let seen = probe.seen.take();
        if event.guild_id != context.guild_id {
            assert!(matches!(result, DispatchResult::Error(_)));
            assert!(seen.is_none());
        } else {
            assert!(matches!(
                (&seen, result),
                (Some(_), DispatchResult::Dispatched) | (None, DispatchResult::Ignored)
            ));
        }
        seen
    };
    let message = |wire: &str, guild: &str, channel: &str, id: &str| {
        frame(wire, json!({"guild_id":guild,"channel_id":channel,"id":id}))
    };
    let create = message("MESSAGE_CREATE", "a", "in", "post");
    assert_eq!(observe(&a, &create, true), None);
    exercise(&locked, "utilities", &create, "a", Subscribed);

    for (wire, kind) in [
        ("MESSAGE_UPDATE", ChangeKind::Update),
        ("MESSAGE_DELETE", ChangeKind::Delete),
    ] {
        let post = message(wire, "a", "in", "post");
        let expected = RouteCopyTarget {
            guild_id: "a",
            route_id: "route-es",
            source_channel_id: "in",
            source_message_id: "post",
            target_channel_id: "out",
            target_message_id: "copy",
            kind,
        };
        assert_eq!(observe(&a, &post, true), Some(Ok(vec![expected])));
        assert_eq!(observe(&locked, &post, true), None);
        let denied = Some(Err(RouteSkip::MessageContentRequired));
        assert_eq!(observe(&a, &post, false), denied);
        let echo = message(wire, "a", "out", "copy");
        assert_eq!(observe(&a, &echo, true), Some(Err(RouteSkip::MappedEcho)));
        let other = message(wire, "b", "in", "post");
        assert_eq!(observe(&a, &other, true), None);
        assert_eq!(
            observe(&b, &other, true),
            Some(Err(RouteSkip::ScopeMismatch))
        );
    }
}
