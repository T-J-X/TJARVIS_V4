//! Synthetic guild receipts and recorded native copy addresses. Only fresh
//! plans are exercised. Neither the receipt nor the alias authenticates a
//! person, the original sender or the historical owner of a copy.
use super::{
    at, dispatch_compiled, json, projected, receipt,
    receipt_route::{relay, ALIAS},
    sku_mesh::check_viewer,
    Cell, CompiledRuntimeConfig, DispatchContext, DispatchResult, GuildReceipt,
    NormalizedGatewayEvent as Event, PlanOnly, RawGatewayEvent, ReceiptState, Recorder, Resolved,
    RuntimeConfigCompilerService, A, B, TRANSLATIONS as MODULE, WIRE,
};
use tjarvis_db::runtime_config::ModuleSettingRow;
use tjarvis_discord::gateway::{Capability, Dispatcher};
use tjarvis_modules::translations::{
    mapped_changes::{ChangeKind, MessageChange},
    single_route::{
        changes::{plan_route_change, RouteCopyTarget},
        DisplayMode, RouteMapping, RouteSkip, RouteSnapshot, SingleRoute,
    },
    MessageMapping,
};
use tjarvis_webhooks::{WebhookAlias, WebhookAliasId};

const RECORDED_ALIAS: &str = "alias-es";
const CHANGES: [(&str, ChangeKind); 2] = [
    ("MESSAGE_UPDATE", ChangeKind::Update),
    ("MESSAGE_DELETE", ChangeKind::Delete),
];

fn frame(guild: &str, wire: &str, channel: &str, id: &str) -> (Event, DispatchContext) {
    let raw = json!({"op":0,"t":wire,"s":1,"d":{"guild_id":guild,"channel_id":channel,"id":id}});
    let event = Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap();
    let context = DispatchContext {
        guild_id: Some(guild.into()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    (event, context)
}

fn fresh(
    guild: &str,
    evidence: GuildReceipt<'_>,
    now: u64,
    deployment: &str,
) -> CompiledRuntimeConfig {
    let mut input = projected(guild, &[evidence], at(now));
    input
        .guild_modules
        .iter_mut()
        .find(|m| m.module_id == MODULE)
        .unwrap()
        .state = deployment.into();
    // Only this module changes subscriptions. Utilities retains its own
    // explicit grant and the original MESSAGE_CREATE input.
    input
        .module_settings
        .retain(|row| row.module_id != MODULE || row.setting_key != "route:MESSAGE_CREATE");
    input
        .module_settings
        .extend(CHANGES.map(|(wire, _)| ModuleSettingRow {
            guild_id: guild.into(),
            module_id: MODULE.into(),
            setting_key: format!("route:{wire}"),
            setting_value: "true".into(),
        }));
    let plan = RuntimeConfigCompilerService::new(Resolved(&input), PlanOnly)
        .plan(guild)
        .unwrap();
    let config: CompiledRuntimeConfig = serde_json::from_str(&plan.compiled_config).unwrap();
    assert_eq!(config.guild_id, guild);
    assert_eq!(config.event_routes[WIRE], ["utilities"]);
    config
}

fn spanish(guild: &str, enabled: bool) -> WebhookAlias {
    WebhookAlias {
        id: WebhookAliasId::new(RECORDED_ALIAS),
        ..relay(guild, enabled)
    }
}

fn records() -> RouteSnapshot<'static> {
    // Match receipt_route's original and channel pair. German is pending.
    let recorded = RouteMapping {
        route_id: Some("route-es"),
        mapping: MessageMapping {
            guild_id: A,
            mesh_id: None,
            source_channel_id: "in",
            source_message_id: "original",
            target_channel_id: "out",
            target_message_id: "copy",
        },
    };
    RouteSnapshot::new(A, &[recorded]).unwrap()
}

#[derive(Clone, Copy)]
enum Sample {
    Original,
    UnknownOrigin,
    MissingIntent,
    RecordedCopy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Observation {
    NotRouted,
    Unverified,
    Skipped(RouteSkip),
    Selected(ChangeKind),
}

struct Probe<'a> {
    current: Option<&'a RouteSnapshot<'static>>,
    sample: Sample,
    aliases: &'a [WebhookAlias],
    callbacks: Cell<usize>,
    lookups: Cell<usize>,
    seen: Cell<Observation>,
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // Address selection only. No Discord operation.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        self.callbacks.set(self.callbacks.get() + 1);
        if matches!(self.sample, Sample::UnknownOrigin) {
            self.seen.set(Observation::Unverified);
            return DispatchResult::Ignored;
        }
        let change = MessageChange {
            guild_id: event.guild_id.as_deref().unwrap(),
            channel_id: event.payload["channel_id"].as_str().unwrap(),
            message_id: event.payload["id"].as_str().unwrap(),
            kind: match event.event_type.as_str() {
                "MESSAGE_UPDATE" => ChangeKind::Update,
                "MESSAGE_DELETE" => ChangeKind::Delete,
                _ => panic!("unexpected change dispatch"),
            },
        };
        let pending = SingleRoute {
            guild_id: A,
            route_id: "route-de",
            source_channel_id: "in",
            target_channel_id: "out",
            source_language: Some("en"),
            target_language: "de",
            display: DisplayMode::WebhookNative { alias_id: ALIAS },
            enabled: true,
        };
        let recorded = SingleRoute {
            route_id: "route-es",
            target_language: "es",
            display: DisplayMode::WebhookNative {
                alias_id: RECORDED_ALIAS,
            },
            ..pending
        };
        let selected = plan_route_change(
            context.guild_id.as_deref().unwrap(),
            !matches!(self.sample, Sample::MissingIntent),
            change,
            &[pending, recorded],
            self.current,
            |guild, alias_id, module, target| {
                self.lookups.set(self.lookups.get() + 1);
                assert!((guild, alias_id, module, target) == (A, RECORDED_ALIAS, MODULE, "out"));
                let [alias] = self.aliases else { return false };
                alias.matches_delivery_scope(guild, alias_id, module, target)
            },
        );
        match selected {
            Ok(copies) => {
                assert_eq!(
                    copies,
                    [RouteCopyTarget {
                        guild_id: A,
                        route_id: "route-es",
                        source_channel_id: "in",
                        source_message_id: "original",
                        target_channel_id: "out",
                        target_message_id: "copy",
                        kind: change.kind,
                    }]
                );
                self.seen.set(Observation::Selected(change.kind));
                DispatchResult::Dispatched
            }
            Err(reason) => {
                self.seen.set(Observation::Skipped(reason));
                DispatchResult::Ignored
            }
        }
    }
}

