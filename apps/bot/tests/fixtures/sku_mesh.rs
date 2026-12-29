//! The synthetic receipt and a separately selected viewer are independent.
//! No customer inference, authenticated session, message body or delivery.

use super::{
    at, dispatch_compiled, json, projected, receipt, Cell, CompiledRuntimeConfig, DispatchContext,
    DispatchResult, GuildReceipt, NormalizedGatewayEvent, PlanOnly, RawGatewayEvent, ReceiptState,
    Recorder, Resolved, RuntimeConfigCompilerService, RuntimeConfigInputs, A, B, TRANSLATIONS,
    WIRE,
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
    replies::{preview_mesh_reply, MeshReplyRead, ReplyObservation},
    single_route::{DisplayMode, RouteMapping, RouteSnapshot},
    MeshNode, MeshSkip, MeshTarget, MessageCreate, MessageMapping,
};
use tjarvis_webhooks::{WebhookAlias, WebhookAliasId, WebhookAliasScope};

fn compile(guild: &str, snapshot: &[GuildReceipt<'_>], now: u64) -> CompiledRuntimeConfig {
    compile_inputs(guild, &projected(guild, snapshot, at(now)))
}

fn compile_inputs(guild: &str, inputs: &RuntimeConfigInputs) -> CompiledRuntimeConfig {
    let plan = RuntimeConfigCompilerService::new(Resolved(inputs), PlanOnly)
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
    UnlistedDirection,
    AliasDenied,
    ReplyWithheld,
    CopyChanged,
    ReplyMatched,
}

// Independent fixture evidence. The grant, viewer and gateway frame supply
// neither the parent relationship nor authorization for a particular copy.
#[derive(Clone, Copy)]
struct Reply<'a> {
    proof: ReplyObservation<'static>,
    aliases: &'a [WebhookAlias],
    recorded: RouteMapping<'static>,
    reported_target: &'static str,
}

const PARENT_COPY: MessageMapping<'static> = MessageMapping {
    guild_id: A,
    mesh_id: Some("mesh"),
    source_channel_id: "original",
    source_message_id: "parent",
    target_channel_id: "remaining",
    target_message_id: "parent-de",
};

struct Mesh<'a> {
    verified_origin: bool,
    intent: bool,
    recorded_route: Option<&'static str>,
    reply: Option<Reply<'a>>,
    seen: Cell<Observation>,
}

