use tjarvis_discord::gateway::{
    dispatch::{dispatch_with_noop, NoopDispatcher},
    event::NormalizedGatewayEvent,
    reconnect::ReconnectPolicy,
    shard::{GuildShardRouting, ShardLifecycleState},
    GatewayConfig,
};

#[derive(Debug)]
pub struct BootstrapResult {
    pub shard_config: GatewayConfig,
    pub lifecycle: ShardLifecycleState,
    pub reconnect_policy: ReconnectPolicy,
    pub sample_dispatch_event: String,
}

impl BootstrapResult {
    pub fn summary(&self) -> String {
        format!(
            "gateway scaffold | shards={} source={} lifecycle={:?} reconnect_max_attempts={}",
            self.shard_config.shard_count,
            self.shard_config.shard_count_source.as_str(),
            self.lifecycle,
            self.reconnect_policy.max_attempts
        )
    }
}

pub fn bootstrap_gateway() -> BootstrapResult {
    let shard_config = GatewayConfig::for_development();
    let lifecycle = ShardLifecycleState::Idle;
    let reconnect_policy = ReconnectPolicy::default();

    let dispatcher = NoopDispatcher;
    let event = NormalizedGatewayEvent::sample_ready();
    let dispatch = dispatch_with_noop(
        &dispatcher,
        &event,
        &tjarvis_discord::gateway::dispatch::DispatchContext {
            shard_id: Some(0),
            event_sequence: Some(42),
            guild_id: None,
            capabilities: Vec::new(),
        },
    );

    let sample_dispatch_event = format!("{:?}", dispatch);

    let _ = GuildShardRouting::new(shard_config.shard_count);

    BootstrapResult {
        shard_config,
        lifecycle,
        reconnect_policy,
        sample_dispatch_event,
    }
}
