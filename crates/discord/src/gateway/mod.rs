pub mod capability;
pub mod config;
pub mod dispatch;
pub mod event;
pub mod reconnect;
pub mod shard;
pub mod sync;

pub use crate::gateway::capability::{Capability, CapabilityProfile};
pub use crate::gateway::config::{GatewayConfig, ShardCountSource, ShardPlan, ShardSpec};
pub use crate::gateway::dispatch::{
    dispatch_with_noop, DispatchContext, DispatchResult, Dispatcher, NoopDispatcher,
};
pub use crate::gateway::event::{NormalizedGatewayEvent, NormalizedGatewayEventType};
pub use crate::gateway::reconnect::{ReconnectPolicy, ReconnectPolicyDecision, ReconnectTrigger};
pub use crate::gateway::shard::{GuildShardRouting, ShardLifecycleState, ShardState};
pub use crate::gateway::sync::{
    build_plan, incremental_plan, module_health_report_summary, required_capabilities,
    GuildSyncPlan, GuildSyncTarget, HealthSeverity, ModuleHealthEntry, ModuleHealthState,
    PermissionHealthCheck, SyncMode, SyncState,
};
