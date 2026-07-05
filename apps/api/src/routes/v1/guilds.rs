use axum::extract::{Path, State};
use axum::Json;

use crate::app::AppState;
use crate::contracts::{
    AccessRule, AccessRuleCreate, AccessRuleUpdate, AccessRulesResponse, AccessSummaryResponse,
    ApiError, ApiResult, AuditLogResponse, GuildResponse, HealthResponse, HealthSeverity,
    ModuleActionResponse, ModuleHealthEntry, ModulesResponse, PermissionDecision,
    PermissionDecisionReason, PermissionHealthCheck, PermissionHealthState, SyncResult,
    SyncStateResponse,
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
