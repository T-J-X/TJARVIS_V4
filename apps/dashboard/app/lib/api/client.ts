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
  SyncResult,
  SyncStateResponse,
} from "@/app/lib/api/types";
import { toApiErrorEnvelope } from "@/app/lib/api/errors";

type ApiResponse<T> = T | ApiErrorEnvelope;

type RequestMethod = "DELETE" | "GET" | "PATCH" | "POST" | "PUT";

type BodyPayload = unknown;

type ApiRequestInit = Omit<RequestInit, "body" | "method"> & {
  method?: RequestMethod;
  body?: BodyPayload;
};

const API_BASE_PATH = "";

function guildPath(guildId: string, suffix: string = ""): string {
  return `/v1/guilds/${encodeURIComponent(guildId)}${suffix}`;
}

async function requestJson<T>(path: string, options: ApiRequestInit = {}): Promise<ApiResponse<T>> {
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
  return requestJson<MeResponse>("/v1/me");
}

export function getMeGuilds(): Promise<ApiResponse<MeGuildsResponse>> {
  return requestJson<MeGuildsResponse>("/v1/me/guilds");
}

export function getGuild(guildId: string): Promise<ApiResponse<GuildResponse>> {
  return requestJson<GuildResponse>(guildPath(guildId));
}

export function syncGuild(guildId: string): Promise<ApiResponse<SyncResult>> {
  return requestJson<SyncResult>(guildPath(guildId, "/sync"), {
    method: "POST",
  });
}

export function getGuildSyncState(guildId: string): Promise<ApiResponse<SyncStateResponse>> {
  return requestJson<SyncStateResponse>(guildPath(guildId, "/sync-state"));
}

export function getModuleCatalog(): Promise<ApiResponse<ModuleCatalogResponse>> {
  return requestJson<ModuleCatalogResponse>("/v1/modules/catalog");
}

export function getGuildModules(guildId: string): Promise<ApiResponse<ModulesResponse>> {
  return requestJson<ModulesResponse>(guildPath(guildId, "/modules"));
}

export function upsertModuleConfig(
  guildId: string,
  moduleId: string,
  payload: ModuleConfigInput,
): Promise<ApiResponse<ModuleActionResponse>> {
  return requestJson<ModuleActionResponse>(guildPath(guildId, `/modules/${encodeURIComponent(moduleId)}`), {
    method: "PUT",
    body: payload,
  });
}

export function publishModule(guildId: string, moduleId: string): Promise<ApiResponse<ModuleActionResponse>> {
  return requestJson<ModuleActionResponse>(
    guildPath(guildId, `/modules/${encodeURIComponent(moduleId)}/publish`),
    {
      method: "POST",
      body: {},
    },
  );
}

export function testModule(guildId: string, moduleId: string): Promise<ApiResponse<ModuleActionResponse>> {
  return requestJson<ModuleActionResponse>(
    guildPath(guildId, `/modules/${encodeURIComponent(moduleId)}/test`),
    {
      method: "POST",
      body: {},
    },
  );
}

export function getAccessSummary(guildId: string): Promise<ApiResponse<AccessSummaryResponse>> {
  return requestJson<AccessSummaryResponse>(guildPath(guildId, "/access-summary"));
}

export function getAccessRules(guildId: string): Promise<ApiResponse<AccessRulesResponse>> {
  return requestJson<AccessRulesResponse>(guildPath(guildId, "/access-rules"));
}

export function createAccessRule(
  guildId: string,
  payload: AccessRuleCreate,
): Promise<ApiResponse<AccessRulesResponse>> {
  return requestJson<AccessRulesResponse>(guildPath(guildId, "/access-rules"), {
    method: "POST",
    body: payload,
  });
}

export function updateAccessRule(
  guildId: string,
  ruleId: string,
  payload: AccessRuleUpdate,
): Promise<ApiResponse<AccessRulesResponse>> {
  return requestJson<AccessRulesResponse>(guildPath(guildId, `/access-rules/${encodeURIComponent(ruleId)}`), {
    method: "PATCH",
    body: payload,
  });
}

export function deleteAccessRule(guildId: string, ruleId: string): Promise<ApiResponse<AccessRulesResponse>> {
  return requestJson<AccessRulesResponse>(guildPath(guildId, `/access-rules/${encodeURIComponent(ruleId)}`), {
    method: "DELETE",
  });
}

export function getAuditLogs(guildId: string): Promise<ApiResponse<AuditLogResponse>> {
  return requestJson<AuditLogResponse>(guildPath(guildId, "/audit-logs"));
}

export function getHealth(guildId: string): Promise<ApiResponse<HealthResponse>> {
  return requestJson<HealthResponse>(guildPath(guildId, "/health"));
}

export type { ApiResponse };
export { requestJson as apiRequestJson };
