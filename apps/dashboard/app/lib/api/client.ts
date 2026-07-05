import {
  AccessRuleCreate,
  AccessRuleUpdate,
  AccessRulesResponse,
  AccessSummaryResponse,
  ApiErrorEnvelope,
  AuditLogResponse,
  GuildResponse,
  HealthResponse,
  MeGuildsResponse,
  MeResponse,
  ModuleActionResponse,
  ModuleCatalogResponse,
  ModuleConfigInput,
  ModulesResponse,
  SetupResponse,
  SyncResult,
  SyncStateResponse,
} from "@/app/lib/api/types";
import { toApiErrorEnvelope } from "@/app/lib/api/errors";

type ApiResponse<T> = T | ApiErrorEnvelope;
type ApiRoute = `/v1${string}`;
type RequestMethod = "DELETE" | "GET" | "PATCH" | "POST" | "PUT";
type BodyPayload = unknown;

type ApiRequestInit = Omit<RequestInit, "body" | "method"> & {
  method?: RequestMethod;
  body?: BodyPayload;
};

type GuildRoute = `/v1/guilds/${string}`;
type GuildModulesRoute = `${GuildRoute}/modules`;
type GuildModuleRoute = `${GuildModulesRoute}/${string}`;
type GuildAccessRulesRoute = `${GuildRoute}/access-rules`;
type GuildSetupRoute = `${GuildRoute}/setup`;

const API_BASE_PATH = "";

export const apiRoutes = {
  me: (): "/v1/me" => "/v1/me",
  meGuilds: (): "/v1/me/guilds" => "/v1/me/guilds",
  guild: (guildId: string): GuildRoute => `/v1/guilds/${encodeURIComponent(guildId)}` as GuildRoute,
  sync: (guildId: string): `${GuildRoute}/sync` => `${apiRoutes.guild(guildId)}/sync` as `${GuildRoute}/sync`,
  syncState: (guildId: string): `${GuildRoute}/sync-state` =>
    `${apiRoutes.guild(guildId)}/sync-state` as `${GuildRoute}/sync-state`,
  guildModules: (guildId: string): GuildModulesRoute =>
    `${apiRoutes.guild(guildId)}/modules` as GuildModulesRoute,
  modules: (): "/v1/modules/catalog" => "/v1/modules/catalog",
  moduleConfig: (guildId: string, moduleId: string): GuildModuleRoute =>
    `${apiRoutes.guildModules(guildId)}/${encodeURIComponent(moduleId)}` as GuildModuleRoute,
  modulePublish: (guildId: string, moduleId: string): `${GuildModuleRoute}/publish` =>
    `${apiRoutes.moduleConfig(guildId, moduleId)}/publish` as `${GuildModuleRoute}/publish`,
  moduleTest: (guildId: string, moduleId: string): `${GuildModuleRoute}/test` =>
    `${apiRoutes.moduleConfig(guildId, moduleId)}/test` as `${GuildModuleRoute}/test`,
  accessSummary: (guildId: string): `${GuildRoute}/access-summary` =>
    `${apiRoutes.guild(guildId)}/access-summary` as `${GuildRoute}/access-summary`,
  accessRules: (guildId: string): GuildAccessRulesRoute =>
    `${apiRoutes.guild(guildId)}/access-rules` as GuildAccessRulesRoute,
  accessRule: (guildId: string, ruleId: string): `${GuildAccessRulesRoute}/${string}` =>
    `${apiRoutes.accessRules(guildId)}/${encodeURIComponent(ruleId)}` as `${GuildAccessRulesRoute}/${string}`,
  auditLogs: (guildId: string): `${GuildRoute}/audit-logs` =>
    `${apiRoutes.guild(guildId)}/audit-logs` as `${GuildRoute}/audit-logs`,
  health: (guildId: string): `${GuildRoute}/health` => `${apiRoutes.guild(guildId)}/health` as `${GuildRoute}/health`,
  setup: (guildId: string): GuildSetupRoute => `${apiRoutes.guild(guildId)}/setup` as GuildSetupRoute,
} as const;

