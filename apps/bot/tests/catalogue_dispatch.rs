//! Exercise the worker-to-bot boundary with no real handlers or external services.
use std::{cell::Cell, collections::BTreeSet};

use serde_json::{json, Value};
use tjarvis_bot::gateway::dispatch_compiled;
use tjarvis_core::CompiledRuntimeConfig;
use tjarvis_db::runtime_config::{
    EntitlementRow, GuildModuleRow, ModuleSettingRow, PublishPlan, PublishResult,
    RuntimeConfigInputError, RuntimeConfigInputRepository, RuntimeConfigInputs,
    RuntimeConfigPublishError, RuntimeConfigPublishRepository,
};
use tjarvis_discord::gateway::{
    event::RawGatewayEvent, Capability, DispatchContext, DispatchResult, Dispatcher,
    NormalizedGatewayEvent as Event, NormalizedGatewayEventType as Kind,
};
use tjarvis_modules::all_modules;
use tjarvis_worker::runtime_config_compiler::RuntimeConfigCompilerService;

#[path = "fixtures/application_review.rs"]
mod application_review;
#[path = "fixtures/audit_destination.rs"]
mod audit_destination;
#[path = "fixtures/auto_responder.rs"]
mod auto_responder;
#[path = "fixtures/automod_dispatch.rs"]
mod automod_dispatch;
#[path = "fixtures/automod_mentions.rs"]
mod automod_mentions;
#[path = "fixtures/boost_transition.rs"]
mod boost_transition;
#[path = "fixtures/capsule_reveal.rs"]
mod capsule_reveal;
#[path = "fixtures/channel_rename.rs"]
mod channel_rename;
#[path = "fixtures/copy_selection.rs"]
mod copy_selection;
#[path = "fixtures/counting_turns.rs"]
mod counting_turns;
#[path = "fixtures/currency_check.rs"]
mod currency_check;
#[path = "fixtures/digest_preview.rs"]
mod digest_preview;
#[path = "fixtures/event_attendee_access.rs"]
mod event_attendee_access;
#[path = "fixtures/event_capacity_access.rs"]
mod event_capacity_access;
#[path = "fixtures/event_channel_dispatch.rs"]
mod event_channel_dispatch;
#[path = "fixtures/event_edit_access.rs"]
mod event_edit_access;
#[path = "fixtures/event_first_access.rs"]
mod event_first_access;
#[path = "fixtures/event_reference_sync.rs"]
mod event_reference_sync;
#[path = "fixtures/event_reminder_retry.rs"]
mod event_reminder_retry;
#[path = "fixtures/event_rsvp_access.rs"]
mod event_rsvp_access;
#[path = "fixtures/event_upcoming_access.rs"]
mod event_upcoming_access;
#[path = "fixtures/catalogue_subscriptions.rs"]
mod fixtures;
#[path = "fixtures/giveaway_entry.rs"]
mod giveaway_entry;
#[path = "fixtures/goal_progress.rs"]
mod goal_progress;
#[path = "fixtures/goodbye_departure.rs"]
mod goodbye_departure;
#[path = "fixtures/inbox_review.rs"]
mod inbox_review;
#[path = "fixtures/invite_delta.rs"]
mod invite_delta;
#[path = "fixtures/join_rate.rs"]
mod join_rate;
#[path = "fixtures/mapped_grants.rs"]
mod mapped_grants;
#[path = "fixtures/mesh_create.rs"]
mod mesh_create;
#[path = "fixtures/message_batch.rs"]
mod message_batch;
#[path = "fixtures/message_destinations.rs"]
mod message_destinations;
#[path = "fixtures/permission_drift.rs"]
mod permission_drift;
#[path = "fixtures/poll_preview.rs"]
mod poll_preview;
#[path = "fixtures/private_watchlist.rs"]
mod private_watchlist;
#[path = "fixtures/quiz_completion.rs"]
mod quiz_completion;
#[path = "fixtures/reaction_member_choice.rs"]
mod reaction_member_choice;
#[path = "fixtures/reaction_role_health.rs"]
mod reaction_role_health;
#[path = "fixtures/relay_consent.rs"]
mod relay_consent;
#[path = "fixtures/reminder_attempt.rs"]
mod reminder_attempt;
#[path = "fixtures/responder_channel.rs"]
mod responder_channel;
#[path = "fixtures/route_change_dispatch.rs"]
mod route_change_dispatch;
#[path = "fixtures/single_route_dispatch.rs"]
mod single_route_dispatch;
#[path = "fixtures/social_triggers.rs"]
mod social_triggers;
#[path = "fixtures/sticky_repost.rs"]
mod sticky_repost;
#[path = "fixtures/story_vote.rs"]
mod story_vote;
#[path = "fixtures/suggestion_votes.rs"]
mod suggestion_votes;
#[path = "fixtures/tag_resolution.rs"]
mod tag_resolution;
#[path = "fixtures/thread_index.rs"]
mod thread_index;
#[path = "fixtures/ticket_claim.rs"]
mod ticket_claim;
#[path = "fixtures/ticket_intake.rs"]
mod ticket_intake;
#[path = "fixtures/ticket_reference_sync.rs"]
mod ticket_reference_sync;
#[path = "fixtures/trigger_check.rs"]
mod trigger_check;
#[path = "fixtures/vanity_route.rs"]
mod vanity_route;
#[path = "fixtures/verification_welcome.rs"]
mod verification_welcome;
#[path = "fixtures/voice_observation.rs"]
mod voice_observation;
#[path = "fixtures/welcome_check.rs"]
mod welcome_check;
#[path = "fixtures/welcome_join.rs"]
mod welcome_join;
#[path = "fixtures/welcome_role.rs"]
mod welcome_role;
use fixtures::{DECLARED_ONLY, SUBSCRIBERS, UNROUTED};

