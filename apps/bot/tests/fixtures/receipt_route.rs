//! Fresh synthetic guild receipts through a one-way native route preview.
//! The caller supplies origin and intent. No sender authentication, content,
//! provider, webhook send, quota reservation or cached-plan invalidation.

use super::{
    at, dispatch_compiled, json, projected, receipt, Cell, CompiledRuntimeConfig, DispatchContext,
    DispatchResult, GuildReceipt, NormalizedGatewayEvent as Event, PlanOnly, RawGatewayEvent,
    ReceiptState, Recorder, Resolved, RuntimeConfigCompilerService, A, B, TRANSLATIONS as MODULE,
    WIRE,
};
use tjarvis_auth::{
    evaluate_permission, AuthoritySource, PermissionDecisionContext, PermissionDecisionRequest,
    PermissionGrant, PermissionLevel, PermissionScope,
};
use tjarvis_discord::gateway::{Capability, Dispatcher};
use tjarvis_modules::translations::{
    language_check::{
        CheckContext, DirectionStatus, LanguageCheck, LanguageInventory, ReportedDirection,
        SourceObservation, TestState,
    },
    single_route::{
        preview_single_routes, DisplayMode, RouteMapping, RoutePreview, RouteSkip, RouteSnapshot,
        SingleRoute,
    },
    MessageCreate, MessageMapping,
};
use tjarvis_webhooks::{WebhookAlias, WebhookAliasId, WebhookAliasScope};

pub(super) const ALIAS: &str = "alias-de";

fn fresh(
    guild: &str,
    state: ReceiptState,
    deployment: &str,
    utilities: bool,
) -> CompiledRuntimeConfig {
    fresh_at(guild, state, deployment, utilities, 20)
}

fn fresh_at(
    guild: &str,
    state: ReceiptState,
    deployment: &str,
    utilities: bool,
    now: u64,
) -> CompiledRuntimeConfig {
    let snapshot = GuildReceipt {
        state,
        ..receipt("synthetic-current", 10, 40)
    };
    let mut input = projected(guild, &[snapshot], at(now));
    input
        .guild_modules
        .iter_mut()
        .find(|m| m.module_id == MODULE)
        .unwrap()
        .state = deployment.into();
    if !utilities {
        input
            .entitlements
            .retain(|row| row.module_id != "utilities");
    }
    let plan = RuntimeConfigCompilerService::new(Resolved(&input), PlanOnly)
        .plan(guild)
        .unwrap();
    let config: CompiledRuntimeConfig = serde_json::from_str(&plan.compiled_config).unwrap();
    assert_eq!(config.guild_id, guild);
    // Disabled with a valid grant and live without a grant both suppress
    // dispatch, but they must retain different diagnostics.
    let entry = config
        .compiled_modules
        .iter()
        .find(|row| row.module_id == MODULE)
        .unwrap();
    assert_eq!(
        entry.locked_by_entitlement,
        guild != A || state != ReceiptState::Active || !(10..40).contains(&now)
    );
    assert_eq!(
        config.disabled_modules.iter().any(|id| id == MODULE),
        deployment == "disabled"
    );
    assert_eq!(
        config.enabled_modules.iter().any(|id| id == "utilities"),
        utilities
    );
    config
}

pub(super) fn relay(guild: &str, enabled: bool) -> WebhookAlias {
    WebhookAlias::new(
        WebhookAliasId::new(ALIAS),
        guild,
        "Synthetic relay",
        "fixture-ref",
        "out",
        WebhookAliasScope::with_module_and_channel(MODULE, "out"),
        enabled,
    )
}

#[derive(Clone, Copy)]
enum Sample {
    Original,
    UnknownOrigin,
    MissingIntent,
    RecordedCopy,
    RecordedMesh(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Observation {
    NotRouted,
    Unverified,
    Skipped(RouteSkip),
    NativePreview,
}

struct Native<'a> {
    sample: Sample,
    aliases: &'a [WebhookAlias],
    inspect_source: Option<&'a dyn Fn(RoutePreview<'_>)>,
    lookups: Cell<usize>,
    seen: Cell<Observation>,
}