fn observe(
    config: &CompiledRuntimeConfig,
    guild: &str,
    wire: &str,
    current: Option<&RouteSnapshot<'static>>,
    sample: Sample,
    aliases: &[WebhookAlias],
) -> (Observation, usize, usize) {
    let (channel, message) = match sample {
        Sample::RecordedCopy => ("out", "copy"),
        _ => ("in", "original"),
    };
    let (event, context) = frame(guild, wire, channel, message);
    let probe = Probe {
        current,
        sample,
        aliases,
        callbacks: Cell::new(0),
        lookups: Cell::new(0),
        seen: Cell::new(Observation::NotRouted),
    };
    let result = dispatch_compiled(config, &probe, &event, &context);
    let seen = probe.seen.get();
    if guild != config.guild_id {
        assert!(matches!(result, DispatchResult::Error(_)));
    } else if matches!(seen, Observation::Selected(_)) {
        assert!(matches!(result, DispatchResult::Dispatched));
    } else {
        assert!(matches!(result, DispatchResult::Ignored));
    }
    if guild == config.guild_id {
        let utilities = Recorder("utilities", Cell::new(0));
        let result = dispatch_compiled(config, &utilities, &event, &context);
        let create = wire == WIRE;
        assert_eq!(utilities.1.get(), usize::from(create));
        assert!(matches!(
            (create, result),
            (true, DispatchResult::Dispatched) | (false, DispatchResult::Ignored)
        ));
    }
    (seen, probe.callbacks.get(), probe.lookups.get())
}

