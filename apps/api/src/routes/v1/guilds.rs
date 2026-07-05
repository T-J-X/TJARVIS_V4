use axum::extract::{Path, State};
use axum::Json;

use crate::app::AppState;
use crate::contracts::{
    AccessRule, AccessRuleCreate, AccessRuleUpdate, AccessRulesResponse, AccessSummaryResponse,
    ApiError, ApiResult, AuditLogResponse, GuildResponse, HealthResponse, HealthSeverity,
    ModuleActionResponse, ModuleHealthEntry, ModulesResponse, PermissionDecision,
    PermissionDecisionReason, PermissionHealthCheck, PermissionHealthState, SetupAuthorityGate,
    SetupBotInstallScopes, SetupBotInstallState, SetupBotInstallStatus, SetupBotInvitePlaceholder,
    SetupBotPermissionContract, SetupCompletion, SetupDiscordSyncReadiness, SetupDiscordSyncStatus,
    SetupPermissionSnapshot, SetupPublishReadiness, SetupResponse, SetupStarterModules, SetupStep,
    SetupStepId, SetupStepState, SyncResult, SyncStateResponse,
};

fn not_implemented(message: &'static str) -> ApiError {
    ApiError::not_implemented(message)
}

fn placeholder_decision(
    scope: &str,
    requested_level: &str,
    granted: bool,
    effective_level: Option<&str>,
    hard_denied: bool,
    soft_warning: bool,
    reasons: &[(&str, &str, bool, bool)],
) -> PermissionDecision {
    PermissionDecision {
        scope: scope.to_string(),
        requested_level: requested_level.to_string(),
        granted,
        effective_level: effective_level.map(ToString::to_string),
        hard_denied,
        soft_warning,
        reasons: reasons
            .iter()
            .map(|(code, message, reason_soft_warning, reason_hard_denial)| {
                PermissionDecisionReason {
                    code: (*code).to_string(),
                    message: (*message).to_string(),
                    soft_warning: *reason_soft_warning,
                    hard_denial: *reason_hard_denial,
                }
            })
            .collect(),
    }
}

pub async fn get_guild(
    State(_state): State<AppState>,
    Path(guild_id): Path<String>,
) -> ApiResult<GuildResponse> {
    Ok(Json(GuildResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        guild_id,
        name: None,
    }))
}

