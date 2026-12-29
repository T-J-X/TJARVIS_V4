//! Two fictional nameplates for a private, test-only owner preview.
//! No runtime route, identity change, authenticated session or delivery.
//! The registry still disables aliases. Its combined module grant does
//! not establish paid personalization or any leaderboard rights.

use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_auth::{
    evaluate_permission, AuthoritySource, PermissionDecisionContext, PermissionDecisionRequest,
    PermissionGrant, PermissionLevel, PermissionScope,
};
use tjarvis_core::{
    EntitlementInput, GuildModuleInput, ModuleDeploymentState, RawCompilerInput,
    RuntimeConfigCompiler,
};
use tjarvis_modules::{
    module_definition,
    personalizer::{VanityBinding, VanityMatches, VanityRoute},
};
use tjarvis_webhooks::{WebhookAlias, WebhookAliasId, WebhookAliasScope};

const MODULE: &str = "bot-personalizer-and-leaderboard";
const ACTOR: &str = "fixture-owner";
const CHANNEL: &str = "fixture-channel";
const PREVIEW: &str = "preview-name";

#[derive(Clone, Copy, PartialEq, Eq)]
struct Scope {
    guild: &'static str,
    at: SystemTime,
}

const A: Scope = Scope {
    guild: "fixture-a",
    at: UNIX_EPOCH,
};
const B: Scope = Scope {
    guild: "fixture-b",
    ..A
};

#[derive(Clone, Copy)]
struct Request {
    scope: Scope,
    actor: &'static str,
    operation: &'static str,
    alias_id: &'static str,
    channel: &'static str,
}

const FIRST: Request = Request {
    scope: A,
    actor: ACTOR,
    operation: PREVIEW,
    alias_id: "acorn",
    channel: CHANNEL,
};
const SECOND: Request = Request {
    alias_id: "pebble",
    ..FIRST
};

// Separate, synthetic facts. No billing product, purchaser or role mapping.
#[derive(Clone, Copy)]
struct Coverage {
    scope: Scope,
    for_personalization: bool,
    paid: bool,
}

#[derive(Clone)]
struct OwnerCheck {
    scope: Scope,
    authenticated_actor: &'static str,
    guild_owner: &'static str,
    operation: &'static str,
    approved: bool,
    permissions: PermissionDecisionContext,
}

#[derive(Clone)]
struct Destination {
    // A channel sync cannot renew a stale alias.
    channel_scope: Scope,
    alias_at: SystemTime,
    channel_id: &'static str,
    alias: WebhookAlias,
}

struct Evidence {
    plan_at: SystemTime,
    input: RawCompilerInput,
    coverage: Vec<Coverage>,
    owners: Vec<OwnerCheck>,
    destinations: Vec<Destination>,
}

fn owner_matches(request: Request, check: &OwnerCheck) -> bool {
    let actor = request.actor;
    let context = &check.permissions;
    if check.scope != request.scope
        || actor.is_empty()
        || actor == "*"
        || actor.trim() != actor
        || actor.chars().any(char::is_control)
        || check.authenticated_actor != actor
        || check.guild_owner != actor
        || !check.approved
        || request.operation != PREVIEW
        || check.operation != PREVIEW
        || !context.authorities.contains(&AuthoritySource::Owner)
        || context
            .manual_grants
            .iter()
            .chain(&context.tjarvis_grants)
            .any(|g| g.granted_to != actor)
    {
        return false;
    }
    [
        PermissionScope::Guild,
        PermissionScope::Module(MODULE.into()),
    ]
    .into_iter()
    .all(|scope| {
        evaluate_permission(
            context,
            PermissionDecisionRequest {
                scope,
                requested_level: PermissionLevel::Admin,
            },
        )
        .granted
    })
}

