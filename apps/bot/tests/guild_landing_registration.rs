//! Offline registration checks. The page label is an intentionally unknown test input.
use tjarvis_auth::{
    evaluate_permission,
    AuthoritySource::{DiscordAdministrator, Manual, Owner},
    PermissionDecisionContext, PermissionDecisionRequest, PermissionGrant,
    PermissionLevel::{Admin, Edit, Publish, View},
    PermissionScope::Module,
};
use tjarvis_core::{
    EntitlementInput, GuildModuleInput, ModuleDeploymentState, ModuleSettingInput,
    RawCompilerInput, RuntimeConfigCompiler,
};
use tjarvis_modules::{all_modules, is_launch_module, module_definition, LaunchStatus};

const PAGE: &str = "unregistered-page-fixture";
const EXISTING: [&str; 2] = [
    "bot-personalizer-and-leaderboard",
    "onboarding-welcome-and-goodbye",
];

#[test]
fn the_page_preview_leaves_the_launch_catalogue_unchanged() {
    let entries = all_modules();
    assert_eq!(entries.len(), 35);
    assert_eq!(
        entries
            .iter()
            .filter(|m| m.launch_status == LaunchStatus::Launch)
            .count(),
        34
    );
    assert_eq!(
        module_definition("music").unwrap().launch_status,
        LaunchStatus::Roadmap
    );
    assert!(module_definition(PAGE).is_none());
    assert!(!is_launch_module(PAGE));
}

#[test]
fn paid_and_founder_labels_cannot_enable_an_unregistered_page() {
    // Entitlement labels are opaque. A row alone cannot establish launch status.
    let grant = |id: &str, label: &str| EntitlementInput {
        module_id: id.into(),
        entitlement_type: label.into(),
        state: "active".into(),
    };
    for claim in [None, Some("paid"), Some("founder")] {
        let mut entitlements = Vec::from(EXISTING.map(|id| grant(id, "paid")));
        if let Some(label) = claim {
            entitlements.push(grant(PAGE, label));
        }
        let config = RuntimeConfigCompiler
            .compile(RawCompilerInput {
                guild_id: "fixture-guild".into(),
                version: 1,
                guild_modules: EXISTING
                    .into_iter()
                    .chain([PAGE])
                    .map(|id| GuildModuleInput {
                        guild_id: "fixture-guild".into(),
                        module_id: id.into(),
                        state: ModuleDeploymentState::Live,
                    })
                    .collect(),
                module_settings: vec![ModuleSettingInput {
                    module_id: PAGE.into(),
                    feature_key: "route:FIXTURE".into(),
                    feature_value: "true".into(),
                }],
                entitlements,
            })
            .unwrap();
        assert_eq!(config.enabled_modules, EXISTING);
        assert_eq!(config.disabled_modules, [PAGE]);
        let page = config
            .compiled_modules
            .iter()
            .find(|m| m.module_id == PAGE)
            .unwrap();
        if claim.is_none() {
            assert!(page.locked_by_entitlement);
        }
        assert!(!page.enabled && page.feature_flags.is_empty() && page.event_routes.is_empty());
        assert!(config.feature_flags.is_empty() && config.event_routes.is_empty());
    }
}

#[test]
fn existing_publish_grants_and_administrators_cannot_authorize_the_page() {
    for authorities in [vec![], vec![Owner], vec![DiscordAdministrator]] {
        let control = if authorities.is_empty() {
            Publish
        } else {
            Admin
        };
        let context = PermissionDecisionContext {
            authorities,
            manual_grants: EXISTING
                .map(|id| PermissionGrant {
                    source: Manual,
                    scope: Module(id.into()),
                    level: Publish,
                    granted_to: "fixture-viewer".into(),
                })
                .into(),
            tjarvis_grants: vec![],
            hard_denials: vec![],
        };
        let decide = |id: &str, requested_level| {
            evaluate_permission(
                &context,
                PermissionDecisionRequest {
                    scope: Module(id.into()),
                    requested_level,
                },
            )
        };
        for id in EXISTING {
            assert!(decide(id, control).granted);
        }
        for level in [View, Edit, Publish, Admin] {
            let decision = decide(PAGE, level);
            assert!(decision.hard_denied && !decision.granted);
            assert_eq!(decision.effective_level, None);
        }
    }
}