pub async fn get_setup(
    State(_state): State<AppState>,
    Path(guild_id): Path<String>,
) -> ApiResult<SetupResponse> {
    let steps = vec![
        SetupStep {
            id: SetupStepId::FirstRun,
            title: "First-run onboarding".to_string(),
            state: SetupStepState::Complete,
            blocking: false,
            message: "Initial onboarding state is scaffolded as incomplete for baseline setup."
                .to_string(),
            action_hint: "Open setup checklist".to_string(),
        },
        SetupStep {
            id: SetupStepId::AuthorityGate,
            title: "Owner/Admin gating".to_string(),
            state: SetupStepState::Ready,
            blocking: false,
            message: "Owner/Admin authority is derived from static scaffold context.".to_string(),
            action_hint: "Use the dashboard RBAC scaffold for manual grants.".to_string(),
        },
        SetupStep {
            id: SetupStepId::BotInstall,
            title: "Bot invite/install".to_string(),
            state: SetupStepState::InProgress,
            blocking: false,
            message: "Bot install is placeholder-scaffolded and not executed from this slice."
                .to_string(),
            action_hint: "Keep placeholder bot state until live install flow is wired.".to_string(),
        },
        SetupStep {
            id: SetupStepId::DiscordSync,
            title: "Discord object sync".to_string(),
            state: SetupStepState::InProgress,
            blocking: false,
            message: "Server channels and roles are represented by static seed state.".to_string(),
            action_hint: "Proceed through static sync placeholder state.".to_string(),
        },
        SetupStep {
            id: SetupStepId::PermissionHealth,
            title: "Permission health checks".to_string(),
            state: SetupStepState::Blocked,
            blocking: true,
            message: "One warning check remains for baseline publish readiness.".to_string(),
            action_hint: "Resolve warning checks in the access surface.".to_string(),
        },
        SetupStep {
            id: SetupStepId::StarterModules,
            title: "Starter module selection".to_string(),
            state: SetupStepState::InProgress,
            blocking: false,
            message: "Starter modules are scaffolded to canonical module IDs only.".to_string(),
            action_hint: "Pick starter modules from the module catalogue.".to_string(),
        },
        SetupStep {
            id: SetupStepId::PublishReadiness,
            title: "Publish/test readiness".to_string(),
            state: SetupStepState::Blocked,
            blocking: true,
            message: "Publish/test remain placeholder until runtime wiring.".to_string(),
            action_hint: "Complete permission and module selection placeholders first.".to_string(),
        },
        SetupStep {
            id: SetupStepId::Completion,
            title: "Completion".to_string(),
            state: SetupStepState::NotStarted,
            blocking: false,
            message: "Completion is blocked by unresolved readiness checks.".to_string(),
            action_hint: "Reach publish readiness to complete this setup scaffold.".to_string(),
        },
    ];

    Ok(Json(SetupResponse {
        guild_id,
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        first_run: true,
        steps: steps.clone(),
        authority_gate: SetupAuthorityGate {
            state: SetupStepState::Ready,
            owner: true,
            administrator: true,
            manage_guild_only: true,
            message: "Owner/Admin scope is satisfied in static scaffold.".to_string(),
            can_continue: true,
            blocking_reason: None,
        },
        bot_install: SetupBotInstallStatus {
            state: SetupBotInstallState::ReadyToAuthorize,
            installed: false,
            invite_link_available: false,
            message: "Bot install flow is intentionally placeholder-only.".to_string(),
            scopes: SetupBotInstallScopes {
                required_scopes: vec!["bot".to_string(), "applications.commands".to_string()],
                optional_scopes: vec!["applications.commands.permissions.update".to_string()],
                missing_scopes: vec!["bot".to_string()],
                prompt: "Authorize the placeholder app using static scopes.".to_string(),
            },
            permission_contracts: vec![SetupBotPermissionContract {
                permission_key: "discord.oauth.bot".to_string(),
                source: "contract".to_string(),
                scope: "global".to_string(),
                required: true,
                reason: "Bot install and scope contract is represented by static placeholders."
                    .to_string(),
            }],
            invite_placeholder: SetupBotInvitePlaceholder {
                url: "https://discord.com/oauth2/authorize?client_id=placeholder&scope=bot%20applications.commands".to_string(),
                available: false,
                placeholder: true,
                placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
            },
        },
        discord_sync: SetupDiscordSyncStatus {
            state: SetupStepState::InProgress,
            channels_synced: false,
            roles_synced: false,
            last_synced_at: Some("2026-07-05T00:00:00Z".to_string()),
            message: "Object sync state is represented from static placeholders.".to_string(),
            readiness: SetupDiscordSyncReadiness {
                state: SetupStepState::Blocked,
                required_targets: vec![
                    "guild_object_catalog".to_string(),
                    "guild_webhooks".to_string(),
                    "guild_commands".to_string(),
                ],
                completed_targets: vec!["guild_channels".to_string()],
                blocked_targets: vec!["guild_webhooks".to_string(), "guild_commands".to_string()],
                ready_for_publish: false,
                message: "Discord object sync readiness remains placeholder-only.".to_string(),
            },
        },
        permission_snapshot: SetupPermissionSnapshot {
            state: SetupStepState::Blocked,
            checks: vec![PermissionHealthCheck {
                capability: "discord.webhooks.manage".to_string(),
                state: PermissionHealthState::MissingPermission,
                scope: "module".to_string(),
                module_id: "translations-and-language-mesh".to_string(),
                blocking: true,
                message: "Webhook management placeholder check is not satisfied.".to_string(),
                fix_hint: "Populate webhook alias seed and module config in setup scaffold."
                    .to_string(),
            }],
            publish_ready: false,
            test_ready: false,
            note: "Health snapshot mirrors permission API shape in static mode.".to_string(),
        },
        starter_modules: SetupStarterModules {
            state: SetupStepState::InProgress,
            required_ids: vec!["server-management-and-automation".to_string()],
            starter_ids: vec![
                "server-management-and-automation".to_string(),
                "events".to_string(),
            ],
            selected_ids: vec!["events".to_string()],
            minimum_required: 1,
        },
        publish_readiness: SetupPublishReadiness {
            state: SetupStepState::Blocked,
            can_publish: false,
            can_test: false,
            blockers: vec!["permission_health".to_string(), "bot_install".to_string()],
            message: "Static gating prevents publish/test actions in scaffold slice.".to_string(),
        },
        completion: SetupCompletion {
            state: SetupStepState::NotStarted,
            completed: false,
            completed_at: None,
            next_step_id: Some(SetupStepId::PermissionHealth),
        },
    }))
}

