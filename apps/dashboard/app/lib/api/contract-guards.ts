import type { ApiErrorEnvelope, ApiErrorPayload } from "@/app/lib/api/types";
import type {
  AccessRuleCreate,
  AccessRuleUpdate,
  AccessRulesResponse,
  AccessSummaryResponse,
  AuditLogResponse,
  HealthResponse,
  HealthSeverity,
  GuildResponse,
  MeGuildsResponse,
  MeResponse,
  ModuleActionResponse,
  ModuleCatalogResponse,
  ModuleConfigInput,
  ModulesResponse,
  ModuleHealthEntry,
  PermissionHealthCheck,
  PermissionHealthState,
  SetupResponse,
  SyncResult,
  SyncStateResponse,
} from "@/app/lib/api/types";
import { toApiErrorEnvelope } from "@/app/lib/api/errors";
import {
  apiRoutes,
  apiRequestJson,
  createAccessRule,
  deleteAccessRule,
  getAccessRules,
  getAccessSummary,
  getAuditLogs,
  getGuild,
  getGuildModules,
  getGuildSyncState,
  getHealth,
  getMe,
  getMeGuilds,
  getModuleCatalog,
  getGuildSetupState,
  publishModule,
  syncGuild,
  testModule,
  upsertModuleConfig,
  updateAccessRule,
} from "@/app/lib/api/client";
import type { ApiResponse } from "@/app/lib/api/client";

export type Assert<T extends true> = T;

type IsEqual<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;
type ApiResponsePromise<T> = Promise<ApiResponse<T>>;

export type ApiRoute = `/v1${string}`;

type GuildRoute = `/v1/guilds/${string}`;
type ModuleListRoute = `${GuildRoute}/modules`;
type ModuleRoute = `${ModuleListRoute}/${string}`;
type AccessRulesRoute = `${GuildRoute}/access-rules`;

type _errorPayload = Assert<IsEqual<ApiErrorPayload, { code: string; message: string; details: string }>>;
type _errorEnvelope = Assert<IsEqual<ApiErrorEnvelope, { error: ApiErrorPayload }>>;
type _errorEnvelopeFromFn = Assert<IsEqual<ReturnType<typeof toApiErrorEnvelope>, ApiErrorEnvelope>>;

type _routeMe = Assert<IsEqual<ReturnType<typeof apiRoutes.me>, "/v1/me">>;
type _routeMeGuilds = Assert<IsEqual<ReturnType<typeof apiRoutes.meGuilds>, "/v1/me/guilds">>;
type _routeGuild = Assert<IsEqual<ReturnType<typeof apiRoutes.guild>, GuildRoute>>;
type _routeSync = Assert<IsEqual<ReturnType<typeof apiRoutes.sync>, `${GuildRoute}/sync`>>;
type _routeSyncState = Assert<IsEqual<ReturnType<typeof apiRoutes.syncState>, `${GuildRoute}/sync-state`>>;
type _routeGuildModules = Assert<IsEqual<ReturnType<typeof apiRoutes.guildModules>, ModuleListRoute>>;
type _routeModules = Assert<IsEqual<ReturnType<typeof apiRoutes.modules>, "/v1/modules/catalog">>;
type _routeModuleConfig = Assert<IsEqual<ReturnType<typeof apiRoutes.moduleConfig>, ModuleRoute>>;
type _routeModulePublish = Assert<IsEqual<ReturnType<typeof apiRoutes.modulePublish>, `${ModuleRoute}/publish`>>;
type _routeModuleTest = Assert<IsEqual<ReturnType<typeof apiRoutes.moduleTest>, `${ModuleRoute}/test`>>;
type _routeAccessSummary = Assert<IsEqual<ReturnType<typeof apiRoutes.accessSummary>, `${GuildRoute}/access-summary`>>;
type _routeAccessRules = Assert<IsEqual<ReturnType<typeof apiRoutes.accessRules>, AccessRulesRoute>>;
type _routeAccessRule = Assert<IsEqual<ReturnType<typeof apiRoutes.accessRule>, `${AccessRulesRoute}/${string}`>>;
type _routeAuditLogs = Assert<IsEqual<ReturnType<typeof apiRoutes.auditLogs>, `${GuildRoute}/audit-logs`>>;
type _routeHealth = Assert<IsEqual<ReturnType<typeof apiRoutes.health>, `${GuildRoute}/health`>>;
type _routeSetup = Assert<IsEqual<ReturnType<typeof apiRoutes.setup>, `${GuildRoute}/setup`>>;

