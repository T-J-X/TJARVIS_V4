//! The synthetic receipt and a separately selected viewer are independent.
//! No customer inference, authenticated session, message body or delivery.

use super::{
    at, dispatch_compiled, json, projected, receipt, Cell, CompiledRuntimeConfig, DispatchContext,
    DispatchResult, GuildReceipt, NormalizedGatewayEvent, PlanOnly, RawGatewayEvent, ReceiptState,
    Recorder, Resolved, RuntimeConfigCompilerService, A, B, TRANSLATIONS, WIRE,
};
use tjarvis_auth::{
    evaluate_permission, AuthoritySource, PermissionDecisionContext, PermissionDecisionRequest,
    PermissionGrant, PermissionLevel, PermissionScope,
};
use tjarvis_discord::gateway::{Capability, Dispatcher};
use tjarvis_modules::translations::{
    channel_preview::{ChannelInventory, ChannelRead, MeshRead},
    language_check::{
        CheckContext, DirectionStatus, LanguageCheck, LanguageInventory, ReportedDirection,
        TestState,
    },
    single_route::{DisplayMode, RouteMapping, RouteSnapshot},
    MeshNode, MeshSkip, MessageCreate, MessageMapping,
};

fn compile(guild: &str, snapshot: &[GuildReceipt<'_>], now: u64) -> CompiledRuntimeConfig {
    let inputs = projected(guild, snapshot, at(now));
    let plan = RuntimeConfigCompilerService::new(Resolved(&inputs), PlanOnly)
        .plan(guild)
        .unwrap();
    serde_json::from_str(&plan.compiled_config).unwrap()
}

// These checks concern the permission evaluator alone. Its inputs have no
// authenticated guild or user. Never synthesize a recipient from a receipt.
pub(super) fn check_viewer(has_manual_grant: bool) {
    let scope = PermissionScope::Module(TRANSLATIONS.into());
    let mut permissions = PermissionDecisionContext {
        authorities: vec![],
        manual_grants: vec![],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    };
    if has_manual_grant {
        permissions.manual_grants.push(PermissionGrant {
            source: AuthoritySource::Manual,
            scope: scope.clone(),
            level: PermissionLevel::View,
            granted_to: "fixture-viewer".into(),
        });
    }
    for requested_level in [PermissionLevel::View, PermissionLevel::Publish] {
        let result = evaluate_permission(
            &permissions,
            PermissionDecisionRequest {
                scope: scope.clone(),
                requested_level,
            },
        );
        assert_eq!(
            result.granted,
            has_manual_grant && requested_level == PermissionLevel::View
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Observation {
    NotRouted,
    UnknownOrigin,
    MissingIntent,
    Skipped(MeshSkip),
    RemainingTarget,
}

struct Mesh {
    verified_origin: bool,
    intent: bool,
    recorded_route: Option<&'static str>,
    seen: Cell<Observation>,
}

impl Dispatcher for Mesh {
    fn module_id(&self) -> &'static str {
        TRANSLATIONS
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // This probe selects addresses only.
    }

    fn dispatch(
        &self,
        event: &NormalizedGatewayEvent,
        context: &DispatchContext,
    ) -> DispatchResult {
        assert_eq!(self.seen.get(), Observation::NotRouted);
        assert_eq!(event.event_type.as_str(), WIRE);
        if !self.verified_origin {
            self.seen.set(Observation::UnknownOrigin);
            return DispatchResult::Ignored;
        }
        // The independently selected fixture belongs to A. The callback
        // must never use it to fill in a missing configuration for B.
        let nodes = [("original", "en"), ("copied", "fr"), ("remaining", "de")].map(
            |(channel_id, language)| MeshNode {
                guild_id: A,
                mesh_id: "mesh",
                channel_id,
                language,
                enabled: true,
            },
        );
        let copied = RouteMapping {
            route_id: None,
            mapping: MessageMapping {
                guild_id: A,
                mesh_id: Some("mesh"),
                source_channel_id: "original",
                source_message_id: "message",
                target_channel_id: "copied",
                target_message_id: "copy",
            },
        };
        let mut records = vec![copied];
        if let Some(route_id) = self.recorded_route {
            records.push(RouteMapping {
                route_id: Some(route_id),
                mapping: MessageMapping {
                    mesh_id: None,
                    target_channel_id: "remaining",
                    target_message_id: "route-copy",
                    ..copied.mapping
                },
            });
        }
        let snapshot = RouteSnapshot::new(A, &records).unwrap();
        let source = MessageCreate {
            guild_id: event.guild_id.as_deref().unwrap(),
            channel_id: event.payload["channel_id"].as_str().unwrap(),
            message_id: event.payload["id"].as_str().unwrap(),
        };
        let result = snapshot.plan_mesh_create(
            context.guild_id.as_deref().unwrap(),
            "mesh",
            self.intent,
            source,
            &nodes,
        );
        if !self.intent {
            assert_eq!(result, Err(MeshSkip::MessageContentRequired));
            self.seen.set(Observation::MissingIntent);
            return DispatchResult::Ignored;
        }
        let targets = match result {
            Ok(targets) => targets,
            Err(reason) => {
                self.seen.set(Observation::Skipped(reason));
                return DispatchResult::Ignored;
            }
        };
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(
            (
                target.guild_id,
                target.mesh_id,
                target.source_channel_id,
                target.source_message_id
            ),
            (A, "mesh", "original", "message")
        );
        assert_eq!(
            (target.target_channel_id, target.target_language),
            ("remaining", "de")
        );
        // Only a routed, verified event can reach the local diagnostic.
        // A listed direction still has no test or delivery evidence.
        let check = CheckContext {
            guild_id: context.guild_id.as_deref().unwrap(),
            provider_ref: "example-provider",
            draft_ref: "example-draft",
            as_of: at(20),
        };
        let sync = nodes.map(|node| ChannelRead {
            guild_id: node.guild_id,
            channel_id: node.channel_id,
            visible: Some(true),
            as_of: check.as_of,
        });
        let checks = LanguageCheck::for_mesh(
            check,
            source,
            self.intent,
            Some(MeshRead {
                mesh_id: "mesh",
                as_of: check.as_of,
                nodes: &nodes,
                mappings: &snapshot,
            }),
            Some(ChannelInventory {
                guild_id: A,
                as_of: check.as_of,
                channels: &sync,
            }),
        )
        .unwrap();
        assert_eq!(checks.len(), 3);
        assert!(checks[0].is_none() && checks[1].is_none());
        let inventory = LanguageInventory::from_complete(
            check,
            &[ReportedDirection {
                context: check,
                source: "en",
                target: "de",
            }],
        );
        assert_eq!(
            checks[2]
                .unwrap()
                .diagnose(check, inventory.as_ref(), Some(&[])),
            DirectionStatus::Listed(TestState::NotTested)
        );
        let remaining = checks[2].unwrap();
        let native = DisplayMode::WebhookNative { alias_id: "relay" };
        let lookup = Cell::new(false);
        let preview = remaining.with_mesh_display(
            check,
            inventory.as_ref(),
            native,
            |guild, id, module, channel| {
                lookup.set(true);
                assert_eq!(
                    (guild, id, module, channel),
                    (A, "relay", "translations-and-language-mesh", "remaining")
                );
                false
            },
        );
        assert!(lookup.get() && preview.is_none());
        assert!(remaining
            .with_mesh_display(
                check,
                inventory.as_ref(),
                DisplayMode::Embedded,
                |_, _, _, _| panic!("embedded preview looked up an alias")
            )
            .is_some());
        self.seen.set(Observation::RemainingTarget);
        DispatchResult::Dispatched
    }
}

fn observe(
    plan: &CompiledRuntimeConfig,
    guild: &str,
    verified_origin: bool,
    intent: bool,
) -> Observation {
    observe_with_route(plan, guild, verified_origin, intent, None)
}

fn observe_with_route(
    plan: &CompiledRuntimeConfig,
    guild: &str,
    verified_origin: bool,
    intent: bool,
    recorded_route: Option<&'static str>,
) -> Observation {
    let frame = json!({"op":0,"s":1,"t":WIRE,"d":{"guild_id":guild,"channel_id":"original","id":"message"}});
    let raw = RawGatewayEvent::from_json_str(&frame.to_string()).unwrap();
    let event = NormalizedGatewayEvent::from_raw(raw).unwrap();
    let context = DispatchContext {
        guild_id: Some(guild.into()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let probe = Mesh {
        verified_origin,
        intent,
        recorded_route,
        seen: Cell::new(Observation::NotRouted),
    };
    let result = dispatch_compiled(plan, &probe, &event, &context);
    if guild != plan.guild_id {
        assert!(matches!(result, DispatchResult::Error(_)));
        assert_eq!(probe.seen.get(), Observation::NotRouted);
        return probe.seen.get();
    }
    assert!(matches!(
        (probe.seen.get(), result),
        (Observation::RemainingTarget, DispatchResult::Dispatched)
            | (
                Observation::NotRouted
                    | Observation::MissingIntent
                    | Observation::UnknownOrigin
                    | Observation::Skipped(_),
                DispatchResult::Ignored
            )
    ));
    for (module, enabled) in [("utilities", true), ("auto-responder-and-triggers", false)] {
        let recorder = Recorder(module, Cell::new(0));
        let result = dispatch_compiled(plan, &recorder, &event, &context);
        assert_eq!(recorder.1.get(), usize::from(enabled));
        assert!(matches!(
            (enabled, result),
            (true, DispatchResult::Dispatched) | (false, DispatchResult::Ignored)
        ));
    }
    probe.seen.get()
}

#[test]
fn revocation_before_expiry_stops_automatic_planning_independently_of_viewer_access() {
    let active = receipt("synthetic-current", 10, 40);
    let revoked = GuildReceipt {
        state: ReceiptState::Deleted,
        ..active
    };
    for viewer in [false, true] {
        for (snapshot, now, expected) in [
            (active, 20, Observation::RemainingTarget),
            (revoked, 21, Observation::NotRouted),
            (active, 40, Observation::NotRouted),
        ] {
            let plan = compile(A, &[snapshot], now);
            check_viewer(viewer);
            assert_eq!(observe(&plan, A, true, true), expected);
        }
    }
}

#[test]
fn a_grant_cannot_establish_origin_intent_or_another_guild() {
    let active = receipt("synthetic-current", 10, 40);
    let a = compile(A, &[active], 20);
    let b = compile(B, &[active], 20);
    assert_eq!(observe(&a, A, false, true), Observation::UnknownOrigin);
    assert_eq!(observe(&a, A, true, false), Observation::MissingIntent);
    assert_eq!(observe(&a, B, true, true), Observation::NotRouted);
    assert_eq!(observe(&b, B, true, true), Observation::NotRouted);
    assert_eq!(observe(&a, A, true, true), Observation::RemainingTarget);
}

#[test]
fn a_recorded_route_overlapping_the_pending_mesh_target_blocks_planning() {
    let active = receipt("synthetic-current", 10, 40);
    let plan = compile(A, &[active], 20);
    // Only the recorded route ID changes. Both copies share the same original.
    let check = |route_id| observe_with_route(&plan, A, true, true, Some(route_id));
    assert_eq!(
        check("mesh"),
        Observation::Skipped(MeshSkip::AmbiguousMapping)
    );
    assert_eq!(check("other-route"), Observation::RemainingTarget);
}