pub async fn sync_guild(
    State(_state): State<AppState>,
    Path(_guild_id): Path<String>,
) -> Result<Json<SyncResult>, ApiError> {
    Err(not_implemented("POST /v1/guilds/{guild_id}/sync"))
}

pub async fn get_sync_state(
    State(_state): State<AppState>,
    Path(guild_id): Path<String>,
) -> ApiResult<SyncStateResponse> {
    Ok(Json(SyncStateResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        guild_id,
        state: "placeholder_not_ready".to_string(),
        last_sync_at: None,
    }))
}

pub async fn get_access_summary(
    State(_state): State<AppState>,
    Path(guild_id): Path<String>,
) -> ApiResult<AccessSummaryResponse> {
    let dashboard_access = placeholder_decision(
        "guild.dashboard",
        "Admin",
        false,
        None,
        false,
        false,
        &[(
            "permission_scaffold",
            "Auth/rbac interface is scaffold-only; dashboard access decisions are static.",
            false,
            false,
        )],
    );
    let module_permission_checks = vec![
        placeholder_decision(
            "module:events",
            "Edit",
            true,
            Some("Edit"),
            false,
            false,
            &[ (
                "manual_module_grant",
                "Manual grant slot in interface model for this module is pre-populated in scaffold.",
                false,
                false,
            ) ],
        ),
        placeholder_decision(
            "module:advanced-economy-and-mini-games",
            "Publish",
            false,
            None,
            false,
            true,
            &[(
                "insufficient_level",
                "Interface grant level is below required publish threshold.",
                true,
                false,
            )],
        ),
    ];

    Ok(Json(AccessSummaryResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        guild_id,
        access_tier: "placeholder".to_string(),
        active: false,
        permission_model: "Auth RBAC interface scaffold: View/Edit/Publish/Admin".to_string(),
        dashboard_access,
        module_permission_checks,
    }))
}

pub async fn list_modules(
    State(_state): State<AppState>,
    Path(guild_id): Path<String>,
) -> ApiResult<ModulesResponse> {
    Ok(Json(ModulesResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        guild_id,
        modules: vec![],
    }))
}

pub async fn upsert_module(
    State(_state): State<AppState>,
    Path((_guild_id, _module_id)): Path<(String, String)>,
) -> Result<Json<ModuleActionResponse>, ApiError> {
    Err(not_implemented(
        "PUT /v1/guilds/{guild_id}/modules/{module_id}",
    ))
}

pub async fn publish_module(
    State(_state): State<AppState>,
    Path((_guild_id, _module_id)): Path<(String, String)>,
) -> Result<Json<ModuleActionResponse>, ApiError> {
    Err(not_implemented(
        "POST /v1/guilds/{guild_id}/modules/{module_id}/publish",
    ))
}

pub async fn test_module(
    State(_state): State<AppState>,
    Path((_guild_id, _module_id)): Path<(String, String)>,
) -> Result<Json<ModuleActionResponse>, ApiError> {
    Err(not_implemented(
        "POST /v1/guilds/{guild_id}/modules/{module_id}/test",
    ))
}