impl Dispatcher for Native<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // A metadata preview requests no Discord action.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert_eq!(self.seen.get(), Observation::NotRouted);
        assert_eq!(event.event_type.as_str(), WIRE);
        if matches!(self.sample, Sample::UnknownOrigin) {
            self.seen.set(Observation::Unverified);
            return DispatchResult::Ignored;
        }

        let source = MessageCreate {
            guild_id: event.guild_id.as_deref().unwrap(),
            channel_id: event.payload["channel_id"].as_str().unwrap(),
            message_id: event.payload["id"].as_str().unwrap(),
        };
        // Two native routes share a channel pair. Only German is pending.
        let routes = [("route-es", "es", "alias-es"), ("route-de", "de", ALIAS)].map(
            |(route_id, language, alias_id)| SingleRoute {
                guild_id: A,
                route_id,
                source_channel_id: "in",
                target_channel_id: "out",
                source_language: if route_id == "route-de" && self.inspect_source.is_some() {
                    None
                } else {
                    Some("en")
                },
                target_language: language,
                display: DisplayMode::WebhookNative { alias_id },
                enabled: true,
            },
        );
        let mapped = RouteMapping {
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
        let mut records = vec![mapped];
        if let Sample::RecordedMesh(mesh_id) = self.sample {
            records.push(RouteMapping {
                route_id: None,
                mapping: MessageMapping {
                    mesh_id: Some(mesh_id),
                    target_message_id: "mesh-copy",
                    ..mapped.mapping
                },
            });
        }
        let current = RouteSnapshot::new(A, &records).unwrap();
        let preview = preview_single_routes(
            context.guild_id.as_deref().unwrap(),
            !matches!(self.sample, Sample::MissingIntent),
            source,
            &routes,
            Some(&current),
            |guild, alias_id, module, target| {
                self.lookups.set(self.lookups.get() + 1);
                assert_eq!((guild, alias_id, module, target), (A, ALIAS, MODULE, "out"));
                // The fixture supplies the complete result of each exact lookup.
                let [alias] = self.aliases else { return false };
                alias.matches_delivery_scope(guild, alias_id, module, target)
            },
        );
        match preview {
            Ok(targets) => {
                assert_eq!(targets.len(), 1);
                let route = targets[0].route();
                assert_eq!((route.route_id, route.target_language), ("route-de", "de"));
                assert!(matches!(
                    route.display,
                    DisplayMode::WebhookNative { alias_id: ALIAS }
                ));
                assert!(targets[0].delivery_key() == "translation:deliver:original:out:route-de");
                if let Some(inspect) = self.inspect_source {
                    inspect(targets[0]);
                }
                self.seen.set(Observation::NativePreview);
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
    sample: Sample,
    aliases: &[WebhookAlias],
) -> (Observation, usize) {
    observe_route(config, guild, sample, aliases, None)
}

fn observe_route(
    config: &CompiledRuntimeConfig,
    guild: &str,
    sample: Sample,
    aliases: &[WebhookAlias],
    inspect_source: Option<&dyn Fn(RoutePreview<'_>)>,
) -> (Observation, usize) {
    let (channel, id) = match sample {
        Sample::RecordedCopy => ("out", "copy"),
        _ => ("in", "original"),
    };
    let frame =
        json!({"op":0, "s":1, "t":WIRE, "d":{"guild_id":guild, "channel_id":channel, "id":id}});
    let raw = RawGatewayEvent::from_json_str(&frame.to_string()).unwrap();
    let event = Event::from_raw(raw).unwrap();
    let context = DispatchContext {
        guild_id: Some(guild.into()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let probe = Native {
        sample,
        aliases,
        inspect_source,
        lookups: Cell::new(0),
        seen: Cell::new(Observation::NotRouted),
    };
    let outcome = dispatch_compiled(config, &probe, &event, &context);
    let seen = probe.seen.get();
    if config.guild_id != guild {
        assert!(matches!(outcome, DispatchResult::Error(_)));
        return (seen, probe.lookups.get());
    }
    if seen == Observation::NativePreview {
        assert!(matches!(outcome, DispatchResult::Dispatched));
    } else {
        assert!(matches!(outcome, DispatchResult::Ignored));
    }
    let utilities = config.enabled_modules.iter().any(|id| id == "utilities");
    for (module, enabled) in [
        ("utilities", utilities),
        ("auto-responder-and-triggers", false),
    ] {
        let recorder = Recorder(module, Cell::new(0));
        let result = dispatch_compiled(config, &recorder, &event, &context);
        assert_eq!(recorder.1.get(), usize::from(enabled));
        assert!(matches!(
            (enabled, result),
            (true, DispatchResult::Dispatched) | (false, DispatchResult::Ignored)
        ));
    }
    (seen, probe.lookups.get())
}

#[test]
fn only_a_current_guild_grant_and_live_module_reach_the_native_lookup() {
    use Observation::{NativePreview, NotRouted};
    use ReceiptState::{Active, Deleted};
    let aliases = [relay(A, true)];
    let only = fresh(A, Active, "live", false);
    assert_eq!(only.enabled_modules, [MODULE]);
    assert_eq!(
        observe(&only, A, Sample::Original, &aliases),
        (NativePreview, 1)
    );
    assert_eq!(
        observe(&only, B, Sample::Original, &aliases),
        (NotRouted, 0)
    );

    // Rebuild at the same instant with the only grant removed. No unrelated
    // module or permission decision can keep the previous route subscribed.
    let revoked = fresh(A, Deleted, "live", false);
    assert!(revoked.enabled_modules.is_empty());
    assert_eq!(
        observe(&revoked, A, Sample::Original, &aliases),
        (NotRouted, 0)
    );

    // Evaluate an independently selected viewer. No receipt field identifies a person.
    let scope = PermissionScope::Module(MODULE.into());
    let mut viewer = PermissionDecisionContext {
        authorities: vec![],
        manual_grants: vec![],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    };
    let permitted = |context: &PermissionDecisionContext, requested_level| {
        evaluate_permission(
            context,
            PermissionDecisionRequest {
                scope: scope.clone(),
                requested_level,
            },
        )
        .granted
    };
    assert!(!permitted(&viewer, PermissionLevel::View));
    assert!(!permitted(&viewer, PermissionLevel::Publish));
    viewer.manual_grants.push(PermissionGrant {
        source: AuthoritySource::Manual,
        scope: scope.clone(),
        level: PermissionLevel::View,
        granted_to: "fixture-viewer".into(),
    });
    assert!(permitted(&viewer, PermissionLevel::View));
    assert!(!permitted(&viewer, PermissionLevel::Publish));

    for (guild, state, deployment, expected) in [
        (A, Active, "live", (NativePreview, 1)),
        (A, Active, "disabled", (NotRouted, 0)),
        (A, Deleted, "live", (NotRouted, 0)),
        (B, Active, "live", (NotRouted, 0)),
    ] {
        let config = fresh(guild, state, deployment, true);
        if expected.0 == NativePreview {
            assert_eq!(config.enabled_modules, [MODULE, "utilities"]);
        } else {
            assert_eq!(config.enabled_modules, ["utilities"]);
        }
        assert_eq!(
            observe(&config, guild, Sample::Original, &aliases),
            expected
        );
    }
}

#[test]
fn a_receipt_never_supplies_origin_intent_or_a_native_alias() {
    use Observation::{NativePreview, Skipped, Unverified};
    use Sample::{MissingIntent, Original, RecordedCopy, UnknownOrigin};
    let config = fresh(A, ReceiptState::Active, "live", false);
    let valid = [relay(A, true)];
    for (sample, expected) in [
        (UnknownOrigin, Unverified),
        (MissingIntent, Skipped(RouteSkip::MessageContentRequired)),
        (RecordedCopy, Skipped(RouteSkip::MappedEcho)),
    ] {
        assert_eq!(observe(&config, A, sample, &valid), (expected, 0));
    }
    // Change only the alias result between attempts. A disabled duplicate
    // also prevents selection. No candidate may fall back to embedded mode.
    for rows in [
        vec![],
        vec![relay(A, false)],
        vec![relay(B, true)],
        vec![relay(A, true), relay(A, false)],
    ] {
        assert_eq!(
            observe(&config, A, Original, &rows),
            (Skipped(RouteSkip::NoTargets), 1)
        );
    }
    assert_eq!(observe(&config, A, Original, &valid), (NativePreview, 1));
}

#[test]
fn only_a_current_unmapped_route_can_use_a_reported_source() {
    use Observation::{NativePreview, NotRouted, Skipped, Unverified};
    use ReceiptState::{Active, Deleted};
    use Sample::{MissingIntent, Original, RecordedCopy, UnknownOrigin};
    let aliases = [relay(A, true)];
    let live = fresh(A, Active, "live", true);
    let checks = Cell::new(0);
    let inspect = |preview: RoutePreview<'_>| {
        checks.set(checks.get() + 1);
        let context = CheckContext {
            guild_id: A,
            provider_ref: "fixture",
            draft_ref: "current-original",
            as_of: at(20),
        };
        let inventory = LanguageInventory::from_complete(
            context,
            &[ReportedDirection {
                context,
                source: "en",
                target: "de",
            }],
        )
        .unwrap();
        let check = LanguageCheck::for_route(context, preview).unwrap();
        assert_eq!(
            check.diagnose(context, Some(&inventory), Some(&[])),
            DirectionStatus::SourceUnconfirmed
        );
        // The alias was already checked. A report can inform this
        // diagnostic, but cannot select a different destination.
        assert!(check.with_detected_source(context, None).is_none());
        let other = SourceObservation {
            check,
            source: "fr",
        };
        let unlisted = check.with_detected_source(context, Some(&[other])).unwrap();
        assert_eq!(
            unlisted.diagnose(context, Some(&inventory), Some(&[])),
            DirectionStatus::NotListed
        );
        let source = SourceObservation {
            check,
            source: "en",
        };
        let detected = check
            .with_detected_source(context, Some(&[source]))
            .unwrap();
        assert_eq!(
            detected.diagnose(context, Some(&inventory), Some(&[])),
            DirectionStatus::Listed(TestState::NotTested)
        );
        assert_eq!(preview.route().source_language, None);
    };
    let probe = |plan: &CompiledRuntimeConfig, guild: &str, sample, rows: &[WebhookAlias]| {
        observe_route(plan, guild, sample, rows, Some(&inspect))
    };
    assert_eq!(probe(&live, A, Original, &aliases), (NativePreview, 1));
    assert_eq!(checks.get(), 1);
    checks.set(0);
    // No source report should be consulted when a gate stops the preview.
    for (guild, state, deployment, now) in [
        (A, Active, "live", 9),
        (A, Deleted, "live", 20),
        (A, Active, "live", 40),
        (A, Active, "disabled", 20),
        (B, Active, "live", 20),
    ] {
        let config = fresh_at(guild, state, deployment, true, now);
        assert_eq!(config.enabled_modules, ["utilities"]);
        assert_eq!(probe(&config, guild, Original, &aliases), (NotRouted, 0));
    }
    assert_eq!(probe(&live, B, Original, &aliases), (NotRouted, 0));
    for (sample, expected) in [
        (UnknownOrigin, Unverified),
        (MissingIntent, Skipped(RouteSkip::MessageContentRequired)),
        (RecordedCopy, Skipped(RouteSkip::MappedEcho)),
        (
            Sample::RecordedMesh("route-de"),
            Skipped(RouteSkip::AmbiguousMapping),
        ),
    ] {
        assert_eq!(probe(&live, A, sample, &aliases), (expected, 0));
    }
    for rows in [
        vec![],
        vec![relay(B, true)],
        vec![relay(A, false)],
        vec![relay(A, true), relay(A, true)],
    ] {
        assert_eq!(
            probe(&live, A, Original, &rows),
            (Skipped(RouteSkip::NoTargets), 1)
        );
    }
    assert_eq!(checks.get(), 0);
}

#[test]
fn a_mesh_copy_overlapping_the_pending_native_route_stops_before_alias_lookup() {
    let config = fresh(A, ReceiptState::Active, "live", false);
    let aliases = [relay(A, true)];
    // Keep the original, destination and recorded Spanish copy fixed.
    let check = |mesh_id| observe(&config, A, Sample::RecordedMesh(mesh_id), &aliases);
    assert_eq!(
        check("route-de"),
        (Observation::Skipped(RouteSkip::AmbiguousMapping), 0)
    );
    assert_eq!(check("other-mesh"), (Observation::NativePreview, 1));
}