fn wire_names() -> BTreeSet<&'static str> {
    SUBSCRIBERS
        .iter()
        .flat_map(|(_, names)| names.iter())
        .chain(UNROUTED)
        .copied()
        .collect()
}

struct Rows(RuntimeConfigInputs);
impl RuntimeConfigInputRepository for Rows {
    fn load_inputs(&self, guild: &str) -> Result<RuntimeConfigInputs, RuntimeConfigInputError> {
        assert_eq!(guild, self.0.guild_id);
        Ok(self.0.clone())
    }
}

struct PlanOnly;
impl RuntimeConfigPublishRepository for PlanOnly {
    fn publish(&self, _: &PublishPlan) -> Result<PublishResult, RuntimeConfigPublishError> {
        panic!("unexpected publication")
    }

    fn publish_invalidation_marker(&self) {
        panic!("unexpected invalidation")
    }
}

fn rows(guild: &str, version: i64, state: &str, grants: &[&str]) -> RuntimeConfigInputs {
    let mut rows = RuntimeConfigInputs {
        guild_id: guild.into(),
        current_runtime_config_version: Some(version),
        guild_modules: vec![],
        module_settings: vec![],
        entitlements: vec![],
    };
    // Request every wire for every module, even implausible pairs. A true
    // setting alone must never manufacture a manifest subscription.
    let wires = wire_names();
    for &(id, _) in SUBSCRIBERS {
        rows.guild_modules.push(GuildModuleRow {
            guild_id: guild.into(),
            module_id: id.into(),
            state: state.into(),
        });
        for wire in &wires {
            rows.module_settings.push(ModuleSettingRow {
                guild_id: guild.into(),
                module_id: id.into(),
                setting_key: format!("route:{wire}"),
                setting_value: "true".into(),
            });
        }
        for &grant in grants {
            rows.entitlements.push(EntitlementRow {
                guild_id: guild.into(),
                module_id: id.into(),
                entitlement_type: "fixture".into(),
                state: grant.into(),
            });
        }
    }
    rows
}

fn plan(rows: RuntimeConfigInputs) -> CompiledRuntimeConfig {
    let guild = rows.guild_id.clone();
    let worker = RuntimeConfigCompilerService::new(Rows(rows), PlanOnly);
    let plan = worker.plan(&guild).unwrap();
    let config: CompiledRuntimeConfig = serde_json::from_str(&plan.compiled_config).unwrap();
    assert_eq!(config.guild_id, guild);
    assert_eq!(config.version, plan.version as u64);
    config
}