pub async fn list_access_rules(
    State(_state): State<AppState>,
    Path(guild_id): Path<String>,
) -> ApiResult<AccessRulesResponse> {
    Ok(Json(AccessRulesResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        guild_id,
        permission_model: "Static scaffold contracts only; no runtime persistence.".to_string(),
        rules: vec![
            AccessRule {
                rule_id: "rule-manual-events-edit".to_string(),
                module_id: "events".to_string(),
                scope: "module:events".to_string(),
                permission_level: "Edit".to_string(),
                granted_to: "manual-interface:user-example".to_string(),
                grant_source: "manual".to_string(),
                soft_warning: false,
                hard_denial: false,
                rationale: "Manual interface grant placeholder for module-scoped edit access."
                    .to_string(),
            },
            AccessRule {
                rule_id: "rule-tjarvis-translations-view".to_string(),
                module_id: "translations-and-language-mesh".to_string(),
                scope: "module:translations-and-language-mesh".to_string(),
                permission_level: "View".to_string(),
                granted_to: "system:tjarvis".to_string(),
                grant_source: "tjarvis".to_string(),
                soft_warning: false,
                hard_denial: false,
                rationale: "TJARVIS placeholder grant for interface display only.".to_string(),
            },
            AccessRule {
                rule_id: "rule-deny-music-admin".to_string(),
                module_id: "music".to_string(),
                scope: "module:music".to_string(),
                permission_level: "Admin".to_string(),
                granted_to: "policy:placeholder-deny".to_string(),
                grant_source: "system".to_string(),
                soft_warning: false,
                hard_denial: true,
                rationale: "Hard deny placeholder for rollout-limited modules.".to_string(),
            },
        ],
    }))
}

pub async fn create_access_rule(
    State(_state): State<AppState>,
    Path(_guild_id): Path<String>,
    Json(_payload): Json<AccessRuleCreate>,
) -> Result<Json<AccessRule>, ApiError> {
    Err(not_implemented("POST /v1/guilds/{guild_id}/access-rules"))
}

pub async fn update_access_rule(
    State(_state): State<AppState>,
    Path((_guild_id, _rule_id)): Path<(String, String)>,
    Json(_payload): Json<AccessRuleUpdate>,
) -> Result<Json<AccessRule>, ApiError> {
    Err(not_implemented(
        "PATCH /v1/guilds/{guild_id}/access-rules/{rule_id}",
    ))
}

pub async fn delete_access_rule(
    State(_state): State<AppState>,
    Path((_guild_id, _rule_id)): Path<(String, String)>,
) -> Result<Json<ModuleActionResponse>, ApiError> {
    Err(not_implemented(
        "DELETE /v1/guilds/{guild_id}/access-rules/{rule_id}",
    ))
}

pub async fn audit_logs(
    State(_state): State<AppState>,
    Path(guild_id): Path<String>,
) -> ApiResult<AuditLogResponse> {
    Ok(Json(AuditLogResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        guild_id,
        records: vec![],
    }))
}

pub async fn health(
    State(_state): State<AppState>,
    Path(guild_id): Path<String>,
) -> ApiResult<HealthResponse> {
    let module_guild_id = guild_id.clone();
    Ok(Json(HealthResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        guild_id,
        status: "placeholder".to_string(),
        checks: vec!["permission_health_placeholder".to_string()],
        module_health: vec![ModuleHealthEntry {
            module_id: "events".to_string(),
            guild_id: module_guild_id,
            state: PermissionHealthState::MissingPermission,
            severity: HealthSeverity::Blocking,
            summary: "Permission health check is scaffolded".to_string(),
            details: "Static placeholder result for contract alignment only.".to_string(),
            checks: vec![PermissionHealthCheck {
                capability: "discord.events.create".to_string(),
                state: PermissionHealthState::MissingPermission,
                scope: "guild".to_string(),
                module_id: "events".to_string(),
                blocking: true,
                message: "CREATE_EVENTS is required by the module contract.".to_string(),
                fix_hint: "Grant the configured bot permission in Guild settings.".to_string(),
            }],
            checked_at: "2026-07-05T00:00:00Z".to_string(),
        }],
        checked_at: "2026-07-05T00:00:00Z".to_string(),
    }))
}
