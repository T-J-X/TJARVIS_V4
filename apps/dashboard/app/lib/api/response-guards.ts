// Validate the current anonymous Axum scaffold. These checks only reject
// inconsistent replies. They cannot grant access or resolve permissions.
import type * as Api from "./types";

type Guard<T> = (value: unknown) => value is T;

const text = (v: unknown): v is string => typeof v === "string";
const flag = (v: unknown): v is boolean => typeof v === "boolean";
const count = (v: unknown): v is number => typeof v === "number" && Number.isSafeInteger(v) && v >= 0;
const absent = (v: unknown): v is null => v === null;
const denied = (v: unknown): v is false => v === false;
const yes = (v: unknown): v is true => v === true;
const label = (v: unknown): v is string => text(v) && v.trim().length > 0;

const unpadded = (v: unknown): v is string => label(v) && v.trim() === v && !/[\p{Cc}]/u.test(v);
const identifier = (v: unknown): v is string => unpadded(v) && v !== "." && v !== "..";
const moduleId = (v: unknown): v is string => identifier(v) && v !== "*";
// Grant recipients are opaque subjects. They are never URL segments.
const recipient = (v: unknown): v is string => unpadded(v) && v !== "*";

function oneOf<const T extends string>(...choices: T[]): Guard<T> {
  const allowed = new Set<string>(choices);
  return (v): v is T => text(v) && allowed.has(v);
}

function list<T>(item: Guard<T>): Guard<T[]> {
  return (v): v is T[] => Array.isArray(v) && v.every(item);
}

// Require every declared key and reject extra data, including error objects
// masquerading as successful responses and foreign nested tenant fields.
function shape<T extends object>(fields: { [K in keyof T]-?: Guard<T[K]> }): Guard<T> {
  const keys = Object.keys(fields) as (keyof T)[];
  return (v): v is T => {
    if (v === null || typeof v !== "object" || Array.isArray(v) || Object.keys(v).length !== keys.length) {
      return false;
    }
    return keys.every((key) =>
      Object.prototype.hasOwnProperty.call(v, key) && fields[key]((v as Record<keyof T, unknown>)[key]),
    );
  };
}

const emptyList = (v: unknown): v is [] => Array.isArray(v) && v.length === 0;
const unique = (ids: string[]) => new Set(ids).size === ids.length;
const nullableText = (v: unknown): v is string | null => absent(v) || text(v);
const strings = list(text);
const placeholder = { placeholder: yes, placeholder_reason: label };
const scoped = { ...placeholder, guild_id: identifier };

const me = shape<Api.MeResponse>({
  ...placeholder, user_id: absent, username: absent, guild_count: (v): v is 0 => v === 0,
});
const guilds = shape<Api.MeGuildsResponse>({
  ...placeholder, guilds: emptyList,
});
const guild = shape<Api.GuildResponse>({ ...scoped, name: absent });
const syncState = shape<Api.SyncStateResponse>({ ...scoped, state: oneOf("placeholder_not_ready"), last_sync_at: absent });
const modules = shape<Api.ModulesResponse>({
  ...scoped, modules: emptyList,
});
const catalog = shape<Api.ModuleCatalogResponse>({
  ...placeholder,
  modules: list(shape<Api.ModuleCatalogItem>({
    module_id: moduleId, name: text, summary: text, category: text, launch_status: text,
    pricing_class: text, required_permissions: strings, required_intents: strings, optional_intents: strings,
    webhooks_requested: flag, aliases_supported: flag, docs_slug: text, events_consumed: strings,
    commands_registered: strings, settings_schema_version: count, retention_policy: text,
  })),
});
const audit = shape<Api.AuditLogResponse>({ ...scoped, records: emptyList });

const levels = oneOf("View", "Edit", "Publish", "Admin");
const decision = shape<Api.PermissionDecision>({
  scope: text, requested_level: levels, granted: denied, effective_level: absent,
  hard_denied: flag, soft_warning: flag, reasons: list(shape<Api.PermissionDecisionReason>({
    code: text, message: text, soft_warning: flag, hard_denial: flag,
  })),
});
const access = shape<Api.AccessSummaryResponse>({
  ...scoped, access_tier: oneOf("placeholder"), active: denied, permission_model: text,
  dashboard_access: decision, module_permission_checks: list(decision),
});
const rules = shape<Api.AccessRulesResponse>({
  ...scoped, permission_model: text, rules: list(shape<Api.AccessRule>({
    rule_id: identifier, module_id: moduleId, scope: text, permission_level: levels, granted_to: recipient,
    grant_source: text, soft_warning: flag, hard_denial: flag, rationale: text,
  })),
});

