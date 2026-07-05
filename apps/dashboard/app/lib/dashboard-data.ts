export type AccessTier = "founder" | "lifetime" | "pro" | "trial";
type ModuleState = "ready" | "needs_setup" | "disabled";
type FounderState = "none" | "lifetime" | "trial";

type HealthSeverity = "info" | "warning" | "critical";
type SeverityClass = "info" | "warning" | "critical";
type HealthState = "ready" | "needs_setup" | "missing_permission" | "broken_reference" | "sync_required";

type LogLevel = "info" | "warning" | "error";

export interface FounderAccessSummary {
  isFounder: boolean;
  label: string;
  state: FounderState;
  isActive: boolean;
}

export interface FounderUser {
  guildId: string;
  userId: string;
  username: string;
  discordUserId: string;
  grantedAt: string;
}

export interface FounderGrant {
  guildId: string;
  moduleId: string;
  entitlementType: string;
  grantedBy: string;
  source: string;
  state: "active" | "pending" | "revoked";
  note: string;
}

export interface GuildSummary {
  id: string;
  name: string;
  icon: string;
  selected: boolean;
  accessTier: AccessTier;
  founderAccess: FounderAccessSummary;
  healthSummary: string;
  onlineMembers: number;
  syncedChannels: number;
}

export interface ModuleManifest {
  moduleId: string;
  name: string;
  summary: string;
  enabled: boolean;
  featureCount: number;
  state: ModuleState;
  healthState: HealthState;
  lastUpdated: string;
  hasWarnings: boolean;
}

export interface PermissionHealthItem {
  scope: string;
  capability: string;
  blocking: boolean;
  message: string;
  fixHint: string;
  severity: SeverityClass;
}

export interface ModuleFeature {
  id: string;
  label: string;
  enabled: boolean;
}

export interface ModuleHealth {
  moduleId: string;
  state: HealthState;
  severity: HealthSeverity;
  summary: string;
  details: string;
  checks: PermissionHealthItem[];
}

export interface AuditLogRecord {
  id: string;
  at: string;
  actor: string;
  action: string;
  target: string;
  level: LogLevel;
  details: string;
}

export interface DashboardContext {
  guild: GuildSummary;
  modules: ModuleManifest[];
  moduleHealth: Record<string, ModuleHealth>;
  auditLogs: AuditLogRecord[];
  moduleFeatures: Record<string, ModuleFeature[]>;
}

export interface PlaceholderObject {
  id: string;
  name: string;
}

export interface WebhookAliasScopeFilter {
  moduleId?: string;
  channelId?: string;
}

export interface WebhookAliasSeed {
  id: string;
  name: string;
  targetChannelId: string;
  moduleScope: string[];
  channelScope: string[];
  enabled: boolean;
}

export interface WebhookAliasPublic extends WebhookAliasSeed {}

export interface AccessCheck {
  scope: string;
  capability: string;
  granted: boolean;
  message: string;
  fixHint: string;
  severity: SeverityClass;
  blocking: boolean;
}

export const guilds: GuildSummary[] = [
  {
    id: "guild-1111",
    name: "Acme Operations",
    icon: "AO",
    selected: true,
    accessTier: "founder",
    founderAccess: {
      isFounder: true,
      label: "◆ Founder · Lifetime",
      state: "lifetime",
      isActive: true,
    },
    healthSummary: "Ready · 3/4 checks passed",
    onlineMembers: 420,
    syncedChannels: 16,
  },
  {
    id: "guild-2222",
    name: "Creator Hub",
    icon: "CH",
    selected: false,
    accessTier: "pro",
    founderAccess: {
      isFounder: false,
      label: "",
      state: "none",
      isActive: false,
    },
    healthSummary: "Ready · 2/4 checks passed",
    onlineMembers: 130,
    syncedChannels: 9,
  },
];

export const modulesSeed: ModuleManifest[] = [
  {
    moduleId: "events",
    name: "Events",
    summary: "Schedule and announce recurring events.",
    enabled: true,
    featureCount: 7,
    state: "ready",
    healthState: "ready",
    lastUpdated: "2026-07-05T08:00:00Z",
    hasWarnings: false,
  },
  {
    moduleId: "translations",
    name: "Translations",
    summary: "Route messages between channels and map languages.",
    enabled: false,
    featureCount: 4,
    state: "needs_setup",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T06:10:00Z",
    hasWarnings: true,
  },
];

export const moduleHealthSeed: Record<string, ModuleHealth> = {
  events: {
    moduleId: "events",
    state: "ready",
    severity: "info",
    summary: "Dispatcher healthy",
    details: "All required hooks and health checks passed.",
    checks: [
      {
        scope: "guild",
        capability: "discord.events.create",
        blocking: false,
        message: "CREATE_EVENTS permission is available.",
        fixHint: "No action required.",
        severity: "info",
      },
    ],
  },
  translations: {
    moduleId: "translations",
    state: "needs_setup",
    severity: "warning",
    summary: "Setup incomplete",
    details: "Add language routes and default fallback before publish.",
    checks: [
      {
        scope: "module",
        capability: "discord.webhooks.manage",
        blocking: false,
        message: "Webhook alias not yet configured.",
        fixHint: "Open module settings and choose a webhook alias.",
        severity: "warning",
      },
    ],
  },
};