async function requestJson<T>(path: ApiRoute, options: ApiRequestInit = {}): Promise<ApiResponse<T>> {
  const headers = new Headers(options.headers ?? {});

  const method = (options.method ?? "GET") as RequestMethod;
  const requestBody = options.body as BodyPayload | undefined;
  const hasBody = requestBody !== undefined;

  if (hasBody && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json");
  }

  const init: RequestInit = {
    ...options,
    method,
    headers,
    body: hasBody ? JSON.stringify(requestBody) : undefined,
  };

  try {
    const response = await fetch(`${API_BASE_PATH}${path}`, init);
    let payload: unknown = null;

    if (response.headers.get("content-type")?.includes("application/json")) {
      payload = await response.json();
    } else if (response.status === 204) {
      payload = null;
    } else {
      payload = await response.text();
    }

    if (!response.ok) {
      return toApiErrorEnvelope(payload);
    }

    if (payload === null) {
      return {} as T;
    }

    return payload as T;
  } catch (error) {
    return toApiErrorEnvelope(error);
  }
}

export function getMe(): Promise<ApiResponse<MeResponse>> {
  return requestJson<MeResponse>(apiRoutes.me());
}

export function getMeGuilds(): Promise<ApiResponse<MeGuildsResponse>> {
  return requestJson<MeGuildsResponse>(apiRoutes.meGuilds());
}

export function getGuild(guildId: string): Promise<ApiResponse<GuildResponse>> {
  return requestJson<GuildResponse>(apiRoutes.guild(guildId));
}

export function syncGuild(guildId: string): Promise<ApiResponse<SyncResult>> {
  return requestJson<SyncResult>(apiRoutes.sync(guildId), {
    method: "POST",
  });
}

export function getGuildSyncState(guildId: string): Promise<ApiResponse<SyncStateResponse>> {
  return requestJson<SyncStateResponse>(apiRoutes.syncState(guildId));
}

export function getModuleCatalog(): Promise<ApiResponse<ModuleCatalogResponse>> {
  return requestJson<ModuleCatalogResponse>(apiRoutes.modules());
}

export function getGuildModules(guildId: string): Promise<ApiResponse<ModulesResponse>> {
  return requestJson<ModulesResponse>(apiRoutes.guildModules(guildId));
}

export function upsertModuleConfig(
  guildId: string,
  moduleId: string,
  payload: ModuleConfigInput,
): Promise<ApiResponse<ModuleActionResponse>> {
  return requestJson<ModuleActionResponse>(apiRoutes.moduleConfig(guildId, moduleId), {
    method: "PUT",
    body: payload,
  });
}

export function publishModule(guildId: string, moduleId: string): Promise<ApiResponse<ModuleActionResponse>> {
  return requestJson<ModuleActionResponse>(apiRoutes.modulePublish(guildId, moduleId), {
    method: "POST",
    body: {},
  });
}

export function testModule(guildId: string, moduleId: string): Promise<ApiResponse<ModuleActionResponse>> {
  return requestJson<ModuleActionResponse>(apiRoutes.moduleTest(guildId, moduleId), {
    method: "POST",
    body: {},
  });
}

export function getAccessSummary(guildId: string): Promise<ApiResponse<AccessSummaryResponse>> {
  return requestJson<AccessSummaryResponse>(apiRoutes.accessSummary(guildId));
}

export function getAccessRules(guildId: string): Promise<ApiResponse<AccessRulesResponse>> {
  return requestJson<AccessRulesResponse>(apiRoutes.accessRules(guildId));
}

export function createAccessRule(
  guildId: string,
  payload: AccessRuleCreate,
): Promise<ApiResponse<AccessRulesResponse>> {
  return requestJson<AccessRulesResponse>(apiRoutes.accessRules(guildId), {
    method: "POST",
    body: payload,
  });
}

export function updateAccessRule(
  guildId: string,
  ruleId: string,
  payload: AccessRuleUpdate,
): Promise<ApiResponse<AccessRulesResponse>> {
  return requestJson<AccessRulesResponse>(apiRoutes.accessRule(guildId, ruleId), {
    method: "PATCH",
    body: payload,
  });
}

export function deleteAccessRule(guildId: string, ruleId: string): Promise<ApiResponse<AccessRulesResponse>> {
  return requestJson<AccessRulesResponse>(apiRoutes.accessRule(guildId, ruleId), {
    method: "DELETE",
  });
}

export function getAuditLogs(guildId: string): Promise<ApiResponse<AuditLogResponse>> {
  return requestJson<AuditLogResponse>(apiRoutes.auditLogs(guildId));
}

export function getHealth(guildId: string): Promise<ApiResponse<HealthResponse>> {
  return requestJson<HealthResponse>(apiRoutes.health(guildId));
}

export function getGuildSetupState(guildId: string): Promise<ApiResponse<SetupResponse>> {
  return requestJson<SetupResponse>(apiRoutes.setup(guildId));
}

export type { ApiResponse };
export { requestJson as apiRequestJson };