fn frame(wire: &str, data: Value) -> Event {
    let raw = json!({"op": 0, "t": wire, "s": 17, "d": data});
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

fn scoped(wire: &str, guild: &str) -> Event {
    let id = if matches!(wire, "GUILD_CREATE" | "GUILD_UPDATE" | "GUILD_DELETE") {
        guild
    } else {
        "resource"
    };
    frame(wire, json!({"id": id, "guild_id": guild}))
}

struct Probe {
    id: &'static str,
    selected: Cell<usize>,
    checks: Cell<usize>,
    calls: Cell<usize>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        self.selected.set(self.selected.get() + 1);
        self.id
    }

    fn required_capabilities(&self) -> &[Capability] {
        self.checks.set(self.checks.get() + 1);
        // One synthetic gate for every probe. This does not assign a
        // production capability or Discord permission to any real module.
        &[Capability::DiscordModeration]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert_eq!(event.guild_id, context.guild_id);
        self.calls.set(self.calls.get() + 1);
        DispatchResult::Dispatched
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Expected {
    Unsupported,
    InvalidScope,
    Excluded,
    Subscribed,
}
use Expected::*;

fn exercise(
    config: &CompiledRuntimeConfig,
    id: &'static str,
    event: &Event,
    guild: &str,
    expected: Expected,
) {
    for capable in [false, true] {
        let probe = Probe {
            id,
            selected: Cell::new(0),
            checks: Cell::new(0),
            calls: Cell::new(0),
        };
        let context = DispatchContext {
            guild_id: Some(guild.into()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: if capable {
                vec![Capability::DiscordModeration]
            } else {
                // A custom key with the same display name is not the typed capability.
                vec![Capability::Custom(
                    Capability::DiscordModeration.as_str().into(),
                )]
            },
        };
        let result = dispatch_compiled(config, &probe, event, &context);
        let wire = event.event_type.as_str();
        let label = format!(
            "{id}/{wire}/{guild} v{}: {expected:?} {result:?}",
            config.version
        );
        assert_eq!(
            probe.selected.get(),
            usize::from(matches!(expected, Excluded | Subscribed)),
            "{label}"
        );
        assert_eq!(
            probe.checks.get(),
            usize::from(expected == Subscribed),
            "{label}"
        );
        assert_eq!(
            probe.calls.get(),
            usize::from(expected == Subscribed && capable),
            "{label}"
        );
        let correct = match expected {
            Unsupported | Excluded => matches!(result, DispatchResult::Ignored),
            InvalidScope => matches!(result, DispatchResult::Error(_)),
            Subscribed if capable => matches!(result, DispatchResult::Dispatched),
            Subscribed => matches!(result, DispatchResult::BlockedByCapability),
        };
        assert!(correct, "{label}");
    }
}

#[test]
fn catalogue_fixture_covers_all_targets_and_declared_events() {
    let names = wire_names();
    // Keep the full reviewed negative set even when an event is absent
    // from every manifest. Revisit the count when changing the fixture.
    assert_eq!(UNROUTED.len(), 33);
    assert_eq!(
        UNROUTED.iter().collect::<BTreeSet<_>>().len(),
        UNROUTED.len()
    );
    let ids: BTreeSet<_> = SUBSCRIBERS.iter().map(|&(id, _)| id).collect();
    assert_eq!(ids.len(), SUBSCRIBERS.len());
    assert_eq!(ids, all_modules().iter().map(|m| m.module_id).collect());
    let mut expected = BTreeSet::new();
    for &(id, wires) in SUBSCRIBERS {
        for &wire in wires {
            assert!(expected.insert((id, wire.to_owned())), "{id}/{wire}");
            assert!(!UNROUTED.contains(&wire), "{id}/{wire}");
        }
        if id == "music" {
            assert!(wires.is_empty());
        }
    }
    for &(id, wire) in DECLARED_ONLY {
        assert!(
            names.contains(wire) && expected.insert((id, wire.to_owned())),
            "{id}/{wire}"
        );
    }
    for module in all_modules() {
        for declared in module.events_consumed {
            let name = declared.to_ascii_uppercase();
            assert!(
                expected.remove(&(module.module_id, name)),
                "{}/{declared}",
                module.module_id
            );
        }
    }
    assert!(expected.is_empty(), "missing declarations: {expected:?}");
}

#[test]
fn every_module_accepts_only_its_reviewed_events_and_typed_capability() {
    let config = plan(rows("guild-a", 1, "live", &["active"]));
    for wire in wire_names() {
        let event = scoped(wire, "guild-a");
        for &(id, expected) in SUBSCRIBERS {
            let outcome = if UNROUTED.contains(&wire) {
                Unsupported
            } else if expected.contains(&wire) {
                Subscribed
            } else {
                Excluded
            };
            exercise(&config, id, &event, "guild-a", outcome);
        }
    }
}

#[test]
fn a_stale_plan_cannot_authorize_a_wildcard_guild_even_when_all_scopes_match() {
    let guild = "tenant*west";
    let mut config = plan(rows(guild, 1, "live", &["active"]));
    let message = |id: &str| frame("MESSAGE_CREATE", json!({"guild_id": id, "content": "*"}));
    let event = message(guild);
    assert_eq!(event.payload["content"], "*");
    exercise(&config, "utilities", &event, guild, Subscribed);

    // A deserialized plan can disagree with today's compiler rules.
    config.guild_id = "*".into();
    exercise(&config, "utilities", &message("*"), "*", InvalidScope);
}

#[test]
fn only_consistent_guild_frames_reach_subscribed_handlers() {
    let a = plan(rows("guild-a", 1, "live", &["active"]));
    let b = plan(rows("guild-b", 1, "live", &["active"]));
    for &(id, wires) in SUBSCRIBERS {
        for &wire in wires {
            let event = scoped(wire, "guild-a");
            exercise(&a, id, &event, "guild-b", InvalidScope);
            exercise(&b, id, &event, "guild-a", InvalidScope);
            exercise(&b, id, &scoped(wire, "guild-b"), "guild-b", Subscribed);
            let mut changed = event.clone();
            changed.payload["guild_id"] = json!("guild-b");
            exercise(&a, id, &changed, "guild-a", InvalidScope);
            let mut control = event.clone();
            control.source_op = 10;
            exercise(&a, id, &control, "guild-a", Unsupported);

            // Only a guild lifecycle event may use its own ID as the guild.
            let bare = frame(wire, json!({"id":"guild-a"}));
            if wire == "GUILD_UPDATE" {
                exercise(&a, id, &bare, "guild-a", Subscribed);
                let conflicting = frame(wire, json!({"id":"guild-a","guild_id":"guild-b"}));
                exercise(&a, id, &conflicting, "guild-a", InvalidScope);
            } else {
                exercise(&a, id, &bare, "guild-a", InvalidScope);
                let partial = frame(wire, json!({"guild_id":"guild-a"}));
                exercise(&a, id, &partial, "guild-a", Subscribed);
            }
            if !matches!(event.event_type, Kind::Unknown(_)) {
                let mut shadow = event;
                shadow.event_type = Kind::Unknown(wire.into());
                exercise(&a, id, &shadow, "guild-a", InvalidScope);
            }
        }
    }
}

#[test]
fn inactive_and_ambiguous_inputs_remove_every_route_before_dispatch() {
    let changes: &[(&str, &[&str])] = &[
        ("disabled", &["active"]),
        ("draft", &["active"]),
        ("live", &[]),
        ("live", &["expired"]),
        ("live", &["revoked"]),
        ("live", &["active", "active"]),
        ("live", &["active", "revoked"]),
    ];
    for (version, &(state, grants)) in (2..).zip(changes) {
        let config = plan(rows("guild-a", version, state, grants));
        assert!(config.event_routes.is_empty() && config.feature_flags.is_empty());
        for &(id, wires) in SUBSCRIBERS {
            for &wire in wires {
                exercise(&config, id, &scoped(wire, "guild-a"), "guild-a", Excluded);
            }
        }
    }
}

#[test]
fn revoking_one_grant_leaves_other_edit_handlers_and_guilds_unchanged() {
    const TRANSLATIONS: &str = "translations-and-language-mesh";
    let mut revoked = rows("guild-a", 2, "live", &["active"]);
    revoked
        .entitlements
        .iter_mut()
        .find(|r| r.module_id == TRANSLATIONS)
        .unwrap()
        .state = "revoked".into();
    for (config, expected) in [
        (plan(rows("guild-a", 1, "live", &["active"])), Subscribed),
        (plan(revoked), Excluded),
        (plan(rows("guild-b", 2, "live", &["active"])), Subscribed),
    ] {
        let guild = &config.guild_id;
        for wire in ["MESSAGE_CREATE", "MESSAGE_UPDATE", "MESSAGE_DELETE"] {
            let event = scoped(wire, guild);
            for &(id, wires) in SUBSCRIBERS {
                let outcome = if id == TRANSLATIONS {
                    expected
                } else if wires.contains(&wire) {
                    Subscribed
                } else {
                    Excluded
                };
                exercise(&config, id, &event, guild, outcome);
            }
        }
    }
}

#[test]
fn a_duplicated_receiver_disables_only_that_handler_on_that_wire() {
    let mut config = plan(rows("guild-a", 1, "live", &["active"]));
    for &(target, wires) in SUBSCRIBERS {
        for &wire in wires {
            // Simulate a disagreement introduced after compilation. Siblings
            // on this frame and the target's other routes must stay usable.
            config
                .event_routes
                .get_mut(wire)
                .unwrap()
                .push(target.into());
            for &(id, expected) in SUBSCRIBERS {
                for &other in expected {
                    if id == target || other == wire {
                        let outcome = if id == target && other == wire {
                            Excluded
                        } else {
                            Subscribed
                        };
                        exercise(&config, id, &scoped(other, "guild-a"), "guild-a", outcome);
                    }
                }
            }
            assert_eq!(
                config.event_routes.get_mut(wire).unwrap().pop().as_deref(),
                Some(target)
            );
        }
    }
}

#[test]
fn the_bot_rejects_a_roadmap_receiver_even_if_the_plan_claims_it_is_live() {
    const WIRE: &str = "VOICE_STATE_UPDATE";
    let mut config = plan(rows("guild-a", 1, "live", &["active"]));
    let music = config
        .compiled_modules
        .iter_mut()
        .find(|m| m.module_id == "music")
        .unwrap();
    assert!(!music.enabled && !music.locked_by_entitlement);
    // The compiler already excludes the roadmap entry. Simulate a stale
    // external plan so the bot must independently enforce launch status.
    music.enabled = true;
    music.event_routes.push(WIRE.into());
    let key = format!("music.route:{WIRE}");
    music.feature_flags.insert(key.clone(), true);
    config.feature_flags.insert(key, true);
    config.disabled_modules.retain(|id| id != "music");
    config.enabled_modules.push("music".into());
    config
        .event_routes
        .get_mut(WIRE)
        .unwrap()
        .push("music".into());

    let event = scoped(WIRE, "guild-a");
    exercise(&config, "music", &event, "guild-a", Excluded);
    exercise(&config, "voice-features", &event, "guild-a", Subscribed);
}

#[test]
fn selecting_one_event_does_not_subscribe_any_other_event() {
    let enabled = rows("guild-a", 1, "live", &["active"]);
    let wires: BTreeSet<_> = SUBSCRIBERS
        .iter()
        .flat_map(|(_, names)| names.iter().copied())
        .collect();
    for selected in wires {
        let mut input = enabled.clone();
        let key = format!("route:{selected}");
        for row in &mut input.module_settings {
            if row.setting_key != key {
                row.setting_value = "false".into();
            }
        }
        let config = plan(input);
        for &(id, names) in SUBSCRIBERS {
            for &wire in names {
                let outcome = if wire == selected {
                    Subscribed
                } else {
                    Excluded
                };
                exercise(&config, id, &scoped(wire, "guild-a"), "guild-a", outcome);
            }
        }
    }
}

#[test]
fn ambiguous_nested_identities_never_reach_subscribed_handlers() {
    let config = plan(rows("guild-a", 1, "live", &["active"]));
    let context = DispatchContext {
        guild_id: Some("guild-a".into()),
        shard_id: None,
        event_sequence: Some(17),
        capabilities: vec![Capability::DiscordModeration],
    };
    for (id, wire, unique, duplicates) in [
        (
            "onboarding-welcome-and-goodbye",
            "GUILD_MEMBER_ADD",
            r#""user":{"id":"member"}"#,
            [
                r#""user":null,"u\u0073er":{"id":"member"}"#,
                r#""user":{"id":"other","i\u0064":"member"}"#,
                r#""user":{"id":"member","id":"member"}"#,
            ],
        ),
        (
            "tickets-and-transcripts",
            "INTERACTION_CREATE",
            r#""member":{"user":{"id":"opener"}}"#,
            [
                r#""member":null,"m\u0065mber":{"user":{"id":"opener"}}"#,
                r#""member":{"user":{"id":"other"},"user":{"id":"opener"}}"#,
                r#""member":{"user":{"\u0069d":null,"id":"opener"}}"#,
            ],
        ),
        (
            "advanced-economy-and-mini-games",
            "MESSAGE_CREATE",
            r#""author":{"id":"sender"}"#,
            [
                r#""author":{"id":"sender"},"author":{"id":"sender"}"#,
                r#""author":null,"\u0061uthor":{"id":"sender"}"#,
                r#""author":{"id":"other","id":"sender"}"#,
            ],
        ),
    ] {
        for data_first in [false, true] {
            let probe = Probe {
                id,
                selected: Cell::new(0),
                checks: Cell::new(0),
                calls: Cell::new(0),
            };
            let input = |identity: &str| {
                // Identically named fields outside the consumed paths remain opaque.
                let data = format!(
                    r#"{{"guild_id":"guild-a","extra":[{{"user":null,"user":{{}}}}],{identity}}}"#
                );
                if data_first {
                    format!(r#"{{"d":{data},"s":17,"op":0,"t":"{wire}"}}"#)
                } else {
                    format!(r#"{{"op":0,"t":"{wire}","s":17,"d":{data}}}"#)
                }
            };
            let deliver = |raw: &str| {
                RawGatewayEvent::from_json_str(raw).map(|decoded| {
                    let event = Event::from_raw(decoded).unwrap();
                    dispatch_compiled(&config, &probe, &event, &context)
                })
            };
            let control = input(unique);
            assert!(matches!(deliver(&control), Ok(DispatchResult::Dispatched)));
            let collapsed: Value = serde_json::from_str(&control).unwrap();
            for duplicate in duplicates {
                let raw = input(duplicate);
                // Ordinary JSON parsing would erase the conflict and pass this control.
                assert!(serde_json::from_str::<Value>(&raw).unwrap() == collapsed);
                assert!(deliver(&raw).is_err());
            }
            assert_eq!(
                (probe.selected.get(), probe.checks.get(), probe.calls.get()),
                (1, 1, 1)
            );
        }
    }
}

#[test]
fn compiled_dispatch_accepts_the_last_worker_version_but_no_wider_json_versions() {
    let guild = "guild-a";
    let mut config = plan(rows(guild, i64::MAX - 1, "live", &["active"]));
    let limit = i64::MAX as u64;
    assert_eq!(config.version, limit);
    let message = scoped("MESSAGE_CREATE", guild);
    let mut control = message.clone();
    control.source_op = 10;
    let check = |candidate: &CompiledRuntimeConfig, expected| {
        for id in ["utilities", "translations-and-language-mesh"] {
            exercise(candidate, id, &message, guild, expected);
            exercise(candidate, id, &control, guild, Unsupported);
        }
    };
    check(&config, Subscribed);

    // The public JSON type can represent versions the worker cannot issue.
    for version in [0, limit + 1, u64::MAX] {
        config.version = version;
        let encoded = serde_json::to_string(&config).unwrap();
        let forged: CompiledRuntimeConfig = serde_json::from_str(&encoded).unwrap();
        assert_eq!(forged.version, version);
        check(&forged, InvalidScope);
    }
}
