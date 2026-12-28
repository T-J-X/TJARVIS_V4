//! Embedded previews for synthetic MESSAGE_CREATE metadata. Assume the
//! origin was checked independently. Dispatch only records the preview.
use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_modules::translations::{
    single_route::{
        preview_single_routes, DisplayMode, RouteMapping, RouteSkip, RouteSnapshot, SingleRoute,
    },
    MessageCreate, MessageMapping,
};

const MODULE: &str = "translations-and-language-mesh";
const GUILD: &str = "guild-a";
const ES: &str = "translation:deliver:original:out:route-es";
const DE: &str = "translation:deliver:original:out:route-de";

type Preview = Result<Vec<String>, RouteSkip>;

struct Probe<'a> {
    intent: bool,
    mappings: Option<&'a [RouteMapping<'static>]>,
    seen: Cell<Option<Preview>>,
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // Metadata only. No Discord action is requested.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert_eq!(event.event_type.as_str(), "MESSAGE_CREATE");
        let guild = context.guild_id.as_deref().unwrap();
        let source = MessageCreate {
            guild_id: event.guild_id.as_deref().unwrap(),
            channel_id: event.payload["channel_id"].as_str().unwrap(),
            message_id: event.payload["id"].as_str().unwrap(),
        };
        let routes = [("route-es", "es"), ("route-de", "de")].map(|(route_id, target_language)| {
            SingleRoute {
                guild_id: GUILD,
                route_id,
                source_channel_id: "in",
                target_channel_id: "out",
                source_language: Some("en"),
                target_language,
                display: DisplayMode::Embedded,
                enabled: true,
            }
        });
        let current = self
            .mappings
            .map(|mappings| RouteSnapshot::new(guild, mappings).unwrap());
        let preview = preview_single_routes(
            guild,
            self.intent,
            source,
            &routes,
            current.as_ref(),
            |_, _, _, _| panic!("embedded previews must not consult a webhook alias"),
        )
        .map(|targets| {
            let mut keys = Vec::new();
            for target in targets {
                let route = target.route();
                assert_eq!(route.guild_id, GUILD);
                assert_eq!(route.source_channel_id, source.channel_id);
                assert_eq!(target.source_message_id(), source.message_id);
                assert_eq!(route.source_language, Some("en"));
                assert_eq!(route.target_channel_id, "out");
                assert!(matches!(route.display, DisplayMode::Embedded));
                assert!(matches!(
                    (route.route_id, route.target_language),
                    ("route-es", "es") | ("route-de", "de")
                ));
                keys.push(target.delivery_key());
            }
            keys
        });
        assert!(self.seen.replace(Some(preview)).is_none());
        DispatchResult::Dispatched
    }
}

fn observe(
    config: &CompiledRuntimeConfig,
    event: &Event,
    intent: bool,
    mappings: Option<&[RouteMapping<'static>]>,
) -> Option<Preview> {
    let probe = Probe {
        intent,
        mappings,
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
}

fn message(guild: &str, channel: &str, id: &str) -> Event {
    frame(
        "MESSAGE_CREATE",
        json!({"guild_id":guild,"channel_id":channel,"id":id}),
    )
}

#[test]
fn same_channel_pair_retries_only_the_unmapped_language_route() {
    let config = plan(rows(GUILD, 1, "live", &["active"]));
    let source = message(GUILD, "in", "original");
    let copies =
        [("route-es", "spanish"), ("route-de", "german")].map(|(route_id, target_message_id)| {
            RouteMapping {
                route_id: Some(route_id),
                mapping: MessageMapping {
                    guild_id: GUILD,
                    mesh_id: None,
                    source_channel_id: "in",
                    source_message_id: "original",
                    target_channel_id: "out",
                    target_message_id,
                },
            }
        });
    let preview =
        |mappings: &[RouteMapping<'static>]| observe(&config, &source, true, Some(mappings));
    assert_eq!(preview(&[]), Some(Ok(vec![DE.into(), ES.into()])));
    assert_eq!(preview(&copies[..1]), Some(Ok(vec![DE.into()])));
    assert_eq!(preview(&copies[1..]), Some(Ok(vec![ES.into()])));
    assert_eq!(preview(&copies), Some(Err(RouteSkip::NoTargets)));
    let next = message(GUILD, "in", "next");
    assert_eq!(
        observe(&config, &next, true, Some(&copies)),
        Some(Ok(vec![
            "translation:deliver:next:out:route-de".into(),
            "translation:deliver:next:out:route-es".into(),
        ]))
    );
    for id in ["spanish", "german"] {
        let copy = message(GUILD, "out", id);
        assert_eq!(
            observe(&config, &copy, true, Some(&copies)),
            Some(Err(RouteSkip::MappedEcho))
        );
    }
    let reverse = message(GUILD, "out", "fresh");
    assert_eq!(
        observe(&config, &reverse, true, Some(&copies)),
        Some(Err(RouteSkip::NoTargets))
    );

    // A copy arriving on the actual source channel would otherwise match
    // both routes. Even a different mesh's mapping must stop that echo.
    let echo = RouteMapping {
        route_id: None,
        mapping: MessageMapping {
            guild_id: GUILD,
            mesh_id: Some("other-mesh"),
            source_channel_id: "third",
            source_message_id: "upstream",
            target_channel_id: "in",
            target_message_id: "original",
        },
    };
    assert_eq!(preview(&[echo]), Some(Err(RouteSkip::MappedEcho)));
}

#[test]
fn a_worker_grant_never_substitutes_for_intent_mappings_or_guild_scope() {
    let mut inputs = rows(GUILD, 1, "live", &["active"]);
    let active = plan(inputs.clone());
    inputs.entitlements.retain(|row| row.module_id != MODULE);
    let locked = plan(inputs);
    assert!(locked.event_routes["MESSAGE_CREATE"]
        .iter()
        .any(|id| id == "utilities"));
    let source = message(GUILD, "in", "original");
    assert_eq!(observe(&locked, &source, true, Some(&[])), None);
    assert_eq!(
        observe(&active, &source, false, Some(&[])),
        Some(Err(RouteSkip::MessageContentRequired))
    );
    assert_eq!(
        observe(&active, &source, true, None),
        Some(Err(RouteSkip::MappingsUnavailable))
    );
    let foreign = message("guild-b", "in", "original");
    assert_eq!(observe(&active, &foreign, true, Some(&[])), None);
    let other = plan(rows("guild-b", 1, "live", &["active"]));
    assert_eq!(
        observe(&other, &foreign, true, Some(&[])),
        Some(Err(RouteSkip::ScopeMismatch))
    );
}
