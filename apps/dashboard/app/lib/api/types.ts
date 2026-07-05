export interface ApiErrorPayload {
  code: string;
  message: string;
  details: string;
}

export interface ApiErrorEnvelope {
  error: ApiErrorPayload;
}

export interface MeResponse {
  placeholder: boolean;
  placeholder_reason: string;
  user_id: string | null;
  username: string | null;
  guild_count: number;
}

export interface MeGuildSummary {
  guild_id: string;
  guild_name: string;
  selected: boolean;
}

export interface MeGuildsResponse {
  placeholder: boolean;
  placeholder_reason: string;
  guilds: MeGuildSummary[];
}

export interface GuildResponse {
  placeholder: boolean;
  placeholder_reason: string;
  guild_id: string;
  name: string | null;
}

export interface SyncResult {
  placeholder: boolean;
  placeholder_reason: string;
  guild_id: string;
  started: boolean;
}

export interface SyncStateResponse {
  placeholder: boolean;
  placeholder_reason: string;
  guild_id: string;
  state: string;
  last_sync_at: string | null;
}

export interface ModuleSummary {
  module_id: string;
  name: string;
  state: string;
  enabled: boolean;
}

export interface ModulesResponse {
  placeholder: boolean;
  placeholder_reason: string;
  guild_id: string;
  modules: ModuleSummary[];
}

export interface ModuleCatalogItem {
  module_id: string;
  name: string;
  summary: string;
  category: string;
  launch_status: string;
  pricing_class: string;
  required_permissions: string[];
  required_intents: string[];
  optional_intents: string[];
  webhooks_requested: boolean;
  aliases_supported: boolean;
  docs_slug: string;
  events_consumed: string[];
  commands_registered: string[];
  settings_schema_version: number;
  retention_policy: string;
}

export interface ModuleCatalogResponse {
  placeholder: boolean;
  placeholder_reason: string;
  modules: ModuleCatalogItem[];
}

export interface ModuleConfigInput {
  state?: string | null;
  settings?: unknown | null;
}

export interface ModuleActionResponse {
  placeholder: boolean;
  placeholder_reason: string;
  guild_id: string;
  module_id: string;
  action: string;
  accepted: boolean;
}

export interface PermissionDecisionReason {
  code: string;
  message: string;
  soft_warning: boolean;
  hard_denial: boolean;
}

export interface PermissionDecision {
  scope: string;
  requested_level: string;
  granted: boolean;
  effective_level: string | null;
  hard_denied: boolean;
  soft_warning: boolean;
  reasons: PermissionDecisionReason[];
}

export interface AccessSummaryResponse {
  placeholder: boolean;
  placeholder_reason: string;
  guild_id: string;
  access_tier: string;
  active: boolean;
  permission_model: string;
  dashboard_access: PermissionDecision;
  module_permission_checks: PermissionDecision[];
}

export interface AccessRule {
  rule_id: string;
  module_id: string;
  scope: string;
  permission_level: string;
  granted_to: string;
  grant_source: string;
  soft_warning: boolean;
  hard_denial: boolean;
  rationale: string;
}

export interface AccessRulesResponse {
  placeholder: boolean;
  placeholder_reason: string;
  guild_id: string;
  permission_model: string;
  rules: AccessRule[];
}

export interface AccessRuleCreate {
  module_id: string;
  scope: string;
  permission_level: string;
  granted_to: string;
}

export interface AccessRuleUpdate {
  permission_level: string;
}

export interface AuditLogRecord {
  record_id: string;
  at: string;
  actor: string;
  action: string;
  target: string;
}

export interface AuditLogResponse {
  placeholder: boolean;
  placeholder_reason: string;
  guild_id: string;
  records: AuditLogRecord[];
}

export type SetupStepId =
  | "first_run"
  | "authority_gate"
  | "bot_install"
  | "discord_sync"
  | "permission_health"
  | "starter_modules"
  | "publish_readiness"
  | "completion";

export type SetupStepState = "not_started" | "in_progress" | "blocked" | "ready" | "complete";