const healthState = oneOf(
  "ready", "needs_setup", "missing_permission", "missing_entitlement", "broken_reference",
  "rate_limited", "degraded", "disabled", "roadmap", "sync_required", "external_account_required",
  "role_hierarchy_failed", "intent_required",
);
const checks = list(shape<Api.PermissionHealthCheck>({
  capability: text, state: healthState, scope: text, module_id: moduleId,
  blocking: flag, message: text, fix_hint: text,
}));
const health = shape<Api.HealthResponse>({
  ...scoped, status: text, checks: strings, checked_at: text,
  module_health: list(shape<Api.ModuleHealthEntry>({
    module_id: moduleId, guild_id: identifier, state: healthState,
    severity: oneOf("info", "warning", "blocking", "critical"),
    summary: text, details: text, checks, checked_at: text,
  })),
});

const stepIds = [
  "first_run", "authority_gate", "bot_install", "discord_sync",
  "permission_health", "starter_modules", "publish_readiness", "completion",
] as const;
const state = oneOf("not_started", "in_progress", "blocked", "ready", "complete");
const setup = shape<Api.SetupResponse>({
  ...scoped, first_run: flag,
  steps: list(shape<Api.SetupStep>({
    id: oneOf(...stepIds), title: text, state, blocking: flag, message: text, action_hint: text,
  })),
  authority_gate: shape<Api.SetupAuthorityGate>({
    state: oneOf("blocked"), owner: denied, administrator: denied, manage_guild_only: denied,
    message: text, can_continue: denied, blocking_reason: label,
  }),
  bot_install: shape<Api.SetupBotInstallStatus>({
    state: oneOf("ready_to_authorize"),
    installed: denied, invite_link_available: denied, message: text,
    scopes: shape<Api.SetupBotInstallScopes>({
      required_scopes: strings, optional_scopes: strings, missing_scopes: strings, prompt: text,
    }),
    permission_contracts: list(shape<Api.SetupBotPermissionContract>({
      permission_key: text, source: text, scope: text, required: flag, reason: text,
    })),
    invite_placeholder: shape<Api.SetupBotInvitePlaceholder>({
      ...placeholder, available: denied,
      url: oneOf("https://discord.com/oauth2/authorize?client_id=placeholder&scope=bot%20applications.commands"),
    }),
  }),
  discord_sync: shape<Api.SetupDiscordSyncStatus>({
    state, channels_synced: flag, roles_synced: flag, last_synced_at: nullableText, message: text,
    readiness: shape<Api.SetupDiscordSyncReadiness>({
      state: oneOf("blocked"), required_targets: strings, completed_targets: strings, blocked_targets: strings,
      ready_for_publish: denied, message: text,
    }),
  }),
  permission_snapshot: shape<Api.SetupPermissionSnapshot>({
    state: oneOf("blocked"), checks, publish_ready: denied, test_ready: denied, note: text,
  }),
  starter_modules: shape<Api.SetupStarterModules>({
    state, required_ids: list(moduleId), starter_ids: list(moduleId), selected_ids: list(moduleId), minimum_required: count,
  }),
  publish_readiness: shape<Api.SetupPublishReadiness>({
    state: oneOf("blocked"), can_publish: denied, can_test: denied, blockers: strings, message: text,
  }),
  completion: shape<Api.SetupCompletion>({
    state: oneOf("not_started"), completed: denied, completed_at: absent, next_step_id: oneOf("authority_gate"),
  }),
});

function blockedSetup(v: unknown): v is Api.SetupResponse {
  return setup(v) && v.steps.length === stepIds.length &&
    unique(v.steps.map(step => step.id)) &&
    ["authority_gate", "permission_health", "publish_readiness"].every(id =>
      v.steps.some(step => step.id === id && step.blocking && step.state === "blocked")) &&
    v.steps.some(step => step.id === "completion" && step.state === v.completion.state) &&
    v.publish_readiness.blockers.includes("authority_gate");
}

