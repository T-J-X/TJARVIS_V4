//! Contexts contain grants already selected for one synthetic user and guild.
//! The evaluator receives no authenticated actor or tenant ID.

#[path = "../../../tests/fixtures/catalogue.rs"]
mod catalogue;

use tjarvis_auth::{
    evaluate_permission,
    AuthoritySource::{self, DiscordAdministrator, ManageGuild, Manual, Owner, Tjarvis},
    PermissionDecision, PermissionDecisionContext, PermissionDecisionRequest, PermissionGrant,
    PermissionLevel::{self, Admin, Edit, Publish, View},
    PermissionScope::{self, Guild, Module},
};

// Keep expected levels independent of the evaluator's Ord implementation.
const LEVELS: [PermissionLevel; 4] = [View, Edit, Publish, Admin];

fn context() -> PermissionDecisionContext {
    PermissionDecisionContext {
        authorities: vec![],
        manual_grants: vec![],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    }
}

fn decide(
    context: &PermissionDecisionContext,
    scope: PermissionScope,
    requested_level: PermissionLevel,
) -> PermissionDecision {
    evaluate_permission(
        context,
        PermissionDecisionRequest {
            scope,
            requested_level,
        },
    )
}

fn grant(source: AuthoritySource, module: &str, level: PermissionLevel) -> PermissionGrant {
    PermissionGrant {
        source,
        scope: Module(module.into()),
        level,
        granted_to: "fixture-user".into(),
    }
}

#[test]
fn scoped_grants_never_exceed_their_module_or_level() {
    let scopes: Vec<_> = catalogue::LAUNCH
        .into_iter()
        .map(|id| Module(id.into()))
        .chain([Guild])
        .collect();
    for id in catalogue::LAUNCH {
        let granted_scope = Module(id.into());
        for (rank, level) in LEVELS.into_iter().enumerate() {
            let mut manual = context();
            manual.manual_grants.push(grant(Manual, id, level));
            let mut internal = context();
            internal.tjarvis_grants.push(grant(Tjarvis, id, level));
            for ctx in [manual, internal] {
                for scope in &scopes {
                    let in_scope = scope == &granted_scope;
                    for (required, request) in LEVELS.into_iter().enumerate() {
                        let result = decide(&ctx, scope.clone(), request);
                        assert_eq!(
                            result.granted,
                            in_scope && rank >= required,
                            "{ctx:?} {result:?}"
                        );
                        assert_eq!(
                            result.effective_level,
                            in_scope.then_some(level),
                            "{ctx:?} {result:?}"
                        );
                        assert!(!result.hard_denied, "{ctx:?} {result:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn manage_guild_cannot_supply_or_raise_a_module_grant() {
    for id in catalogue::LAUNCH {
        let mut ctx = context();
        ctx.authorities.push(ManageGuild);
        for level in LEVELS {
            let denied = decide(&ctx, Module(id.into()), level);
            assert!(!denied.granted && denied.soft_warning, "{denied:?}");
            assert_eq!(denied.effective_level, None, "{denied:?}");
        }
        for (manual, internal) in [(Edit, View), (View, Edit)] {
            ctx.manual_grants = vec![grant(Manual, id, manual)];
            ctx.tjarvis_grants = vec![grant(Tjarvis, id, internal)];
            let edit = decide(&ctx, Module(id.into()), Edit);
            assert!(edit.granted, "{edit:?}");
            let publish = decide(&ctx, Module(id.into()), Publish);
            assert!(!publish.granted, "{publish:?}");
            assert_eq!(publish.effective_level, Some(Edit), "{publish:?}");
        }
    }
}

#[test]
fn hard_denials_override_scoped_and_discord_authority_only_in_the_denied_module() {
    for (i, id) in catalogue::LAUNCH.into_iter().enumerate() {
        let other = catalogue::LAUNCH[(i + 1) % catalogue::LAUNCH.len()];
        for authorities in [vec![], vec![Owner], vec![DiscordAdministrator]] {
            let mut ctx = context();
            ctx.authorities = authorities;
            ctx.manual_grants.push(grant(Manual, id, Admin));
            ctx.tjarvis_grants.push(grant(Tjarvis, id, Admin));
            ctx.manual_grants.push(grant(Manual, other, View));
            ctx.hard_denials.push(Module(id.into()));
            for level in LEVELS {
                let denied = decide(&ctx, Module(id.into()), level);
                assert!(!denied.granted && denied.hard_denied, "{ctx:?} {denied:?}");
                assert_eq!(denied.effective_level, None, "{ctx:?} {denied:?}");
            }
            let expected = if ctx.authorities.is_empty() {
                View
            } else {
                Admin
            };
            let allowed = decide(&ctx, Module(other.into()), expected);
            assert!(
                allowed.granted && !allowed.hard_denied,
                "{ctx:?} {allowed:?}"
            );
            assert_eq!(
                allowed.effective_level,
                Some(expected),
                "{ctx:?} {allowed:?}"
            );
        }
    }
}
