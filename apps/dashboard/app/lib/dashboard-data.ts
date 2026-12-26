export type AccessTier = "founder" | "lifetime" | "pro" | "trial";
type ModuleState = "ready" | "needs_setup" | "disabled";
type FounderState = "none" | "lifetime" | "trial";

type HealthSeverity = "info" | "warning" | "critical";
type SeverityClass = "info" | "warning" | "critical";
type HealthState = "ready" | "needs_setup" | "missing_permission" | "broken_reference" | "sync_required";
export type PermissionLevel = "View" | "Edit" | "Publish" | "Admin";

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
  category: string;
  launchStatus: "Launch" | "Roadmap";
  pricingClass: string;
  requiredPermissions: string[];
  requiredIntents: string[];
  optionalIntents: string[];
  eventsConsumed: string[];
  commandsRegistered: string[];
  webhooksRequested: boolean;
  aliasesSupported: boolean;
  settingsSchemaVersion: number;
  docsSlug: string;
  healthChecks: string[];
  retentionPolicy: string;
}

export interface PermissionHealthItem {
  scope: string;
  capability: string;
  blocking: boolean;
  message: string;
  fixHint: string;
  severity: SeverityClass;
  requestedLevel?: PermissionLevel;
  effectiveLevel?: PermissionLevel;
  hardDenied?: boolean;
  softWarning?: boolean;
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
  actionHint: string;
}

export interface SetupAuthorityGate {
  state: SetupStepState;
  owner: boolean;
  administrator: boolean;
  manageGuildOnly: boolean;
  message: string;
  canContinue: boolean;
  blockingReason: string | null;
}

export interface SetupBotInstallScopes {
  requiredScopes: string[];
  optionalScopes: string[];
  missingScopes: string[];
  prompt: string;
}

export interface SetupBotPermissionContract {
  permissionKey: string;
  source: string;
  scope: string;
  required: boolean;
  reason: string;
}

export interface SetupBotInvitePlaceholder {
  url: string;
  available: boolean;
  placeholder: boolean;
  placeholderReason: string;
}

export interface SetupBotInstallStatus {
  state: SetupBotInstallState;
  installed: boolean;
  inviteLinkAvailable: boolean;
  message: string;
  scopes: SetupBotInstallScopes;
  permissionContracts: SetupBotPermissionContract[];
  invitePlaceholder: SetupBotInvitePlaceholder;
}

export interface SetupDiscordSyncReadiness {
  state: SetupStepState;
  requiredTargets: string[];
  completedTargets: string[];
  blockedTargets: string[];
  readyForPublish: boolean;
  message: string;
}

export interface SetupDiscordSyncStatus {
  state: SetupStepState;
  channelsSynced: boolean;
  rolesSynced: boolean;
  lastSyncedAt: string | null;
  message: string;
  readiness: SetupDiscordSyncReadiness;
}

export interface SetupPermissionSnapshot {
  state: SetupStepState;
  checks: PermissionHealthItem[];
  publishReady: boolean;
  testReady: boolean;
  note: string;
}

export interface SetupStarterModules {
  state: SetupStepState;
  requiredIds: string[];
  starterIds: string[];
  selectedIds: string[];
  minimumRequired: number;
}

export interface SetupPublishReadiness {
  state: SetupStepState;
  canPublish: boolean;
  canTest: boolean;
  blockers: string[];
  message: string;
}

export interface SetupCompletion {
  state: SetupStepState;
  completed: boolean;
  completedAt: string | null;
  nextStepId: SetupStepId | null;
}