function inactiveAccess(v: unknown): v is Api.AccessSummaryResponse {
  return access(v) && v.dashboard_access.scope === "guild.dashboard" &&
    v.module_permission_checks.length > 0 &&
    v.module_permission_checks.every(({ scope }) =>
      scope.startsWith("module:") && moduleId(scope.slice("module:".length)));
}

function scopedRules(v: unknown): v is Api.AccessRulesResponse {
  return rules(v) && unique(v.rules.map(rule => rule.rule_id)) && v.rules.every(rule =>
    rule.scope === "module:" + rule.module_id && (rule.module_id !== "music" || rule.hard_denial));
}

function scopedHealth(v: unknown): v is Api.HealthResponse {
  return health(v) && unique(v.module_health.map(entry => entry.module_id)) && v.module_health.every(entry =>
    entry.guild_id === v.guild_id && entry.checks.every(check => check.module_id === entry.module_id));
}

function validCatalogue(v: unknown): v is Api.ModuleCatalogResponse {
  return catalog(v) && v.modules.length > 0 &&
    unique(v.modules.map(item => item.module_id)) &&
    v.modules.every(item => item.module_id !== "music" || item.launch_status === "roadmap");
}

const globalReads = new Map<string, Guard<Api.MeResponse | Api.MeGuildsResponse | Api.ModuleCatalogResponse>>([
  ["/v1/me", me], ["/v1/me/guilds", guilds], ["/v1/modules/catalog", validCatalogue],
]);

const guildReads = new Map<string, Guard<{ guild_id: string }>>([
  ["", guild], ["setup", blockedSetup], ["sync-state", syncState], ["access-summary", inactiveAccess],
  ["modules", modules], ["access-rules", scopedRules], ["audit-logs", audit], ["health", scopedHealth],
]);

// Invalid input produces an empty segment, rejected below before fetch.
// This also catches lone UTF-16 surrogates passed to a public wrapper.
export function routeSegment(id: string): string {
  try {
    return identifier(id) ? encodeURIComponent(id) : "";
  } catch {
    return "";
  }
}

function decodedId(raw: string): string | undefined {
  if (!raw) return undefined;
  const id = decodeURIComponent(raw);
  return routeSegment(id) === raw ? id : undefined;
}

// All seven action contracts currently document only a 501 error.
type ResponseContract = { read: (body: unknown) => boolean } | { action: string };

export function responseContract(method: string, path: string): ResponseContract | undefined {
  if (typeof method !== "string" || typeof path !== "string") return undefined;
  const read = globalReads.get(path);
  if (method === "GET" && read) return { read };
  const [root, version, resource, rawGuild, ...tail] = path.split("/");
  if (root !== "" || version !== "v1" || resource !== "guilds" || tail.some(part => !part)) {
    return undefined;
  }
  const guildId = decodedId(rawGuild);
  // As in the runtime compiler, a standalone wildcard cannot select a guild.
  if (!guildId || guildId === "*") return undefined;

  const [kind, rawId, action] = tail;
  if (method === "GET" && tail.length <= 1) {
    const check = guildReads.get(kind ?? "");
    if (check) return { read: body => check(body) && body.guild_id === guildId };
  }
  const prefix = method + " /v1/guilds/{guild_id}/";
  if (method === "POST" && tail.length === 1 && (kind === "sync" || kind === "access-rules")) {
    return { action: prefix + kind };
  }
  const id = decodedId(rawId);
  if (!id || (kind === "modules" && !moduleId(id))) return undefined;
  if (tail.length === 2) {
    if (kind === "access-rules" && (method === "DELETE" || method === "PATCH")) {
      return { action: prefix + "access-rules/{rule_id}" };
    }
    if (kind === "modules" && method === "PUT") return { action: prefix + "modules/{module_id}" };
  }
  if (tail.length === 3 && kind === "modules" && method === "POST" && (action === "publish" || action === "test")) {
    return { action: prefix + "modules/{module_id}/" + action };
  }
  return undefined;
}