export type SetupBotInstallState =
  | "not_started"
  | "ready_to_authorize"
  | "authorized"
  | "sync_required"
  | "ready"
  | "blocked";

export interface SetupStep {
  id: SetupStepId;
  title: string;
  state: SetupStepState;
  blocking: boolean;
  message: string;
  action_hint: string;
}

export interface SetupAuthorityGate {
  state: SetupStepState;
  owner: boolean;
  administrator: boolean;
  manage_guild_only: boolean;
  message: string;
  can_continue: boolean;
  blocking_reason: string | null;
}

export interface SetupBotInstallScopes {
  required_scopes: string[];
  optional_scopes: string[];
  missing_scopes: string[];
  prompt: string;
}

export interface SetupBotPermissionContract {
  permission_key: string;
  source: string;
  scope: string;
  required: boolean;
  reason: string;
}

export interface SetupBotInvitePlaceholder {
  url: string;
  available: boolean;
  placeholder: boolean;
  placeholder_reason: string;
}

export interface SetupBotInstallStatus {
  state: SetupBotInstallState;
  installed: boolean;
  invite_link_available: boolean;
  message: string;
  scopes: SetupBotInstallScopes;
  permission_contracts: SetupBotPermissionContract[];
  invite_placeholder: SetupBotInvitePlaceholder;
}

export interface SetupDiscordSyncReadiness {
  state: SetupStepState;
  required_targets: string[];
  completed_targets: string[];
  blocked_targets: string[];
  ready_for_publish: boolean;
  message: string;
}

export interface SetupDiscordSyncStatus {
  state: SetupStepState;
  channels_synced: boolean;
  roles_synced: boolean;
  last_synced_at: string | null;
  message: string;
  readiness: SetupDiscordSyncReadiness;
}

export interface SetupPermissionSnapshot {
  state: SetupStepState;
  checks: PermissionHealthCheck[];
  publish_ready: boolean;
  test_ready: boolean;
  note: string;
}

export interface SetupStarterModules {
  state: SetupStepState;
  required_ids: string[];
  starter_ids: string[];
  selected_ids: string[];
  minimum_required: number;
}

export interface SetupPublishReadiness {
  state: SetupStepState;
  can_publish: boolean;
  can_test: boolean;
  blockers: string[];
  message: string;
}

export interface SetupCompletion {
  state: SetupStepState;
  completed: boolean;
  completed_at: string | null;
  next_step_id: SetupStepId | null;
}

export interface SetupResponse {
  guild_id: string;
  placeholder: boolean;
  placeholder_reason: string;
  first_run: boolean;
  steps: SetupStep[];
  authority_gate: SetupAuthorityGate;
  bot_install: SetupBotInstallStatus;
  discord_sync: SetupDiscordSyncStatus;
  permission_snapshot: SetupPermissionSnapshot;
  starter_modules: SetupStarterModules;
  publish_readiness: SetupPublishReadiness;
  completion: SetupCompletion;
}

export type PermissionHealthState =
  | "ready"
  | "needs_setup"
  | "missing_permission"
  | "missing_entitlement"
  | "broken_reference"
  | "rate_limited"
  | "degraded"
  | "disabled"
  | "roadmap"
  | "sync_required"
  | "external_account_required"
  | "role_hierarchy_failed"
  | "intent_required";

export type HealthSeverity = "info" | "warning" | "blocking" | "critical";

export interface PermissionHealthCheck {
  capability: string;
  state: PermissionHealthState;
  scope: string;
  module_id: string;
  blocking: boolean;
  message: string;
  fix_hint: string;
}

export interface ModuleHealthEntry {
  module_id: string;
  guild_id: string;
  state: PermissionHealthState;
  severity: HealthSeverity;
  summary: string;
  details: string;
  checks: PermissionHealthCheck[];
  checked_at: string;
}

export interface HealthResponse {
  placeholder: boolean;
  placeholder_reason: string;
  guild_id: string;
  status: string;
  checks: string[];
  module_health: ModuleHealthEntry[];
  checked_at: string;
}

export interface GuildSummary {
  guild_id: string;
  guild_name: string;
  selected: boolean;
}