// Clear the last sample before testing the new selection. All lookups here
// are complete synthetic projections. Missing or ambiguous rows withhold it.
fn refresh(output: &mut Option<String>, scope: Scope, request: Request, facts: &Evidence) {
    *output = None;
    // Compare even a consistent bundle with the current server and time.
    if request.scope != scope {
        return;
    }
    let ([coverage], [owner]) = (facts.coverage.as_slice(), facts.owners.as_slice()) else {
        return;
    };
    if facts.plan_at != scope.at
        || facts.input.guild_id != scope.guild
        || coverage.scope != scope
        || !coverage.for_personalization
        || !coverage.paid
        || !owner_matches(request, owner)
    {
        return;
    }
    let Ok(plan) = RuntimeConfigCompiler.compile(facts.input.clone()) else {
        return;
    };
    if !plan.enabled_modules.iter().any(|id| id == MODULE) {
        return;
    }

    // Check a hypothetical link without installing a real alias. The
    // displayed text comes exclusively from this closed pair of examples.
    let (name, link) = match request.alias_id {
        "acorn" => ("Acorn Scout", "fixture-link-1"),
        "pebble" => ("Pebble Post", "fixture-link-2"),
        _ => return,
    };
    let [target] = facts.destinations.as_slice() else {
        return;
    };
    let alias = &target.alias;
    if target.channel_scope != scope
        || target.alias_at != scope.at
        || target.channel_id != request.channel
        || alias.alias_name != name
        || alias.provider_ref_id != link
        || !alias.matches_delivery_scope(scope.guild, request.alias_id, MODULE, request.channel)
    {
        return;
    }
    *output = Some(format!(
        "{name} · Bot · Preview\nThe puzzle room opens at noon."
    ));
}

fn fixture(scope: Scope) -> Evidence {
    Evidence {
        plan_at: scope.at,
        input: RawCompilerInput {
            guild_id: scope.guild.into(),
            version: 1,
            guild_modules: vec![GuildModuleInput {
                guild_id: scope.guild.into(),
                module_id: MODULE.into(),
                state: ModuleDeploymentState::Live,
            }],
            module_settings: vec![],
            entitlements: vec![EntitlementInput {
                module_id: MODULE.into(),
                entitlement_type: "synthetic".into(),
                state: "active".into(),
            }],
        },
        coverage: vec![Coverage {
            scope,
            for_personalization: true,
            paid: true,
        }],
        owners: vec![OwnerCheck {
            scope,
            authenticated_actor: ACTOR,
            guild_owner: ACTOR,
            operation: PREVIEW,
            approved: true,
            permissions: PermissionDecisionContext {
                authorities: vec![AuthoritySource::Owner],
                manual_grants: vec![],
                tjarvis_grants: vec![],
                hard_denials: vec![],
            },
        }],
        destinations: vec![Destination {
            channel_scope: scope,
            alias_at: scope.at,
            channel_id: CHANNEL,
            alias: WebhookAlias::new(
                WebhookAliasId::new("acorn"),
                scope.guild,
                "Acorn Scout",
                "fixture-link-1",
                CHANNEL,
                WebhookAliasScope::with_module_and_channel(MODULE, CHANNEL),
                true,
            ),
        }],
    }
}

#[track_caller]
fn withhold(change: impl FnOnce(&mut Request, &mut Evidence)) {
    let mut facts = fixture(A);
    let mut request = FIRST;
    let mut output = None;
    refresh(&mut output, A, request, &facts);
    assert!(output.is_some());
    change(&mut request, &mut facts);
    refresh(&mut output, A, request, &facts);
    assert!(output.is_none());
}