type _requestRouteArg = Assert<IsEqual<Parameters<typeof apiRequestJson>[0], ApiRoute>>;

type _getMe = Assert<IsEqual<ReturnType<typeof getMe>, ApiResponsePromise<MeResponse>>>;
type _getMeGuilds = Assert<IsEqual<ReturnType<typeof getMeGuilds>, ApiResponsePromise<MeGuildsResponse>>>;
type _getGuild = Assert<IsEqual<ReturnType<typeof getGuild>, ApiResponsePromise<GuildResponse>>>;
type _syncGuild = Assert<IsEqual<ReturnType<typeof syncGuild>, ApiResponsePromise<SyncResult>>>;
type _getGuildSyncState = Assert<IsEqual<ReturnType<typeof getGuildSyncState>, ApiResponsePromise<SyncStateResponse>>>;
type _getModuleCatalog = Assert<IsEqual<ReturnType<typeof getModuleCatalog>, ApiResponsePromise<ModuleCatalogResponse>>>;
type _getGuildModules = Assert<IsEqual<ReturnType<typeof getGuildModules>, ApiResponsePromise<ModulesResponse>>>;
type _upsertModuleConfig = Assert<IsEqual<ReturnType<typeof upsertModuleConfig>, ApiResponsePromise<ModuleActionResponse>>>;
type _publishModule = Assert<IsEqual<ReturnType<typeof publishModule>, ApiResponsePromise<ModuleActionResponse>>>;
type _testModule = Assert<IsEqual<ReturnType<typeof testModule>, ApiResponsePromise<ModuleActionResponse>>>;
type _getAccessSummary = Assert<IsEqual<ReturnType<typeof getAccessSummary>, ApiResponsePromise<AccessSummaryResponse>>>;
type _getAccessRules = Assert<IsEqual<ReturnType<typeof getAccessRules>, ApiResponsePromise<AccessRulesResponse>>>;
type _createAccessRule = Assert<IsEqual<ReturnType<typeof createAccessRule>, ApiResponsePromise<AccessRulesResponse>>>;
type _updateAccessRule = Assert<IsEqual<ReturnType<typeof updateAccessRule>, ApiResponsePromise<AccessRulesResponse>>>;
type _deleteAccessRule = Assert<IsEqual<ReturnType<typeof deleteAccessRule>, ApiResponsePromise<AccessRulesResponse>>>;
type _getAuditLogs = Assert<IsEqual<ReturnType<typeof getAuditLogs>, ApiResponsePromise<AuditLogResponse>>>;
type _getHealth = Assert<IsEqual<ReturnType<typeof getHealth>, ApiResponsePromise<HealthResponse>>>;
type _getSetup = Assert<IsEqual<ReturnType<typeof getGuildSetupState>, ApiResponsePromise<SetupResponse>>>;

type _permissionHealthState = Assert<IsEqual<PermissionHealthState,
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
  | "intent_required"
>>;
type _healthSeverity = Assert<IsEqual<HealthSeverity, "info" | "warning" | "blocking" | "critical">>;
type _permissionHealthCheck = Assert<IsEqual<
  PermissionHealthCheck,
  {
    capability: string;
    state: PermissionHealthState;
    scope: string;
    module_id: string;
    blocking: boolean;
    message: string;
    fix_hint: string;
  }
>>;
type _moduleHealthEntry = Assert<IsEqual<
  ModuleHealthEntry,
  {
    module_id: string;
    guild_id: string;
    state: PermissionHealthState;
    severity: HealthSeverity;
    summary: string;
    details: string;
    checks: PermissionHealthCheck[];
    checked_at: string;
  }
>>;
type _healthResponseContract = Assert<IsEqual<HealthResponse["module_health"], ModuleHealthEntry[]>>;
type _healthChecksArray = Assert<IsEqual<HealthResponse["checks"], string[]>>;
type _healthCheckedAt = Assert<IsEqual<HealthResponse["checked_at"], string>>;

type _payloadInputs = Assert<IsEqual<AccessRuleCreate, { module_id: string; scope: string; permission_level: string; granted_to: string }>> &
  Assert<IsEqual<AccessRuleUpdate, { permission_level: string }>> &
  Assert<IsEqual<ModuleConfigInput, { state?: string | null; settings?: unknown | null }>>;
