//! Validate the integrity of a supplied context for one preselected subject.
//! This evaluator does not authenticate actors or resolve guild membership.

use tjarvis_auth::{
    evaluate_permission,
    AuthoritySource::{DiscordAdministrator, ManageGuild, Manual, Owner, Tjarvis},
    PermissionDecision, PermissionDecisionContext, PermissionDecisionRequest, PermissionGrant,
    PermissionLevel::{Admin, Edit, View},
    PermissionScope::{self, Guild, Module},
};

fn events() -> PermissionScope {
    Module("events".into())
}

fn context() -> PermissionDecisionContext {
    let grant = PermissionGrant {
        source: Manual,
        scope: events(),
        level: View,
        granted_to: "fixture:subject-A".into(),
    };
    PermissionDecisionContext {
        authorities: vec![],
        manual_grants: vec![grant.clone()],
        tjarvis_grants: vec![PermissionGrant {
            source: Tjarvis,
            level: Edit,
            ..grant
        }],
        hard_denials: vec![],
    }
}

fn decide(ctx: &PermissionDecisionContext, scope: PermissionScope) -> PermissionDecision {
    evaluate_permission(
        ctx,
        PermissionDecisionRequest {
            scope,
            requested_level: View,
        },
    )
}

fn assert_denied(decision: PermissionDecision) {
    assert!(!decision.granted && decision.hard_denied, "{decision:?}");
    assert_eq!(decision.effective_level, None);
    assert!(decision.reasons.iter().any(|reason| reason.hard_denial));
    for reason in decision.reasons {
        assert!(!reason.code.contains("fixture:"));
        assert!(!reason.message.contains("fixture:"));
    }
}

#[test]
fn subject_is_opaque_and_must_be_consistent_across_sources_and_scopes() {
    let mut valid = context();
    valid.hard_denials.push(Module("music".into()));
    let allowed = decide(&valid, events());
    assert!(allowed.granted && !allowed.hard_denied);
    assert_eq!(allowed.effective_level, Some(Edit));

    for scope in [events(), Guild, Module("utilities".into())] {
        for manual in [true, false] {
            let mut ctx = context();
            let grants = if manual {
                &mut ctx.manual_grants
            } else {
                &mut ctx.tjarvis_grants
            };
            grants[0].scope = scope.clone();
            grants[0].granted_to = "fixture:subject-a".into();
            assert_denied(decide(&ctx, events()));
        }
    }
}

#[test]
fn one_list_cannot_combine_subjects_in_either_order() {
    for manual in [true, false] {
        let mut ctx = context();
        let grants = if manual {
            ctx.tjarvis_grants.clear();
            &mut ctx.manual_grants
        } else {
            ctx.manual_grants.clear();
            &mut ctx.tjarvis_grants
        };
        let mut foreign = grants[0].clone();
        foreign.granted_to = "fixture:subject-B".into();
        foreign.level = Admin;
        grants.push(foreign);
        assert_denied(decide(&ctx, events()));
        ctx.manual_grants.reverse();
        ctx.tjarvis_grants.reverse();
        assert_denied(decide(&ctx, events()));
    }
}

#[test]
fn malformed_subjects_fail_even_with_consistent_grants() {
    for subject in [
        "",
        "  ",
        " fixture:A",
        "fixture:A ",
        "fixture:A\0B",
        "fixture:A\nB",
    ] {
        let mut ctx = context();
        ctx.manual_grants[0].granted_to = subject.into();
        ctx.tjarvis_grants[0].granted_to = subject.into();
        assert_denied(decide(&ctx, events()));
    }
}

#[test]
fn standalone_wildcard_cannot_establish_one_recipient_even_with_admin_authority() {
    for (manual, internal) in [(true, false), (false, true), (true, true)] {
        for authorities in [vec![], vec![Owner], vec![DiscordAdministrator]] {
            let mut ctx = context();
            ctx.authorities = authorities;
            if !manual {
                ctx.manual_grants.clear();
            }
            if !internal {
                ctx.tjarvis_grants.clear();
            }
            for grant in ctx.manual_grants.iter_mut().chain(&mut ctx.tjarvis_grants) {
                grant.granted_to = "fixture:subject*west".into();
            }
            assert!(decide(&ctx, events()).granted);
            for grant in ctx.manual_grants.iter_mut().chain(&mut ctx.tjarvis_grants) {
                grant.granted_to = "*".into();
            }
            for scope in [events(), Guild] {
                let denied = decide(&ctx, scope);
                assert!(!denied.granted, "wildcard recipient was authorized");
                assert!(denied
                    .reasons
                    .iter()
                    .any(|reason| reason.code == "invalid_permission_input"));
                assert_denied(denied);
            }
        }
    }
}

#[test]
fn a_grant_must_belong_to_its_declared_source_list() {
    for source in [Manual, Tjarvis, ManageGuild, Owner, DiscordAdministrator] {
        if source != Manual {
            let mut ctx = context();
            ctx.manual_grants[0].source = source.clone();
            assert_denied(decide(&ctx, events()));
        }
        if source != Tjarvis {
            let mut ctx = context();
            ctx.tjarvis_grants[0].source = source;
            assert_denied(decide(&ctx, events()));
        }
    }
}

#[test]
fn malformed_module_references_block_even_admin_authority() {
    for id in [
        "",
        " ",
        " events",
        "events ",
        "events\0",
        "Events",
        "unregistered",
    ] {
        for authority in [Owner, DiscordAdministrator] {
            let mut ctx = context();
            ctx.authorities.push(authority);
            let invalid = Module(id.into());
            assert_denied(decide(&ctx, invalid.clone()));
            ctx.hard_denials.push(invalid.clone());
            assert_denied(decide(&ctx, events()));
            ctx.hard_denials.clear();
            ctx.manual_grants[0].scope = invalid.clone();
            assert_denied(decide(&ctx, events()));
            ctx.manual_grants[0].scope = events();
            ctx.tjarvis_grants[0].scope = invalid;
            assert_denied(decide(&ctx, Guild));
        }
    }
}

#[test]
fn roadmap_requests_are_closed_and_exact_denials_take_precedence() {
    let mut ctx = context();
    ctx.authorities.push(Owner);
    assert_denied(decide(&ctx, Module("music".into())));
    ctx.manual_grants[0].granted_to.clear();
    ctx.hard_denials.push(events());
    let denied = decide(&ctx, events());
    assert_eq!(denied.reasons[0].code, "hard_deny_scope");
    assert_denied(denied);
}

#[test]
fn admin_authority_does_not_repair_a_mixed_or_mislabeled_context() {
    for authority in [Owner, DiscordAdministrator] {
        let mut ctx = context();
        ctx.authorities.push(authority);
        assert!(decide(&ctx, Guild).granted);
        let mut mixed = ctx.clone();
        mixed.tjarvis_grants[0].granted_to = "fixture:subject-B".into();
        ctx.manual_grants[0].source = Tjarvis;
        for invalid in [mixed, ctx] {
            let decision = decide(&invalid, Guild);
            assert_eq!(decision.reasons[0].code, "invalid_permission_input");
            assert_denied(decision);
        }
    }
}