#[test]
fn changing_the_selection_or_server_discards_the_previous_sample() {
    let mut facts = fixture(A);
    let mut output = None;
    refresh(&mut output, A, FIRST, &facts);
    assert_eq!(
        output.as_deref(),
        Some("Acorn Scout · Bot · Preview\nThe puzzle room opens at noon.")
    );
    refresh(&mut output, A, SECOND, &facts);
    assert!(output.is_none());
    let alias = &mut facts.destinations[0].alias;
    alias.id = WebhookAliasId::new("pebble");
    alias.alias_name = "Pebble Post".into();
    alias.provider_ref_id = "fixture-link-2".into();
    refresh(&mut output, A, SECOND, &facts);
    assert_eq!(
        output.as_deref(),
        Some("Pebble Post · Bot · Preview\nThe puzzle room opens at noon.")
    );

    // Keep both name and channel fixed. The guild change alone must clear it.
    let first = fixture(A);
    refresh(&mut output, A, FIRST, &first);
    assert!(output.is_some());
    let switched = Request { scope: B, ..FIRST };
    refresh(&mut output, B, switched, &first);
    assert!(output.is_none());
    let mut other = fixture(B);
    refresh(&mut output, B, switched, &other);
    assert!(output.is_some());
    other.coverage[0].paid = false;
    refresh(&mut output, B, switched, &other);
    assert!(output.is_none());
}

#[test]
fn the_compiled_grant_and_paid_personalization_are_independent() {
    for state in [
        ModuleDeploymentState::Draft,
        ModuleDeploymentState::Disabled,
    ] {
        withhold(|_, f| f.input.guild_modules[0].state = state);
    }
    withhold(|_, f| f.input.entitlements.clear());
    withhold(|_, f| f.input.entitlements.push(f.input.entitlements[0].clone()));
    withhold(|_, f| f.input.entitlements[0].state = "revoked".into());
    withhold(|_, f| f.input.entitlements[0].module_id = "events".into());
    withhold(|_, f| f.input.guild_modules[0].guild_id = B.guild.into());
    withhold(|_, f| f.input = fixture(B).input);
    withhold(|_, f| f.coverage.clear());
    withhold(|_, f| f.coverage.push(f.coverage[0]));
    withhold(|_, f| f.coverage[0].for_personalization = false);
    for label in ["paid", "founder", "Free"] {
        withhold(|_, f| {
            f.input.entitlements[0].entitlement_type = label.into();
            f.coverage[0].paid = false;
        });
    }
}

#[test]
fn stale_future_or_foreign_evidence_fails_each_independent_check() {
    let later = Scope {
        at: UNIX_EPOCH + Duration::from_secs(1),
        ..A
    };
    let earlier = Scope {
        at: UNIX_EPOCH - Duration::from_secs(1),
        ..A
    };
    for scope in [earlier, later] {
        withhold(|_, f| f.plan_at = scope.at);
        withhold(|_, f| f.destinations[0].alias_at = scope.at);
    }
    for scope in [B, earlier, later] {
        withhold(|_, f| f.coverage[0].scope = scope);
        withhold(|_, f| f.owners[0].scope = scope);
        withhold(|_, f| f.destinations[0].channel_scope = scope);
    }
    withhold(|r, _| r.scope = later);
    let mut output = None;
    refresh(
        &mut output,
        later,
        Request {
            scope: later,
            ..FIRST
        },
        &fixture(later),
    );
    assert!(output.is_some());
}

#[test]
fn an_old_or_foreign_pair_cannot_restore_the_previous_preview() {
    let mut output = None;
    let facts = fixture(A);
    for current in [
        B,
        Scope {
            at: A.at + Duration::from_secs(1),
            ..A
        },
    ] {
        refresh(&mut output, A, FIRST, &facts);
        assert!(output.is_some());
        refresh(&mut output, current, FIRST, &facts);
        assert!(output.is_none());
    }
}

