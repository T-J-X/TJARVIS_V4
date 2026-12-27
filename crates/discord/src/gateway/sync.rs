use crate::gateway::{
    capability::Capability,
    event::{NormalizedGatewayEvent, NormalizedGatewayEventType},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncMode {
    InitialFull,
    Manual,
    Incremental,
    StaleCacheRefresh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GuildSyncTarget {
    GuildMetadata,
    Roles,
    Channels,
    ScheduledEvents,
    Webhooks,
    PermissionAudit,
}

impl GuildSyncTarget {
    pub fn as_str(&self) -> &str {
        match self {
            Self::GuildMetadata => "guild_metadata",
            Self::Roles => "roles",
            Self::Channels => "channels",
            Self::ScheduledEvents => "scheduled_events",
            Self::Webhooks => "webhooks",
            Self::PermissionAudit => "permission_health",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncState {
    NeverSynced,
    Running,
    Healthy,
    RequiresSync,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModuleHealthState {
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

impl ModuleHealthState {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ready => "ready",
            Self::NeedsSetup => "needs_setup",
            Self::MissingPermission => "missing_permission",
            Self::MissingEntitlement => "missing_entitlement",
            Self::BrokenReference => "broken_reference",
            Self::RateLimited => "rate_limited",
            Self::Degraded => "degraded",
            Self::Disabled => "disabled",
            Self::Roadmap => "roadmap",
            Self::SyncRequired => "sync_required",
            Self::ExternalAccountRequired => "external_account_required",
            Self::RoleHierarchyFailed => "role_hierarchy_failed",
            Self::IntentRequired => "intent_required",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthSeverity {
    Info,
    Warning,
    Blocking,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildSyncPlan {
    pub guild_id: String,
    pub sync_mode: SyncMode,
    pub targets: Vec<GuildSyncTarget>,
}

impl GuildSyncPlan {
    pub fn new(
        guild_id: impl Into<String>,
        sync_mode: SyncMode,
        targets: Vec<GuildSyncTarget>,
    ) -> Self {
        Self {
            guild_id: guild_id.into(),
            sync_mode,
            targets,
        }
    }

    pub fn with_targets(mut self, mut targets: Vec<GuildSyncTarget>) -> Self {
        targets.sort_unstable();
        targets.dedup();
        self.targets = targets;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionHealthCheck {
    pub capability: String,
    pub state: String,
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
    pub state: ModuleHealthState,
    pub severity: HealthSeverity,
    pub summary: String,
    pub details: String,
    pub checks: Vec<PermissionHealthCheck>,
    pub checked_at: String,
}

pub fn sync_targets_for_event(
    event_type: &NormalizedGatewayEventType,
) -> &'static [GuildSyncTarget] {
    match event_type {
        NormalizedGatewayEventType::GuildCreate
        | NormalizedGatewayEventType::GuildUpdate
        | NormalizedGatewayEventType::GuildDelete => &[
            GuildSyncTarget::GuildMetadata,
            GuildSyncTarget::Roles,
            GuildSyncTarget::Channels,
            GuildSyncTarget::ScheduledEvents,
            GuildSyncTarget::Webhooks,
            GuildSyncTarget::PermissionAudit,
        ],
        NormalizedGatewayEventType::GuildRoleCreate
        | NormalizedGatewayEventType::GuildRoleUpdate
        | NormalizedGatewayEventType::GuildRoleDelete => &[GuildSyncTarget::Roles],
        NormalizedGatewayEventType::ChannelCreate
        | NormalizedGatewayEventType::ChannelUpdate
        | NormalizedGatewayEventType::ChannelDelete => &[GuildSyncTarget::Channels],
        NormalizedGatewayEventType::ScheduledEventCreate
        | NormalizedGatewayEventType::ScheduledEventUpdate
        | NormalizedGatewayEventType::ScheduledEventDelete => &[GuildSyncTarget::ScheduledEvents],
        NormalizedGatewayEventType::WebhooksUpdate => &[GuildSyncTarget::Webhooks],
        NormalizedGatewayEventType::Ready | NormalizedGatewayEventType::Unknown(_) => &[],
    }
}

/// Plan work only for a dispatch frame belonging to the caller's selected guild.
/// This checks scope and targets. It performs no sync or permission checks.
pub fn incremental_plan(guild_id: &str, event: &NormalizedGatewayEvent) -> Option<GuildSyncPlan> {
    // Skip unrelated traffic before inspecting the payload or allocating a plan.
    if event.source_op != 0
        || sync_targets_for_event(&event.event_type).is_empty()
        || !event.matches_guild(guild_id)
    {
        return None;
    }
    Some(build_plan(
        guild_id,
        &event.event_type,
        SyncMode::Incremental,
    ))
}

/// Map a trusted event kind to targets. Use [`incremental_plan`] for gateway
/// frames so the raw payload and the caller's guild are verified together.
pub fn build_plan(
    guild_id: impl Into<String>,
    event_type: &NormalizedGatewayEventType,
    sync_mode: SyncMode,
) -> GuildSyncPlan {
    let mut targets = sync_targets_for_event(event_type).to_vec();
    targets.sort_unstable();
    targets.dedup();

    GuildSyncPlan {
        guild_id: guild_id.into(),
        sync_mode,
        targets,
    }
}

pub fn required_capabilities(target: &GuildSyncTarget) -> &'static [Capability] {
    match target {
        GuildSyncTarget::GuildMetadata => &[],
        GuildSyncTarget::Roles => &[Capability::DiscordRolesManage],
        GuildSyncTarget::Channels => &[Capability::DiscordChannelsManage],
        GuildSyncTarget::ScheduledEvents => &[
            Capability::DiscordEventsCreate,
            Capability::DiscordEventsManage,
        ],
        GuildSyncTarget::Webhooks => &[Capability::DiscordWebhooksManage],
        GuildSyncTarget::PermissionAudit => &[Capability::DiscordModeration],
    }
}

pub fn module_health_report_summary(entry: &ModuleHealthEntry) -> String {
    format!(
        "{} · {} · {:?}",
        entry.state.as_str(),
        entry.severity.as_str(),
        entry.checks.len(),
    )
}

impl HealthSeverity {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Blocking => "blocking",
            Self::Critical => "critical",
        }
    }
}