impl Dispatcher for Mesh<'_> {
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
        if let Some(reply) = self.reply {
            // A recorded sibling must never stand in for the selected copy.
            records.push(RouteMapping {
                route_id: None,
                mapping: MessageMapping {
                    target_channel_id: "copied",
                    target_message_id: "parent-fr",
                    ..PARENT_COPY
                },
            });
            records.push(reply.recorded);
        }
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
        let reported_target = self.reply.map_or("de", |reply| reply.reported_target);
        let inventory = LanguageInventory::from_complete(
            check,
            &[ReportedDirection {
                context: check,
                source: "en",
                target: reported_target,
            }],
        );
        assert_eq!(
            checks[2]
                .unwrap()
                .diagnose(check, inventory.as_ref(), Some(&[])),
            if reported_target == target.target_language {
                DirectionStatus::Listed(TestState::NotTested)
            } else {
                DirectionStatus::NotListed
            }
        );
        let remaining = checks[2].unwrap();
        let native = DisplayMode::WebhookNative { alias_id: "relay" };
        let lookup = Cell::new(false);
        let verify_alias =
            |aliases: &[WebhookAlias], guild: &str, id: &str, module: &str, channel: &str| {
                assert!(!lookup.replace(true));
                assert_eq!(
                    (guild, id, module, channel),
                    (
                        target.guild_id,
                        "relay",
                        TRANSLATIONS,
                        target.target_channel_id
                    )
                );
                let [alias] = aliases else { return false };
                alias.matches_delivery_scope(guild, id, module, channel)
            };
        if let Some(reply) = self.reply {
            // Reject stale or unconfirmed references before alias lookup.
            // Keep the result opaque until native display is also eligible.
            let read = MeshReplyRead::new(A, "mesh", check.as_of, &nodes, &records).unwrap();
            let Some(address) = preview_mesh_reply(
                check.guild_id,
                check.as_of,
                *target,
                self.intent,
                Some(&[reply.proof]),
                Some(&read),
                Some(ChannelInventory {
                    guild_id: A,
                    as_of: check.as_of,
                    channels: &sync,
                }),
            ) else {
                assert!(!lookup.get());
                self.seen.set(Observation::ReplyWithheld);
                return DispatchResult::Ignored;
            };
            let Some(matched) = remaining.compare_mesh_reply(
                check,
                inventory.as_ref(),
                native,
                &address,
                PARENT_COPY,
                |guild, id, module, channel| {
                    verify_alias(reply.aliases, guild, id, module, channel)
                },
            ) else {
                self.seen.set(if lookup.get() {
                    Observation::AliasDenied
                } else {
                    Observation::UnlistedDirection
                });
                return DispatchResult::Ignored;
            };
            assert!(lookup.get());
            if !matched {
                self.seen.set(Observation::CopyChanged);
                return DispatchResult::Ignored;
            }
            self.seen.set(Observation::ReplyMatched);
            return DispatchResult::Dispatched;
        }
        assert!(
            remaining
                .with_mesh_display(
                    check,
                    inventory.as_ref(),
                    native,
                    |guild, id, module, channel| verify_alias(&[], guild, id, module, channel)
                )
                .is_none()
                && lookup.get()
        );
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
    observe_mesh(plan, guild, verified_origin, intent, None, None)
}

