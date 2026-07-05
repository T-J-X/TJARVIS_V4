use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

pub const PLACEHOLDER_REASON: &str = "Not implemented in API foundation slice.";

pub type ApiResult<T> = Result<axum::Json<T>, ApiError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorPayload {
    pub code: String,
    pub message: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    #[serde(skip)]
    status: u16,
    pub error: ApiErrorPayload,
}

impl ApiError {
    pub fn not_implemented(action: &'static str) -> Self {
        Self {
            status: StatusCode::NOT_IMPLEMENTED.as_u16(),
            error: ApiErrorPayload {
                code: "NOT_IMPLEMENTED".to_string(),
                message: "Route is scaffold-only in this API foundation slice".to_string(),
                details: format!("{} is intentionally placeholder", action),
            },
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (status, axum::Json(self)).into_response()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub user_id: Option<String>,
    pub username: Option<String>,
    pub guild_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildSummary {
    pub guild_id: String,
    pub guild_name: String,
    pub selected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeGuildsResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub guilds: Vec<GuildSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub guild_id: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub guild_id: String,
    pub started: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStateResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub guild_id: String,
    pub state: String,
    pub last_sync_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessSummaryResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub guild_id: String,
    pub access_tier: String,
    pub active: bool,
    pub permission_model: String,
    pub dashboard_access: PermissionDecision,
    pub module_permission_checks: Vec<PermissionDecision>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleSummary {
    pub module_id: String,
    pub name: String,
    pub state: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleCatalogItem {
    pub module_id: String,
    pub name: String,
    pub summary: String,
    pub category: String,
    pub launch_status: String,
    pub pricing_class: String,
    pub required_permissions: Vec<String>,
    pub required_intents: Vec<String>,
    pub optional_intents: Vec<String>,
    pub webhooks_requested: bool,
    pub aliases_supported: bool,
    pub docs_slug: String,
    pub events_consumed: Vec<String>,
    pub commands_registered: Vec<String>,
    pub settings_schema_version: u32,
    pub retention_policy: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleCatalogResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub modules: Vec<ModuleCatalogItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModulesResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub guild_id: String,
    pub modules: Vec<ModuleSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleConfigInput {
    pub state: Option<String>,
    pub settings: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleActionResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub guild_id: String,
    pub module_id: String,
    pub action: String,
    pub accepted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessRule {
    pub rule_id: String,
    pub module_id: String,
    pub scope: String,
    pub permission_level: String,
    pub granted_to: String,
    pub grant_source: String,
    pub soft_warning: bool,
    pub hard_denial: bool,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessRulesResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub guild_id: String,
    pub permission_model: String,
    pub rules: Vec<AccessRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessRuleCreate {
    pub module_id: String,
    pub scope: String,
    pub permission_level: String,
    pub granted_to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessRuleUpdate {
    pub permission_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionDecisionReason {
    pub code: String,
    pub message: String,
    pub soft_warning: bool,
    pub hard_denial: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionDecision {
    pub scope: String,
    pub requested_level: String,
    pub granted: bool,
    pub effective_level: Option<String>,
    pub hard_denied: bool,
    pub soft_warning: bool,
    pub reasons: Vec<PermissionDecisionReason>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogRecord {
    pub record_id: String,
    pub at: String,
    pub actor: String,
    pub action: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub guild_id: String,
    pub records: Vec<AuditLogRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub guild_id: String,
    pub status: String,
    pub checks: Vec<String>,
    pub module_health: Vec<ModuleHealthEntry>,
    pub checked_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionHealthState {
    Ready,
    NeedsSetup,
    MissingPermission,
    MissingEntitlement,
    BrokenReference,
    RateLimited,
    Degraded,
    Disabled,
    Roadmap,
    SyncRequired,
    ExternalAccountRequired,
    RoleHierarchyFailed,
    IntentRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthSeverity {
    Info,
    Warning,
    Blocking,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionHealthCheck {
    pub capability: String,
    pub state: PermissionHealthState,
    pub scope: String,
    pub module_id: String,
    pub blocking: bool,
    pub message: String,
    pub fix_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleHealthEntry {
    pub module_id: String,
    pub guild_id: String,
    pub state: PermissionHealthState,
    pub severity: HealthSeverity,
    pub summary: String,
    pub details: String,
    pub checks: Vec<PermissionHealthCheck>,
    pub checked_at: String,
}