#[test]
fn permission_cannot_replace_current_ownership_or_authorize_a_different_operation() {
    withhold(|_, f| f.owners.clear());
    withhold(|_, f| f.owners[0].permissions.authorities.clear());
    withhold(|_, f| f.owners.push(f.owners[0].clone()));
    withhold(|r, _| r.actor = "other");
    withhold(|_, f| f.owners[0].authenticated_actor = "other");
    withhold(|_, f| f.owners[0].guild_owner = "other");
    withhold(|_, f| f.owners[0].approved = false);
    withhold(|_, f| f.owners[0].operation = "publish");
    withhold(|r, _| r.operation = "publish");
    withhold(|r, f| {
        r.operation = "leaderboard";
        f.owners[0].operation = r.operation;
    });
    withhold(|r, f| {
        r.actor = "*";
        f.owners[0].authenticated_actor = r.actor;
        f.owners[0].guild_owner = r.actor;
    });
    withhold(|_, f| {
        f.owners[0].permissions.authorities = vec![AuthoritySource::DiscordAdministrator]
    });
    for scope in [
        PermissionScope::Guild,
        PermissionScope::Module(MODULE.into()),
    ] {
        withhold(|_, f| f.owners[0].permissions.hard_denials.push(scope));
    }
    withhold(|_, f| {
        f.owners[0].permissions.manual_grants.push(PermissionGrant {
            source: AuthoritySource::Manual,
            granted_to: "other".into(),
            scope: PermissionScope::Module(MODULE.into()),
            level: PermissionLevel::Admin,
        })
    });
}

#[test]
fn approved_names_are_bound_to_the_selected_alias_and_synced_channel() {
    withhold(|_, f| f.destinations.clear());
    withhold(|_, f| f.destinations.push(f.destinations[0].clone()));
    withhold(|_, f| f.destinations[0].channel_id = "other");
    withhold(|r, _| r.channel = "other");
    withhold(|r, f| {
        r.alias_id = "unknown";
        f.destinations[0].alias.id = WebhookAliasId::new(r.alias_id);
    });
    for label in [
        "Pebble Post",
        "Acorn Scout ",
        "Acorn\u{202e} Scout",
        "Bot · Preview",
        "@everyone",
        "<b>Acorn Scout</b>",
    ] {
        withhold(|_, f| f.destinations[0].alias.alias_name = label.into());
    }
    withhold(|_, f| f.destinations[0].alias.provider_ref_id = "other".into());
    withhold(|_, f| f.destinations[0].alias.id = WebhookAliasId::new("other"));
    withhold(|_, f| f.destinations[0].alias.enabled = false);
    withhold(|_, f| f.destinations[0].alias.guild_id = B.guild.into());
    withhold(|_, f| f.destinations[0].alias.scope = WebhookAliasScope::with_module("events"));
    withhold(|_, f| f.destinations[0].alias.scope = WebhookAliasScope::with_channel("other"));
    withhold(|_, f| {
        let alias = &mut f.destinations[0].alias;
        alias.scope = WebhookAliasScope::global();
        alias.target_channel_id = "retargeted".into();
    });
}

#[test]
fn the_mockup_never_enables_alias_delivery_or_a_leaderboard_link() {
    let module = module_definition(MODULE).unwrap();
    assert!(!module.aliases_supported && !module.webhooks_requested);
    let mut facts = fixture(A);
    let before = RuntimeConfigCompiler.compile(facts.input.clone()).unwrap();
    let row = VanityBinding {
        guild_id: A.guild,
        slug: "fixture-board",
        enabled: true,
    };
    let route = VanityRoute::pin(A.guild, "fixture-board").unwrap();
    let rows = [row];
    let binding = || VanityMatches {
        queried_guild_id: A.guild,
        queried_slug: "fixture-board",
        rows: &rows,
        as_of: A.at,
        complete: true,
    };
    let mut output = None;
    refresh(&mut output, A, FIRST, &facts);
    assert!(output.is_some());
    assert!(!route.matches_current(A.guild, A.at, None));
    assert!(route.matches_current(A.guild, A.at, Some(binding())));
    facts.coverage.clear();
    refresh(&mut output, A, FIRST, &facts);
    assert!(output.is_none());
    // A valid vanity binding is independent of the mock personalization check.
    assert!(route.matches_current(A.guild, A.at, Some(binding())));
    let after = RuntimeConfigCompiler.compile(facts.input).unwrap();
    assert_eq!(before, after);
    assert!(after.event_routes.is_empty() && after.feature_flags.is_empty());
}
