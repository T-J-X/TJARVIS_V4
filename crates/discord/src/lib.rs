pub const PACKAGE_NAME: &str = "discord";

pub mod gateway;

pub use gateway::{
    build_plan, incremental_plan, module_health_report_summary, required_capabilities,
    CapabilityProfile, DispatchContext, DispatchResult, GatewayConfig, GuildSyncPlan,
    GuildSyncTarget, HealthSeverity, ModuleHealthEntry, ModuleHealthState, NoopDispatcher,
    NormalizedGatewayEvent, NormalizedGatewayEventType, PermissionHealthCheck, ReconnectPolicy,
    ReconnectPolicyDecision, ReconnectTrigger, ShardLifecycleState, ShardPlan, ShardSpec, SyncMode,
    SyncState,
};

pub mod prelude {
    pub use crate::gateway::{
        build_plan, incremental_plan, module_health_report_summary, required_capabilities,
        CapabilityProfile, DispatchContext, DispatchResult, GatewayConfig, GuildSyncPlan,
        GuildSyncTarget, HealthSeverity, ModuleHealthEntry, ModuleHealthState, NoopDispatcher,
        NormalizedGatewayEvent, NormalizedGatewayEventType, PermissionHealthCheck, ReconnectPolicy,
        ReconnectPolicyDecision, ReconnectTrigger, ShardLifecycleState, ShardPlan, ShardSpec,
        SyncMode, SyncState,
    };
}