#[test]
fn fresh_grant_controls_recorded_native_changes_independently_of_view() {
    let active = receipt("synthetic-current", 10, 40);
    let revoked = GuildReceipt {
        state: ReceiptState::Deleted,
        ..active
    };
    let current = records();
    let aliases = [spanish(A, true)];
    // Deletion at the same instant and expiry at the exclusive endpoint
    // are independent. A disabled module can still hold a valid grant.
    for (guild, row, now, deployment, locked) in [
        (A, active, 20, "live", false),
        (A, revoked, 20, "live", true),
        (A, active, 39, "live", false),
        (A, active, 40, "live", true),
        (B, active, 20, "live", true),
        (A, active, 20, "disabled", false),
    ] {
        let config = fresh(guild, row, now, deployment);
        let entry = config
            .compiled_modules
            .iter()
            .find(|m| m.module_id == MODULE)
            .unwrap();
        let allowed = !locked && deployment == "live";
        assert_eq!(entry.locked_by_entitlement, locked);
        assert_eq!(entry.enabled, allowed);
        assert_eq!(
            config.disabled_modules.iter().any(|id| id == MODULE),
            deployment == "disabled"
        );
        assert_eq!(
            observe(
                &config,
                guild,
                WIRE,
                Some(&current),
                Sample::Original,
                &aliases
            ),
            (Observation::NotRouted, 0, 0)
        );
        for (wire, _) in CHANGES {
            assert_eq!(entry.event_routes.iter().any(|name| name == wire), allowed);
            if allowed {
                assert_eq!(config.event_routes[wire], [MODULE]);
            } else {
                assert!(!config.event_routes.contains_key(wire));
            }
        }
        for viewer in [false, true] {
            check_viewer(viewer);
            for (wire, kind) in CHANGES {
                let expected = if allowed {
                    (Observation::Selected(kind), 1, 1)
                } else {
                    (Observation::NotRouted, 0, 0)
                };
                assert_eq!(
                    observe(
                        &config,
                        guild,
                        wire,
                        Some(&current),
                        Sample::Original,
                        &aliases
                    ),
                    expected
                );
            }
        }
    }
}

#[test]
fn a_live_grant_cannot_substitute_for_guild_origin_intent_or_alias() {
    use Observation::{NotRouted, Selected, Skipped, Unverified};
    use Sample::{MissingIntent, Original, RecordedCopy, UnknownOrigin};
    let config = fresh(A, receipt("synthetic-current", 10, 40), 20, "live");
    let current = records();
    let empty = RouteSnapshot::new(A, &[]).unwrap();
    let valid = [spanish(A, true)];
    for (wire, kind) in CHANGES {
        let check = |sample, aliases: &[WebhookAlias]| {
            observe(&config, A, wire, Some(&current), sample, aliases)
        };
        assert_eq!(
            observe(&config, B, wire, Some(&current), Original, &valid),
            (NotRouted, 0, 0)
        );
        assert_eq!(check(UnknownOrigin, &valid), (Unverified, 1, 0));
        assert_eq!(
            check(MissingIntent, &valid),
            (Skipped(RouteSkip::MessageContentRequired), 1, 0)
        );
        assert_eq!(
            check(RecordedCopy, &valid),
            (Skipped(RouteSkip::MappedEcho), 1, 0)
        );
        assert_eq!(
            observe(&config, A, wire, None, Original, &valid),
            (Skipped(RouteSkip::MappingsUnavailable), 1, 0)
        );
        assert_eq!(
            observe(&config, A, wire, Some(&empty), Original, &valid),
            (Skipped(RouteSkip::NoTargets), 1, 0)
        );
        let moved = WebhookAlias {
            target_channel_id: "elsewhere".into(),
            ..spanish(A, true)
        };
        for aliases in [
            vec![],
            vec![spanish(A, false)],
            vec![spanish(B, true)],
            vec![moved],
            vec![relay(A, true)],
            vec![spanish(A, true), spanish(A, false)],
        ] {
            assert_eq!(
                check(Original, &aliases),
                (Skipped(RouteSkip::NoTargets), 1, 1)
            );
        }
        assert_eq!(check(Original, &valid), (Selected(kind), 1, 1));
    }
}