fn observe_mesh(
    plan: &CompiledRuntimeConfig,
    guild: &str,
    verified_origin: bool,
    intent: bool,
    recorded_route: Option<&'static str>,
    reply: Option<Reply<'_>>,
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
        reply,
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
        (
            Observation::RemainingTarget | Observation::ReplyMatched,
            DispatchResult::Dispatched
        ) | (
            Observation::NotRouted
                | Observation::MissingIntent
                | Observation::UnknownOrigin
                | Observation::UnlistedDirection
                | Observation::AliasDenied
                | Observation::ReplyWithheld
                | Observation::CopyChanged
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
    let check = |route_id| observe_mesh(&plan, A, true, true, Some(route_id), None);
    assert_eq!(
        check("mesh"),
        Observation::Skipped(MeshSkip::AmbiguousMapping)
    );
    assert_eq!(check("other-route"), Observation::RemainingTarget);
}

#[test]
fn native_mesh_reply_requires_a_routed_grant_exact_alias_and_current_parent() {
    let active = receipt("synthetic-current", 10, 40);
    let revoked = GuildReceipt {
        state: ReceiptState::Deleted,
        ..active
    };
    let plan = compile(A, &[active], 20);
    let alias = WebhookAlias {
        id: WebhookAliasId::new("relay"),
        target_channel_id: "remaining".into(),
        scope: WebhookAliasScope::with_module_and_channel(TRANSLATIONS, "remaining"),
        ..super::receipt_route::relay(A, true)
    };
    // As in the module's reply fixture, the caller has independently
    // confirmed the originals, relationship and permissions for this edge.
    let proof = ReplyObservation {
        as_of: at(20),
        candidate: MeshTarget {
            guild_id: A,
            mesh_id: "mesh",
            source_channel_id: "original",
            source_message_id: "message",
            source_language: "en",
            target_channel_id: "remaining",
            target_language: "de",
        },
        parent: MessageCreate {
            guild_id: A,
            channel_id: "original",
            message_id: "parent",
        },
        origins_confirmed: true,
        authorized: true,
    };
    let reply = Reply {
        proof,
        aliases: std::slice::from_ref(&alias),
        recorded: RouteMapping {
            route_id: None,
            mapping: PARENT_COPY,
        },
        reported_target: "de",
    };
    let inspect = |plan: &CompiledRuntimeConfig, guild: &str, sample: Reply<'_>| {
        observe_mesh(plan, guild, true, true, None, Some(sample))
    };
    assert_eq!(inspect(&plan, A, reply), Observation::ReplyMatched);
    assert_eq!(inspect(&plan, B, reply), Observation::NotRouted);
    assert_eq!(
        inspect(&compile(B, &[active], 20), B, reply),
        Observation::NotRouted
    );

    // Recompile at the same instant. A disabled module and a missing
    // subscription must both stop before the handler despite a valid grant.
    let mut disabled = projected(A, &[active], at(20));
    disabled
        .guild_modules
        .iter_mut()
        .find(|m| m.module_id == TRANSLATIONS)
        .unwrap()
        .state = "disabled".into();
    let mut unsubscribed = projected(A, &[active], at(20));
    unsubscribed
        .module_settings
        .retain(|row| row.module_id != TRANSLATIONS || row.setting_key != "route:MESSAGE_CREATE");
    for denied in [
        compile(A, &[], 20),
        compile(A, &[revoked], 20),
        compile_inputs(A, &disabled),
        compile_inputs(A, &unsubscribed),
    ] {
        assert_eq!(inspect(&denied, A, reply), Observation::NotRouted);
    }

    let check = |sample: Reply<'_>| inspect(&plan, A, sample);
    assert_eq!(
        check(Reply {
            reported_target: "fr",
            ..reply
        }),
        Observation::UnlistedDirection
    );
    let disabled_alias = WebhookAlias {
        enabled: false,
        ..alias.clone()
    };
    let foreign = WebhookAlias {
        guild_id: B.into(),
        ..alias.clone()
    };
    let sibling = WebhookAlias {
        target_channel_id: "copied".into(),
        ..alias.clone()
    };
    let other_module = WebhookAlias {
        scope: WebhookAliasScope::with_module_and_channel("utilities", "remaining"),
        ..alias.clone()
    };
    for aliases in [
        &[][..],
        std::slice::from_ref(&disabled_alias),
        std::slice::from_ref(&foreign),
        std::slice::from_ref(&sibling),
        std::slice::from_ref(&other_module),
        &[alias.clone(), disabled_alias.clone()],
    ] {
        assert_eq!(check(Reply { aliases, ..reply }), Observation::AliasDenied);
    }
    for proof in [
        ReplyObservation {
            as_of: at(19),
            ..proof
        },
        ReplyObservation {
            authorized: false,
            ..proof
        },
        ReplyObservation {
            origins_confirmed: false,
            ..proof
        },
        ReplyObservation {
            parent: MessageCreate {
                guild_id: B,
                ..proof.parent
            },
            ..proof
        },
        ReplyObservation {
            candidate: MeshTarget {
                target_channel_id: "copied",
                ..proof.candidate
            },
            ..proof
        },
    ] {
        assert_eq!(check(Reply { proof, ..reply }), Observation::ReplyWithheld);
    }
    // Neither a one-way route on the same channel nor a replacement ID
    // can satisfy the original mesh copy comparison.
    let one_way = RouteMapping {
        route_id: Some("other-route"),
        mapping: MessageMapping {
            mesh_id: None,
            ..PARENT_COPY
        },
    };
    let replacement = RouteMapping {
        route_id: None,
        mapping: MessageMapping {
            target_message_id: "replacement",
            ..PARENT_COPY
        },
    };
    let compare = |recorded| check(Reply { recorded, ..reply });
    assert_eq!(compare(one_way), Observation::ReplyWithheld);
    // Alias denial must give the same result even when the copy changed.
    assert_eq!(
        check(Reply {
            recorded: replacement,
            aliases: &[],
            ..reply
        }),
        Observation::AliasDenied
    );
    assert_eq!(compare(replacement), Observation::CopyChanged);
}
