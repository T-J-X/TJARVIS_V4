import type { ApiErrorEnvelope, ApiErrorPayload } from "@/app/lib/api/types";
import type {
  AccessRuleCreate,
  AccessRuleUpdate,
  AccessRulesResponse,
  AccessSummaryResponse,
  AuditLogResponse,
  GuildResponse,
  HealthResponse,
  MeGuildsResponse,
  MeResponse,
  ModuleActionResponse,
  ModuleCatalogResponse,
  ModuleConfigInput,
  ModulesResponse,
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
  publishModule,
  syncGuild,
  testModule,
  upsertModuleConfig,
  updateAccessRule,
} from "@/app/lib/api/client";
import type { ApiResponse } from "@/app/lib/api/client";

export type Assert<T extends true> = T;

type IsEqual<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;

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

type _requestRouteArg = Assert<IsEqual<Parameters<typeof apiRequestJson>[0], ApiRoute>>;

type _getMe = Assert<IsEqual<ReturnType<typeof getMe>, Promise<ApiResponse<MeResponse>>>>;
type _getMeGuilds = Assert<IsEqual<ReturnType<typeof getMeGuilds>, Promise<ApiResponse<MeGuildsResponse>>>>;
type _getGuild = Assert<IsEqual<ReturnType<typeof getGuild>, Promise<ApiResponse<GuildResponse>>>>;
type _syncGuild = Assert<IsEqual<ReturnType<typeof syncGuild>, Promise<ApiResponse<SyncResult>>>>;
type _getGuildSyncState = Assert<IsEqual<ReturnType<typeof getGuildSyncState>, Promise<ApiResponse<SyncStateResponse>>>>;
type _getModuleCatalog = Assert<IsEqual<ReturnType<typeof getModuleCatalog>, Promise<ApiResponse<ModuleCatalogResponse>>>>;
type _getGuildModules = Assert<IsEqual<ReturnType<typeof getGuildModules>, Promise<ApiResponse<ModulesResponse>>>>;
type _upsertModuleConfig = Assert<IsEqual<ReturnType<typeof upsertModuleConfig>, Promise<ApiResponse<ModuleActionResponse>>>>;
type _publishModule = Assert<IsEqual<ReturnType<typeof publishModule>, Promise<ApiResponse<ModuleActionResponse>>>>;
type _testModule = Assert<IsEqual<ReturnType<typeof testModule>, Promise<ApiResponse<ModuleActionResponse>>>>;
type _getAccessSummary = Assert<IsEqual<ReturnType<typeof getAccessSummary>, Promise<ApiResponse<AccessSummaryResponse>>>>;
type _getAccessRules = Assert<IsEqual<ReturnType<typeof getAccessRules>, Promise<ApiResponse<AccessRulesResponse>>>>;
type _createAccessRule = Assert<IsEqual<ReturnType<typeof createAccessRule>, Promise<ApiResponse<AccessRulesResponse>>>>;
type _updateAccessRule = Assert<IsEqual<ReturnType<typeof updateAccessRule>, Promise<ApiResponse<AccessRulesResponse>>>>;
type _deleteAccessRule = Assert<IsEqual<ReturnType<typeof deleteAccessRule>, Promise<ApiResponse<AccessRulesResponse>>>>;
type _getAuditLogs = Assert<IsEqual<ReturnType<typeof getAuditLogs>, Promise<ApiResponse<AuditLogResponse>>>>;
type _getHealth = Assert<IsEqual<ReturnType<typeof getHealth>, Promise<ApiResponse<HealthResponse>>>>;

type _payloadInputs = Assert<IsEqual<AccessRuleCreate, { module_id: string; scope: string; permission_level: string; granted_to: string }>> &
  Assert<IsEqual<AccessRuleUpdate, { permission_level: string }>> &
  Assert<IsEqual<ModuleConfigInput, { state?: string | null; settings?: unknown | null }>>;
