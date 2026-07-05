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
pub enum SetupStepState {
    NotStarted,
    InProgress,
    Blocked,
    Ready,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupStepId {
    FirstRun,
    AuthorityGate,
    BotInstall,
    DiscordSync,
    PermissionHealth,
    StarterModules,
    PublishReadiness,
    Completion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupBotInstallState {
    NotStarted,
    ReadyToAuthorize,
    Authorized,
    SyncRequired,
    Ready,
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupStep {
    pub id: SetupStepId,
    pub title: String,
    pub state: SetupStepState,
    pub blocking: bool,
    pub message: String,
    pub action_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupAuthorityGate {
    pub state: SetupStepState,
    pub owner: bool,
    pub administrator: bool,
    pub manage_guild_only: bool,
    pub message: String,
    pub can_continue: bool,
    pub blocking_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupBotInstallScopes {
    pub required_scopes: Vec<String>,
    pub optional_scopes: Vec<String>,
    pub missing_scopes: Vec<String>,
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupBotPermissionContract {
    pub permission_key: String,
    pub source: String,
    pub scope: String,
    pub required: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupBotInvitePlaceholder {
    pub url: String,
    pub available: bool,
    pub placeholder: bool,
    pub placeholder_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupBotInstallStatus {
    pub state: SetupBotInstallState,
    pub installed: bool,
    pub invite_link_available: bool,
    pub message: String,
    pub scopes: SetupBotInstallScopes,
    pub permission_contracts: Vec<SetupBotPermissionContract>,
    pub invite_placeholder: SetupBotInvitePlaceholder,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupDiscordSyncReadiness {
    pub state: SetupStepState,
    pub required_targets: Vec<String>,
    pub completed_targets: Vec<String>,
    pub blocked_targets: Vec<String>,
    pub ready_for_publish: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupDiscordSyncStatus {
    pub state: SetupStepState,
    pub channels_synced: bool,
    pub roles_synced: bool,
    pub last_synced_at: Option<String>,
    pub message: String,
    pub readiness: SetupDiscordSyncReadiness,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupPermissionSnapshot {
    pub state: SetupStepState,
    pub checks: Vec<PermissionHealthCheck>,
    pub publish_ready: bool,
    pub test_ready: bool,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupStarterModules {
    pub state: SetupStepState,
    pub required_ids: Vec<String>,
    pub starter_ids: Vec<String>,
    pub selected_ids: Vec<String>,
    pub minimum_required: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupPublishReadiness {
    pub state: SetupStepState,
    pub can_publish: bool,
    pub can_test: bool,
    pub blockers: Vec<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupCompletion {
    pub state: SetupStepState,
    pub completed: bool,
    pub completed_at: Option<String>,
    pub next_step_id: Option<SetupStepId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupResponse {
    pub guild_id: String,
    pub placeholder: bool,
    pub placeholder_reason: String,
    pub first_run: bool,
    pub steps: Vec<SetupStep>,
    pub authority_gate: SetupAuthorityGate,
    pub bot_install: SetupBotInstallStatus,
    pub discord_sync: SetupDiscordSyncStatus,
    pub permission_snapshot: SetupPermissionSnapshot,
    pub starter_modules: SetupStarterModules,
    pub publish_readiness: SetupPublishReadiness,
    pub completion: SetupCompletion,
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
