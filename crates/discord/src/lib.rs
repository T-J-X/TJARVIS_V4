pub const PACKAGE_NAME: &str = "discord";

pub mod gateway;

pub use gateway::{
    CapabilityProfile, DispatchContext, DispatchResult, GatewayConfig, NoopDispatcher,
    NormalizedGatewayEvent, NormalizedGatewayEventType, ReconnectPolicy, ReconnectPolicyDecision,
    ReconnectTrigger, ShardLifecycleState, ShardPlan, ShardSpec,
};

pub mod prelude {
    pub use crate::gateway::{
        CapabilityProfile, DispatchContext, DispatchResult, GatewayConfig, NoopDispatcher,
        NormalizedGatewayEvent, NormalizedGatewayEventType, ReconnectPolicy,
        ReconnectPolicyDecision, ReconnectTrigger, ShardLifecycleState, ShardPlan, ShardSpec,
    };
}