export interface GuildSetupState {
  guildId: string;
  placeholder: boolean;
  placeholderReason: string;
  firstRun: boolean;
  steps: SetupStep[];
  authorityGate: SetupAuthorityGate;
  botInstall: SetupBotInstallStatus;
  discordSync: SetupDiscordSyncStatus;
  permissionSnapshot: SetupPermissionSnapshot;
  starterModules: SetupStarterModules;
  publishReadiness: SetupPublishReadiness;
  completion: SetupCompletion;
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
  requestedLevel?: PermissionLevel;
  effectiveLevel?: PermissionLevel;
  hardDenied?: boolean;
  softWarning?: boolean;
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

const moduleCatalogueSeed: ModuleManifest[] = [
  {
    moduleId: "server-management-and-automation",
    name: "Server Management",
    summary: "Automations, custom commands, and server controls.",
    enabled: false,
    featureCount: 6,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T06:00:00Z",
    hasWarnings: false,
    category: "Core",
    launchStatus: "Launch",
    pricingClass: "Mixed",
    requiredPermissions: ["MANAGE_GUILD"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: ["GUILD_PRESENCES"],
    eventsConsumed: ["message_create", "guild_update"],
    commandsRegistered: ["/setup", "/config", "/status"],
    webhooksRequested: true,
    aliasesSupported: true,
    settingsSchemaVersion: 1,
    docsSlug: "server-management-and-automation",
    healthChecks: ["permission", "intent", "configuration"],
    retentionPolicy: "minimal_operational_retention",
  },
  {
    moduleId: "tickets-and-transcripts",
    name: "Tickets & Transcripts",
    summary: "Panel builder, claims, and transcript exports.",
    enabled: false,
    featureCount: 8,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T05:58:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Mixed",
    requiredPermissions: ["MANAGE_CHANNELS", "MANAGE_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_MEMBERS"],
    optionalIntents: ["GUILD_PRESENCES"],
    eventsConsumed: ["interaction_create", "message_create"],
    commandsRegistered: ["/ticket", "/transcript"],
    webhooksRequested: true,
    aliasesSupported: true,
    settingsSchemaVersion: 1,
    docsSlug: "tickets-and-transcripts",
    healthChecks: ["permission", "channel_references", "entitlement"],
    retentionPolicy: "config_and_transcripts_retained",
  },
  {
    moduleId: "onboarding-welcome-and-goodbye",
    name: "Onboarding, Welcome, and Goodbye",
    summary: "Welcome, role setup, and departure messaging.",
    enabled: false,
    featureCount: 3,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T05:50:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["SEND_MESSAGES"],
    requiredIntents: ["GUILD_MEMBERS", "GUILD_MESSAGES"],
    optionalIntents: [],
    eventsConsumed: ["guild_member_add", "guild_member_remove"],
    commandsRegistered: ["/welcome", "/goodbye"],
    webhooksRequested: true,
    aliasesSupported: true,
    settingsSchemaVersion: 1,
    docsSlug: "onboarding-welcome-and-goodbye",
    healthChecks: ["permission", "channel_references"],
    retentionPolicy: "minimal_operational_retention",
  },
  {
    moduleId: "moderation-and-auto-mod",
    name: "Moderation and Auto-Mod",
    summary: "Moderation rules and automated enforcement controls.",
    enabled: false,
    featureCount: 7,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T05:40:00Z",
    hasWarnings: false,
    category: "Moderation",
    launchStatus: "Launch",
    pricingClass: "Mixed",
    requiredPermissions: ["KICK_MEMBERS", "BAN_MEMBERS"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_MODERATION"],
    optionalIntents: ["MESSAGE_CONTENT"],
    eventsConsumed: ["message_create", "guild_member_update"],
    commandsRegistered: ["/warn", "/mute", "/lookup"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "moderation-and-auto-mod",
    healthChecks: ["permission", "role_hierarchy"],
    retentionPolicy: "audit_retention",
  },
  {
    moduleId: "activity-and-audit-logging",
    name: "Activity & Audit Logging",
    summary: "Track activity, moderation, and operational events.",
    enabled: false,
    featureCount: 5,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T05:35:00Z",
    hasWarnings: false,
    category: "Analytics",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["VIEW_AUDIT_LOG", "READ_MESSAGE_HISTORY"],
    requiredIntents: ["GUILD_AUDIT_LOG_ENTRY_CREATE"],
    optionalIntents: [],
    eventsConsumed: ["audit_log_entry", "audit_log"],
    commandsRegistered: ["/audit", "/activity"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "activity-and-audit-logging",
    healthChecks: ["permission", "storage"],
    retentionPolicy: "configurable_audit_retention",
  },
  {
    moduleId: "utilities",
    name: "Utilities",
    summary: "General utility and quality-of-life commands.",
    enabled: false,
    featureCount: 6,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T05:20:00Z",
    hasWarnings: false,
    category: "Automation",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["SEND_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: [],
    eventsConsumed: ["message_create"],
    commandsRegistered: ["/help", "/ping", "/time"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "utilities",
    healthChecks: ["permission", "configuration"],
    retentionPolicy: "minimal_operational_retention",
  },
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
    category: "Events",
    launchStatus: "Launch",
    pricingClass: "Pro",
    requiredPermissions: ["CREATE_EVENTS", "MANAGE_EVENTS"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_SCHEDULED_EVENTS"],
    optionalIntents: ["GUILD_MEMBERS"],
    eventsConsumed: ["guild_scheduled_event_create", "guild_scheduled_event_update"],
    commandsRegistered: ["/events", "/reminder", "/calendar"],
    webhooksRequested: true,
    aliasesSupported: true,
    settingsSchemaVersion: 1,
    docsSlug: "events",
    healthChecks: ["permission", "entitlement", "reference"],
    retentionPolicy: "event_operational_retention",
  },
  {
    moduleId: "translations-and-language-mesh",
    name: "Translations & Language Mesh",
    summary: "Cross-channel translation routing with language mesh policies.",
    enabled: false,
    featureCount: 4,
    state: "needs_setup",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T06:10:00Z",
    hasWarnings: true,
    category: "Core",
    launchStatus: "Launch",
    pricingClass: "Mixed",
    requiredPermissions: ["MANAGE_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: ["MESSAGE_CONTENT"],
    eventsConsumed: ["message_create", "message_update", "message_delete"],
    commandsRegistered: ["/translate", "/language"],
    webhooksRequested: true,
    aliasesSupported: true,
    settingsSchemaVersion: 1,
    docsSlug: "translations-and-language-mesh",
    healthChecks: ["permission", "entitlement", "webhook"],
    retentionPolicy: "route_configuration_retention",
  },
  {
    moduleId: "social-alerts",
    name: "Social Alerts",
    summary: "Route and broadcast social event notifications.",
    enabled: false,
    featureCount: 4,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T05:10:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_CHANNELS", "SEND_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: [],
    eventsConsumed: ["guild_member_add", "guild_member_remove"],
    commandsRegistered: ["/social-alert", "/alert"],
    webhooksRequested: true,
    aliasesSupported: true,
    settingsSchemaVersion: 1,
    docsSlug: "social-alerts",
    healthChecks: ["permission", "channel_references"],
    retentionPolicy: "configuration_retention",
  },
  {
    moduleId: "engagement-and-fun",
    name: "Engagement and Fun",
    summary: "Social engagement and participation mechanics.",
    enabled: false,
    featureCount: 5,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T05:05:00Z",
    hasWarnings: false,
    category: "Engagement",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["SEND_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: ["MESSAGE_CONTENT"],
    eventsConsumed: ["message_reaction_add"],
    commandsRegistered: ["/fun", "/game"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "engagement-and-fun",
    healthChecks: ["permission"],
    retentionPolicy: "minimal_operational_retention",
  },
  {
    moduleId: "bot-personalizer-and-leaderboard",
    name: "Bot Personalizer and Leaderboard",
    summary: "Bot persona and lightweight leaderboard workflows.",
    enabled: false,
    featureCount: 4,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T04:50:00Z",
    hasWarnings: false,
    category: "Engagement",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["SEND_MESSAGES", "READ_MESSAGE_HISTORY"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_MEMBERS"],
    optionalIntents: ["PRESENCE_UPDATE"],
    eventsConsumed: ["message_create", "guild_member_update"],
    commandsRegistered: ["/leaderboard", "/profile"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "bot-personalizer-and-leaderboard",
    healthChecks: ["permission", "storage"],
    retentionPolicy: "statistical_retention",
  },
  {
    moduleId: "verification-and-anti-raid",
    name: "Verification and Anti-Raid",
    summary: "Verification checks and anti-abuse safeguards.",
    enabled: false,
    featureCount: 6,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T04:40:00Z",
    hasWarnings: false,
    category: "Moderation",
    launchStatus: "Launch",
    pricingClass: "Mixed",
    requiredPermissions: ["MANAGE_GUILD", "MODERATE_MEMBERS"],
    requiredIntents: ["GUILD_MEMBERS", "GUILD_PRESENCES"],
    optionalIntents: ["GUILD_MESSAGES"],
    eventsConsumed: ["guild_member_add", "guild_member_update"],
    commandsRegistered: ["/verify", "/security"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "verification-and-anti-raid",
    healthChecks: ["permission", "intents", "configuration"],
    retentionPolicy: "verification_state_retention",
  },
  {
    moduleId: "auto-responder-and-triggers",
    name: "Auto-Responder and Triggers",
    summary: "Rule-based responses for recurring patterns.",
    enabled: false,
    featureCount: 5,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T04:32:00Z",
    hasWarnings: false,
    category: "Automation",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_MESSAGES", "SEND_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: ["MESSAGE_CONTENT"],
    eventsConsumed: ["message_create", "message_update"],
    commandsRegistered: ["/auto-responder", "/trigger"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "auto-responder-and-triggers",
    healthChecks: ["permission", "configuration"],
    retentionPolicy: "trigger_configuration_retention",
  },
  {
    moduleId: "suggestions-and-community-reports",
    name: "Suggestions and Community Reports",
    summary: "Suggestion intake and community reporting workflow.",
    enabled: false,
    featureCount: 5,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T04:20:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["READ_MESSAGE_HISTORY", "ADD_REACTIONS"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: ["MESSAGE_CONTENT"],
    eventsConsumed: ["message_create", "message_reaction_add"],
    commandsRegistered: ["/suggest", "/report"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "suggestions-and-community-reports",
    healthChecks: ["permission", "configuration"],
    retentionPolicy: "feedback_retention",
  },
  {
    moduleId: "applications-and-staff-recruitment",
    name: "Applications and Staff Recruitment",
    summary: "Staff applications and hiring workflow tooling.",
    enabled: false,
    featureCount: 6,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T04:10:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Mixed",
    requiredPermissions: ["MANAGE_CHANNELS", "READ_MESSAGE_HISTORY"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_MEMBERS"],
    optionalIntents: [],
    eventsConsumed: ["interaction_create"],
    commandsRegistered: ["/applications", "/reviewers"],
    webhooksRequested: true,
    aliasesSupported: true,
    settingsSchemaVersion: 1,
    docsSlug: "applications-and-staff-recruitment",
    healthChecks: ["permission", "webhook", "role_hierarchy"],
    retentionPolicy: "application_retention",
  },
  {
    moduleId: "booster-perks",
    name: "Booster Perks",
    summary: "Booster reward channels and role gating.",
    enabled: false,
    featureCount: 4,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T04:00:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_ROLES", "MANAGE_CHANNELS"],
    requiredIntents: ["GUILD_MEMBERS", "GUILD_ROLES"],
    optionalIntents: [],
    eventsConsumed: ["guild_member_update", "guild_update"],
    commandsRegistered: ["/booster", "/perk"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "booster-perks",
    healthChecks: ["permission", "role_hierarchy", "reference"],
    retentionPolicy: "boost_entitlement_retention",
  },
  {
    moduleId: "sticky-messages",
    name: "Sticky Messages",
    summary: "Recurring top messages with update controls.",
    enabled: false,
    featureCount: 3,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T03:50:00Z",
    hasWarnings: false,
    category: "Automation",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_MESSAGES", "SEND_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: [],
    eventsConsumed: ["message_create"],
    commandsRegistered: ["/sticky", "/unpin"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "sticky-messages",
    healthChecks: ["permission", "channel_references"],
    retentionPolicy: "message_template_retention",
  },
  {
    moduleId: "confession-and-anonymous-inbox",
    name: "Confession and Anonymous Inbox",
    summary: "Anonymous channel-based submission experience.",
    enabled: false,
    featureCount: 5,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T03:42:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_CHANNELS", "SEND_MESSAGES", "READ_MESSAGE_HISTORY"],
    requiredIntents: ["GUILD_MESSAGES", "DIRECT_MESSAGES"],
    optionalIntents: ["MESSAGE_CONTENT"],
    eventsConsumed: ["message_create", "message_update"],
    commandsRegistered: ["/confess", "/inbox"],
    webhooksRequested: true,
    aliasesSupported: true,
    settingsSchemaVersion: 1,
    docsSlug: "confession-and-anonymous-inbox",
    healthChecks: ["permission", "channel_references", "configuration"],
    retentionPolicy: "moderated_submission_retention",
  },
  {
    moduleId: "counting-trivia-and-mini-games",
    name: "Counting, Trivia, and Mini-Games",
    summary: "Community participation games with light challenge mechanics.",
    enabled: false,
    featureCount: 5,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T03:35:00Z",
    hasWarnings: false,
    category: "Engagement",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["SEND_MESSAGES", "READ_MESSAGE_HISTORY"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: ["MESSAGE_CONTENT"],
    eventsConsumed: ["message_create", "message_reaction_add"],
    commandsRegistered: ["/game", "/count", "/trivia"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "counting-trivia-and-mini-games",
    healthChecks: ["permission", "configuration"],
    retentionPolicy: "game_session_retention",
  },
  {
    moduleId: "server-analytics-and-insights",
    name: "Server Analytics and Insights",
    summary: "Dashboard-ready server insights and growth signals.",
    enabled: false,
    featureCount: 6,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T03:25:00Z",
    hasWarnings: false,
    category: "Analytics",
    launchStatus: "Launch",
    pricingClass: "Mixed",
    requiredPermissions: ["VIEW_GUILD_INSIGHTS", "READ_MESSAGE_HISTORY"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_MEMBERS"],
    optionalIntents: ["GUILD_PRESENCES"],
    eventsConsumed: ["guild_update", "message_create", "guild_member_add"],
    commandsRegistered: ["/analytics", "/insights"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "server-analytics-and-insights",
    healthChecks: ["permission", "storage"],
    retentionPolicy: "aggregated_metrics_retention",
  },
  {
    moduleId: "voice-features",
    name: "Voice Features",
    summary: "Voice channel management and movement utilities.",
    enabled: false,
    featureCount: 4,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T03:15:00Z",
    hasWarnings: false,
    category: "Voice",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["CONNECT", "MOVE_MEMBERS"],
    requiredIntents: ["GUILD_VOICE_STATES"],
    optionalIntents: ["GUILD_MEMBERS"],
    eventsConsumed: ["voice_state_update", "guild_voice_state_update"],
    commandsRegistered: ["/voice", "/move"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "voice-features",
    healthChecks: ["permission", "configuration"],
    retentionPolicy: "voice_session_retention",
  },
  {
    moduleId: "invite-tracking-and-rewards",
    name: "Invite Tracking and Rewards",
    summary: "Invite attribution and invite-driven rewards.",
    enabled: false,
    featureCount: 4,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T03:05:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_GUILD", "MANAGE_CHANNELS"],
    requiredIntents: ["GUILD_MEMBERS"],
    optionalIntents: ["GUILD_PRESENCES"],
    eventsConsumed: ["guild_member_add", "guild_member_remove"],
    commandsRegistered: ["/invites", "/rewards"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "invite-tracking-and-rewards",
    healthChecks: ["permission", "configuration"],
    retentionPolicy: "invite_audit_retention",
  },
  {
    moduleId: "bump-reminders",
    name: "Bump Reminders",
    summary: "Reminder tooling for periodic boosts and prompts.",
    enabled: false,
    featureCount: 3,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T02:55:00Z",
    hasWarnings: false,
    category: "Engagement",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["SEND_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: [],
    eventsConsumed: ["timer_tick"],
    commandsRegistered: ["/bump", "/remind"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "bump-reminders",
    healthChecks: ["permission", "scheduler"],
    retentionPolicy: "reminder_schedule_retention",
  },
  {
    moduleId: "tags-and-canned-responses",
    name: "Tags and Canned Responses",
    summary: "Reusable templated responses for common questions.",
    enabled: false,
    featureCount: 3,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T02:48:00Z",
    hasWarnings: false,
    category: "Automation",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["SEND_MESSAGES", "MANAGE_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: [],
    eventsConsumed: ["message_create"],
    commandsRegistered: ["/tag", "/responses"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "tags-and-canned-responses",
    healthChecks: ["permission", "configuration"],
    retentionPolicy: "template_retention",
  },
  {
    moduleId: "thread-management",
    name: "Thread Management",
    summary: "Thread lifecycle management and cleanup controls.",
    enabled: false,
    featureCount: 4,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T02:40:00Z",
    hasWarnings: false,
    category: "Moderation",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_THREADS", "MANAGE_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: [],
    eventsConsumed: ["thread_create", "thread_update", "thread_delete"],
    commandsRegistered: ["/thread", "/clean-threads"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "thread-management",
    healthChecks: ["permission", "configuration"],
    retentionPolicy: "thread_configuration_retention",
  },
  {
    moduleId: "music",
    name: "Music",
    summary: "Roadmap: queueing and playback control surfaces.",
    enabled: false,
    featureCount: 6,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T02:30:00Z",
    hasWarnings: false,
    category: "Roadmap",
    launchStatus: "Roadmap",
    pricingClass: "Roadmap Only",
    requiredPermissions: ["CONNECT", "SPEAK"],
    requiredIntents: ["GUILD_VOICE_STATES", "GUILD_MESSAGES"],
    optionalIntents: [],
    eventsConsumed: ["voice_state_update"],
    commandsRegistered: ["/music", "/dj", "/playlist"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "music",
    healthChecks: ["permission", "external_service"],
    retentionPolicy: "roadmap_only",
  },
  {
    moduleId: "community-goals-and-milestones",
    name: "Community Goals and Milestones",
    summary: "Collective goals with progress announcements.",
    enabled: false,
    featureCount: 4,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T02:20:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_CHANNELS", "SEND_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_MEMBERS"],
    optionalIntents: [],
    eventsConsumed: ["guild_member_add", "guild_member_remove"],
    commandsRegistered: ["/goals", "/milestones"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "community-goals-and-milestones",
    healthChecks: ["permission", "channel_references"],
    retentionPolicy: "goal_progress_retention",
  },
  {
    moduleId: "trust-and-watchlist-system",
    name: "Trust and Watchlist System",
    summary: "Trust scoring and watchlist controls for risk mitigation.",
    enabled: false,
    featureCount: 6,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T02:15:00Z",
    hasWarnings: false,
    category: "Moderation",
    launchStatus: "Launch",
    pricingClass: "Pro",
    requiredPermissions: ["KICK_MEMBERS", "BAN_MEMBERS", "MODERATE_MEMBERS"],
    requiredIntents: ["GUILD_MEMBERS", "GUILD_AUDIT_LOG_ENTRY_CREATE"],
    optionalIntents: ["PRESENCE_UPDATE"],
    eventsConsumed: ["audit_log_entry", "guild_member_update"],
    commandsRegistered: ["/watchlist", "/trust"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "trust-and-watchlist-system",
    healthChecks: ["permission", "intent", "configuration"],
    retentionPolicy: "risk_score_retention",
  },
  {
    moduleId: "member-spotlight-and-server-digest",
    name: "Member Spotlight and Server Digest",
    summary: "Automated member spotlights and periodic digests.",
    enabled: false,
    featureCount: 4,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T02:08:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_CHANNELS", "SEND_MESSAGES", "READ_MESSAGE_HISTORY"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_MEMBERS"],
    optionalIntents: [],
    eventsConsumed: ["guild_member_add", "guild_member_remove"],
    commandsRegistered: ["/spotlight", "/digest"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "member-spotlight-and-server-digest",
    healthChecks: ["permission", "channel_references"],
    retentionPolicy: "digest_snapshot_retention",
  },
  {
    moduleId: "time-capsule",
    name: "Time Capsule",
    summary: "Scheduled delayed posts and retrospective message drops.",
    enabled: false,
    featureCount: 3,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T01:58:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["SEND_MESSAGES", "MANAGE_CHANNELS"],
    requiredIntents: ["GUILD_MESSAGES"],
    optionalIntents: [],
    eventsConsumed: ["timer_tick", "message_create"],
    commandsRegistered: ["/time-capsule", "/schedule"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "time-capsule",
    healthChecks: ["permission", "scheduler", "channel_references"],
    retentionPolicy: "scheduled_message_retention",
  },
  {
    moduleId: "role-quiz-and-onboarding-questionnaire",
    name: "Role Quiz and Onboarding Questionnaire",
    summary: "Role assignment questionnaires for joining pathways.",
    enabled: false,
    featureCount: 6,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T01:50:00Z",
    hasWarnings: false,
    category: "Community",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_ROLES", "SEND_MESSAGES"],
    requiredIntents: ["GUILD_MEMBERS", "GUILD_MESSAGES", "GUILD_MESSAGE_REACTIONS"],
    optionalIntents: [],
    eventsConsumed: ["guild_member_add", "message_reaction_add", "interaction_create"],
    commandsRegistered: ["/quiz", "/roles"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "role-quiz-and-onboarding-questionnaire",
    healthChecks: ["permission", "role_hierarchy", "configuration"],
    retentionPolicy: "onboarding_progress_retention",
  },
  {
    moduleId: "cross-server-alliance-tools",
    name: "Cross-Server Alliance Tools",
    summary: "Coordinate campaigns and cross-server initiatives.",
    enabled: false,
    featureCount: 4,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T01:40:00Z",
    hasWarnings: false,
    category: "Social",
    launchStatus: "Launch",
    pricingClass: "Mixed",
    requiredPermissions: ["MANAGE_GUILD", "SEND_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_MEMBERS"],
    optionalIntents: ["MESSAGE_CONTENT"],
    eventsConsumed: ["guild_update", "message_create"],
    commandsRegistered: ["/alliance", "/partner"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "cross-server-alliance-tools",
    healthChecks: ["permission", "configuration"],
    retentionPolicy: "partnership_record_retention",
  },
  {
    moduleId: "advanced-economy-and-mini-games",
    name: "Advanced Economy and Mini-Games",
    summary: "Simulated server currency, rewards, and mini-game interactions.",
    enabled: false,
    featureCount: 7,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T01:30:00Z",
    hasWarnings: false,
    category: "Economy",
    launchStatus: "Launch",
    pricingClass: "Mixed",
    requiredPermissions: ["MANAGE_CHANNELS", "SEND_MESSAGES"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_MEMBERS"],
    optionalIntents: [],
    eventsConsumed: ["message_reaction_add", "message_create"],
    commandsRegistered: ["/balance", "/shop", "/rewards", "/rewardspin"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "advanced-economy-and-mini-games",
    healthChecks: ["permission", "transaction_config"],
    retentionPolicy: "economy_ledger_retention",
  },
  {
    moduleId: "collaborative-story",
    name: "Collaborative Story",
    summary: "Shared narrative workflows with chapter progression.",
    enabled: false,
    featureCount: 4,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T01:20:00Z",
    hasWarnings: false,
    category: "Engagement",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_CHANNELS", "SEND_MESSAGES", "ADD_REACTIONS"],
    requiredIntents: ["GUILD_MESSAGES", "GUILD_MESSAGE_REACTIONS"],
    optionalIntents: ["MESSAGE_CONTENT"],
    eventsConsumed: ["message_create", "message_reaction_add"],
    commandsRegistered: ["/story", "/chapter"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "collaborative-story",
    healthChecks: ["permission", "channel_references"],
    retentionPolicy: "story_progress_retention",
  },
  {
    moduleId: "dynamic-channel-names",
    name: "Dynamic Channel Names",
    summary: "Dynamic or scheduled channel naming rules.",
    enabled: false,
    featureCount: 3,
    state: "disabled",
    healthState: "needs_setup",
    lastUpdated: "2026-07-05T01:10:00Z",
    hasWarnings: false,
    category: "Automation",
    launchStatus: "Launch",
    pricingClass: "Free",
    requiredPermissions: ["MANAGE_CHANNELS"],
    requiredIntents: ["GUILD_VOICE_STATES", "GUILD_MEMBERS"],
    optionalIntents: [],
    eventsConsumed: ["guild_update", "voice_state_update"],
    commandsRegistered: ["/channels", "/rename"],
    webhooksRequested: false,
    aliasesSupported: false,
    settingsSchemaVersion: 1,
    docsSlug: "dynamic-channel-names",
    healthChecks: ["permission", "role_hierarchy", "channel_references"],
    retentionPolicy: "configuration_retention",
  },
];

export const modulesSeed: ModuleManifest[] = moduleCatalogueSeed;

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
        requestedLevel: "Edit",
        effectiveLevel: "Edit",
        hardDenied: false,
        softWarning: false,
      },
    ],
  },
  "translations-and-language-mesh": {
    moduleId: "translations-and-language-mesh",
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
        requestedLevel: "Publish",
        effectiveLevel: "View",
        hardDenied: false,
        softWarning: true,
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
    target: "translations-and-language-mesh",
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
  "translations-and-language-mesh": [
    { id: "channel_routes", label: "Cross-channel translation routes", enabled: true },
    { id: "fallback", label: "Fallback locales", enabled: false },
    { id: "emoji", label: "Emoji-safe rewriting", enabled: true },
  ],
};

const setupStateSeed: Record<string, GuildSetupState> = {
  "guild-1111": {
    guildId: "guild-1111",
    placeholder: true,
    placeholderReason: "Setup contract scaffold placeholder.",
    firstRun: true,
    steps: [
      {
        id: "first_run",
        title: "First-run onboarding",
        state: "complete",
        blocking: false,
        message: "Initial scaffold state has loaded.",
        actionHint: "Review setup steps and continue.",
      },
      {
        id: "authority_gate",
        title: "Server authority",
        state: "ready",
        blocking: false,
        message: "Owner/Admin access is represented by static authorization snapshot.",
        actionHint: "Keep authority snapshot aligned with dashboard access controls.",
      },
      {
        id: "bot_install",
        title: "Bot install / invite",
        state: "in_progress",
        blocking: false,
        message: "Bot install remains a placeholder in setup scaffold.",
        actionHint: "Invite flow is not wired in this slice.",
      },
      {
        id: "discord_sync",
        title: "Discord object sync",
        state: "in_progress",
        blocking: false,
        message: "Channel and role sync is scaffold-only.",
        actionHint: "Use placeholder object selectors until sync implementation exists.",
      },
      {
        id: "permission_health",
        title: "Permission health checks",
        state: "in_progress",
        blocking: true,
        message: "Warnings are visible in baseline checks.",
        actionHint: "Review permission checks and module prerequisites.",
      },
      {
        id: "starter_modules",
        title: "Starter module selection",
        state: "in_progress",
        blocking: false,
        message: "Starter modules are predefined by canonical IDs.",
        actionHint: "Select starter modules for initial publish draft.",
      },
      {
        id: "publish_readiness",
        title: "Publish/test readiness",
        state: "blocked",
        blocking: true,
        message: "Readiness blocked by scaffold-only checks.",
        actionHint: "Complete placeholder prerequisites for readiness state.",
      },
      {
        id: "completion",
        title: "Completion",
        state: "not_started",
        blocking: false,
        message: "Complete gating steps to finish setup.",
        actionHint: "Complete publish readiness to mark setup complete.",
      },
    ],
    authorityGate: {
      state: "ready",
      owner: true,
      administrator: false,
      manageGuildOnly: true,
      message: "Owner/Admin scope is represented as static scaffold state.",
      canContinue: true,
      blockingReason: null,
    },
    botInstall: {
      state: "ready_to_authorize",
      installed: false,
      inviteLinkAvailable: false,
      message: "Bot invite flow is intentionally static and non-interactive.",
      scopes: {
        requiredScopes: ["bot", "applications.commands"],
        optionalScopes: ["applications.commands.permissions.update"],
        missingScopes: ["bot"],
        prompt: "Authorize the placeholder bot using static contract scopes.",
      },
      permissionContracts: [
        {
          permissionKey: "discord.oauth.bot",
          source: "contract",
          scope: "global",
          required: true,
          reason: "Bot setup/install contract requires explicit placeholder authorization.",
        },
      ],
      invitePlaceholder: {
        url: "https://discord.com/oauth2/authorize?client_id=placeholder.client.id&scope=bot%20applications.commands",
        available: false,
        placeholder: true,
        placeholderReason: "Not implemented in install contract scaffold.",
      },
    },
    discordSync: {
      state: "in_progress",
      channelsSynced: false,
      rolesSynced: false,
      lastSyncedAt: "2026-07-05T00:00:00Z",
      message: "Object sync status is derived from static placeholders.",
      readiness: {
        state: "in_progress",
        requiredTargets: ["guild_channels", "guild_roles", "guild_commands", "guild_webhooks"],
        completedTargets: ["guild_channels"],
        blockedTargets: ["guild_roles", "guild_commands", "guild_webhooks"],
        readyForPublish: false,
        message: "Discord sync readiness is static and non-destructive.",
      },
    },
    permissionSnapshot: {
      state: "ready",
      publishReady: false,
      testReady: false,
      checks: [
        {
          scope: "module",
          capability: "discord.webhooks.manage",
          message: "Webhook management for translations is missing in seed checks.",
          fixHint: "Wire webhook alias placeholder config in scaffold.",
          severity: "warning",
          blocking: true,
          requestedLevel: "Publish",
          effectiveLevel: "View",
          hardDenied: false,
          softWarning: true,
        },
      ],
      note: "Seeded permission health checks are intentionally static.",
    },
    starterModules: {
      state: "in_progress",
      requiredIds: ["server-management-and-automation"],
      starterIds: ["server-management-and-automation", "events"],
      selectedIds: ["events"],
      minimumRequired: 1,
    },
    publishReadiness: {
      state: "blocked",
      canPublish: false,
      canTest: false,
      blockers: ["bot_install", "permission_health"],
      message: "Cannot publish/test in scaffold mode.",
    },
    completion: {
      state: "not_started",
      completed: false,
      completedAt: null,
      nextStepId: "permission_health",
    },
  },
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
    requestedLevel: "Edit",
    effectiveLevel: "Edit",
    hardDenied: false,
    softWarning: false,
  },
  {
    scope: "module",
    capability: "discord.webhooks.manage",
    granted: false,
    message: "Missing webhook management permission for translations.",
    fixHint: "Re-run permission checks on server scope.",
    severity: "warning",
    blocking: true,
    requestedLevel: "Publish",
    effectiveLevel: "View",
    hardDenied: false,
    softWarning: true,
  },
  {
    scope: "module",
    capability: "discord.guild.admin",
    granted: false,
    message: "Music module is scaffold-only and currently hard denied for admin surfaces.",
    fixHint: "Keep hard deny in place until music launch slice ships.",
    severity: "critical",
    blocking: true,
    requestedLevel: "Admin",
    effectiveLevel: "View",
    hardDenied: true,
    softWarning: false,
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
      moduleScope: ["translations-and-language-mesh"],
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
    moduleId: "translations-and-language-mesh",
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
  // Add Logs when an authorized audit-history route is implemented.
  { key: "analytics", label: "Analytics", path: "analytics" },
] as const;

export const getGuildSetupState = (guildId: string): GuildSetupState => {
  return (
    setupStateSeed[guildId] ??
    setupStateSeed["guild-1111"] ??
    {
      guildId,
      placeholder: true,
      placeholderReason: "Setup fallback scaffold state.",
      firstRun: true,
      steps: [],
      authorityGate: {
        state: "not_started",
        owner: false,
        administrator: false,
        manageGuildOnly: false,
        message: "No setup seed found for this guild.",
        canContinue: false,
        blockingReason: "guild_setup_seed_missing",
      },
      botInstall: {
        state: "not_started",
        installed: false,
        inviteLinkAvailable: false,
        message: "No setup seed found for this guild.",
        scopes: {
          requiredScopes: [],
          optionalScopes: [],
          missingScopes: [],
          prompt: "No setup seed install scope details are available.",
        },
        permissionContracts: [],
        invitePlaceholder: {
          url: "https://discord.com/oauth2/authorize?client_id=placeholder&scope=bot%20applications.commands",
          available: false,
          placeholder: true,
          placeholderReason: "No setup seed found for this guild.",
        },
      },
      discordSync: {
        state: "not_started",
        channelsSynced: false,
        rolesSynced: false,
        lastSyncedAt: null,
        message: "No setup seed found for this guild.",
        readiness: {
          state: "not_started",
          requiredTargets: [],
          completedTargets: [],
          blockedTargets: ["guild_seed_missing"],
          readyForPublish: false,
          message: "No setup seed found for this guild.",
        },
      },
      permissionSnapshot: {
        state: "not_started",
        checks: [],
        publishReady: false,
        testReady: false,
        note: "No setup seed found for this guild.",
      },
      starterModules: {
        state: "not_started",
        requiredIds: [],
        starterIds: [],
        selectedIds: [],
        minimumRequired: 1,
      },
      publishReadiness: {
        state: "not_started",
        canPublish: false,
        canTest: false,
        blockers: ["guild_setup_seed_missing"],
        message: "No setup seed found for this guild.",
      },
      completion: {
        state: "not_started",
        completed: false,
        completedAt: null,
        nextStepId: null,
      },
    }
  );
};
