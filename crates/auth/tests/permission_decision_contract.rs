use tjarvis_auth::{
    evaluate_permission, AuthoritySource, PermissionDecisionContext, PermissionDecisionRequest,
    PermissionGrant, PermissionLevel, PermissionScope,
};

#[test]
fn owner_grants_admin() {
    let context = PermissionDecisionContext {
        authorities: vec![AuthoritySource::Owner],
        manual_grants: vec![],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    };

    let decision = evaluate_permission(
        &context,
        PermissionDecisionRequest {
            scope: PermissionScope::Guild,
            requested_level: PermissionLevel::Admin,
        },
    );

    assert!(decision.granted);
    assert_eq!(decision.effective_level, Some(PermissionLevel::Admin));
    assert!(!decision.hard_denied);
    assert!(!decision.soft_warning);
}

#[test]
fn discord_administrator_grants_admin() {
    let context = PermissionDecisionContext {
        authorities: vec![AuthoritySource::DiscordAdministrator],
        manual_grants: vec![],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    };

    let decision = evaluate_permission(
        &context,
        PermissionDecisionRequest {
            scope: PermissionScope::Guild,
            requested_level: PermissionLevel::Admin,
        },
    );

    assert!(decision.granted);
    assert_eq!(decision.effective_level, Some(PermissionLevel::Admin));
    assert!(!decision.hard_denied);
    assert!(!decision.soft_warning);
}

#[test]
fn manage_guild_alone_does_not_grant_access() {
    let context = PermissionDecisionContext {
        authorities: vec![AuthoritySource::ManageGuild],
        manual_grants: vec![],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    };

    let guild_access = evaluate_permission(
        &context,
        PermissionDecisionRequest {
            scope: PermissionScope::Guild,
            requested_level: PermissionLevel::Admin,
        },
    );
    assert!(!guild_access.granted);
    assert!(!guild_access.hard_denied);
    assert!(guild_access.soft_warning);

    let module_access = evaluate_permission(
        &context,
        PermissionDecisionRequest {
            scope: PermissionScope::Module("events".to_string()),
            requested_level: PermissionLevel::Edit,
        },
    );
    assert!(!module_access.granted);
    assert!(!module_access.hard_denied);
    assert!(module_access.soft_warning);
}

#[test]
fn manual_module_grant_can_grant_scoped_access() {
    let context = PermissionDecisionContext {
        authorities: vec![],
        manual_grants: vec![PermissionGrant {
            source: AuthoritySource::Manual,
            scope: PermissionScope::Module("events".to_string()),
            level: PermissionLevel::Edit,
            granted_to: "user-1".to_string(),
        }],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    };

    let decision = evaluate_permission(
        &context,
        PermissionDecisionRequest {
            scope: PermissionScope::Module("events".to_string()),
            requested_level: PermissionLevel::Edit,
        },
    );

    assert!(decision.granted);
    assert_eq!(decision.effective_level, Some(PermissionLevel::Edit));
    assert!(!decision.hard_denied);
}

#[test]
fn insufficient_level_denies_publish_or_admin_operations() {
    let context = PermissionDecisionContext {
        authorities: vec![],
        manual_grants: vec![PermissionGrant {
            source: AuthoritySource::Manual,
            scope: PermissionScope::Module("events".to_string()),
            level: PermissionLevel::Edit,
            granted_to: "user-1".to_string(),
        }],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    };

    let publish_decision = evaluate_permission(
        &context,
        PermissionDecisionRequest {
            scope: PermissionScope::Module("events".to_string()),
            requested_level: PermissionLevel::Publish,
        },
    );
    assert!(!publish_decision.granted);
    assert_eq!(
        publish_decision.effective_level,
        Some(PermissionLevel::Edit)
    );
    assert!(publish_decision.soft_warning);

    let admin_decision = evaluate_permission(
        &context,
        PermissionDecisionRequest {
            scope: PermissionScope::Module("events".to_string()),
            requested_level: PermissionLevel::Admin,
        },
    );
    assert!(!admin_decision.granted);
    assert_eq!(admin_decision.effective_level, Some(PermissionLevel::Edit));
    assert!(admin_decision.soft_warning);
}

#[test]
fn hard_denies_and_soft_warnings_distinguishable() {
    let hard_deny_context = PermissionDecisionContext {
        authorities: vec![],
        manual_grants: vec![],
        tjarvis_grants: vec![],
        hard_denials: vec![PermissionScope::Module("music".to_string())],
    };
    let hard_denial = evaluate_permission(
        &hard_deny_context,
        PermissionDecisionRequest {
            scope: PermissionScope::Module("music".to_string()),
            requested_level: PermissionLevel::Admin,
        },
    );
    assert!(!hard_denial.granted);
    assert!(hard_denial.hard_denied);
    assert!(!hard_denial.soft_warning);

    let soft_warning_context = PermissionDecisionContext {
        authorities: vec![AuthoritySource::ManageGuild],
        manual_grants: vec![],
        tjarvis_grants: vec![],
        hard_denials: vec![],
    };
    let soft_warning = evaluate_permission(
        &soft_warning_context,
        PermissionDecisionRequest {
            scope: PermissionScope::Guild,
            requested_level: PermissionLevel::Admin,
        },
    );
    assert!(!soft_warning.granted);
    assert!(!soft_warning.hard_denied);
    assert!(soft_warning.soft_warning);
}