export const auditLogSeed: AuditLogRecord[] = [
  {
    id: "log-1",
    at: "2026-07-05T08:10:00Z",
    actor: "System",
    action: "sync_completed",
    target: "guild-1111",
    level: "info",
    details: "Initial sync state imported for channels and roles.",
  },
  {
    id: "log-2",
    at: "2026-07-05T08:22:00Z",
    actor: "Operator",
    action: "module_published",
    target: "events",
    level: "info",
    details: "Events module published successfully.",
  },
  {
    id: "log-3",
    at: "2026-07-05T08:40:00Z",
    actor: "System",
    action: "permission_health_check",
    target: "translations",
    level: "warning",
    details: "Missing webhook alias for translations route.",
  },
];

export const moduleFeatureSeed: Record<string, ModuleFeature[]> = {
  events: [
    { id: "publish", label: "Auto-publish events to configured webhooks", enabled: true },
    { id: "moderation", label: "Moderation event forwarding", enabled: false },
    { id: "calendar", label: "Calendar sync", enabled: true },
  ],
  translations: [
    { id: "channel_routes", label: "Cross-channel translation routes", enabled: true },
    { id: "fallback", label: "Fallback locales", enabled: false },
    { id: "emoji", label: "Emoji-safe rewriting", enabled: true },
  ],
};

export const accessChecksSeed: AccessCheck[] = [
  {
    scope: "guild",
    capability: "discord.permissions.manage_channels",
    granted: true,
    message: "Channel management is granted for this server.",
    fixHint: "No action required.",
    severity: "info",
    blocking: false,
  },
  {
    scope: "module",
    capability: "discord.webhooks.manage",
    granted: false,
    message: "Missing webhook management permission for translations.",
    fixHint: "Re-run permission checks on server scope.",
    severity: "warning",
    blocking: true,
  },
];

export const serverObjectsSeed = {
  roles: [
    { id: "r-1", name: "Admin" },
    { id: "r-2", name: "Moderator" },
    { id: "r-3", name: "Viewer" },
  ] as PlaceholderObject[],
  channels: [
    { id: "c-1", name: "#general" },
    { id: "c-2", name: "#announcements" },
    { id: "c-3", name: "#alerts" },
  ] as PlaceholderObject[],
  webhookAliases: [
    {
      id: "wa-1",
      name: "primary-events",
      targetChannelId: "c-2",
      moduleScope: ["events"],
      channelScope: ["c-2"],
      enabled: true,
    },
    {
      id: "wa-2",
      name: "translations-forward",
      targetChannelId: "c-3",
      moduleScope: ["translations"],
      channelScope: ["c-3"],
      enabled: true,
    },
    {
      id: "wa-3",
      name: "global-fallback",
      targetChannelId: "c-1",
      moduleScope: [],
      channelScope: [],
      enabled: true,
    },
  ] as WebhookAliasPublic[],
};

const scopeAllows = (candidate: readonly string[], requested: string | undefined): boolean => {
  return requested === undefined || candidate.length === 0 || candidate.includes(requested);
};

export const getWebhookAliasesForScope = (filter: WebhookAliasScopeFilter = {}): WebhookAliasSeed[] => {
  return serverObjectsSeed.webhookAliases.filter((alias) => {
    if (!alias.enabled) {
      return false;
    }

    return (
      scopeAllows(alias.moduleScope, filter.moduleId) &&
      scopeAllows(alias.channelScope, filter.channelId)
    );
  });
};

export const founderUsersSeed: FounderUser[] = [
  {
    guildId: "guild-1111",
    userId: "u-found-1",
    username: "System Founder",
    discordUserId: "111111111111111111",
    grantedAt: "2026-06-01T10:00:00Z",
  },
  {
    guildId: "guild-1111",
    userId: "u-found-2",
    username: "Co-Owner",
    discordUserId: "222222222222222222",
    grantedAt: "2026-06-02T13:15:00Z",
  },
];

export const founderGrantSeed: FounderGrant[] = [
  {
    guildId: "guild-1111",
    moduleId: "events",
    entitlementType: "founder_lifetime",
    grantedBy: "System Founder",
    source: "platform",
    state: "active",
    note: "Initial bootstrap founder entitlement for Events.",
  },
  {
    guildId: "guild-1111",
    moduleId: "translations",
    entitlementType: "founder_grant",
    grantedBy: "System Founder",
    source: "support",
    state: "active",
    note: "Manual placeholder grant for translations.",
  },
];

export const getGuildFounderAccess = (guildId: string): FounderAccessSummary => {
  return guilds.find((item) => item.id === guildId)?.founderAccess ?? {
    isFounder: false,
    label: "",
    state: "none",
    isActive: false,
  };
};

export const getGuildFounderUsers = (guildId: string): FounderUser[] =>
  founderUsersSeed.filter((item) => item.guildId === guildId);

export const getGuildFounderGrants = (guildId: string): FounderGrant[] =>
  founderGrantSeed.filter((item) => item.guildId === guildId);

export const getGuildContext = (guildId: string): DashboardContext => {
  const guild = guilds.find((item) => item.id === guildId) ?? guilds[0];

  return {
    guild,
    modules: modulesSeed,
    moduleHealth: moduleHealthSeed,
    auditLogs: auditLogSeed,
    moduleFeatures: moduleFeatureSeed,
  };
};

export const guildLinkItems = [
  { key: "setup", label: "Setup", path: "setup" },
  { key: "modules", label: "Modules", path: "modules" },
  { key: "access", label: "Access", path: "access" },
  { key: "logs", label: "Logs", path: "logs" },
  { key: "analytics", label: "Analytics", path: "analytics" },
] as const;
