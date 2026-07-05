use axum::extract::{Path, State};
use axum::Json;

use crate::app::AppState;
use crate::contracts::{
    AccessRule, AccessRuleCreate, AccessRuleUpdate, AccessRulesResponse, AccessSummaryResponse,
    ApiError, ApiResult, AuditLogResponse, GuildResponse, HealthResponse, ModuleActionResponse,
    ModulesResponse, SyncResult, SyncStateResponse,
};

fn not_implemented(message: &'static str) -> ApiError {
    ApiError::not_implemented(message)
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
    Ok(Json(AccessSummaryResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        guild_id,
        access_tier: "placeholder".to_string(),
        active: false,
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
        rules: vec![],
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
    Ok(Json(HealthResponse {
        placeholder: true,
        placeholder_reason: crate::contracts::PLACEHOLDER_REASON.to_string(),
        guild_id,
        status: "placeholder".to_string(),
        checks: vec!["guild_health_placeholder".to_string()],
    }))
}
