use tjarvis_discord::gateway::{
    build_plan,
    dispatch::{dispatch_with_noop, NoopDispatcher},
    event::{NormalizedGatewayEvent, RawGatewayEvent},
    reconnect::ReconnectPolicy,
    shard::{GuildShardRouting, ShardLifecycleState},
    GatewayConfig, SyncMode,
};

#[derive(Debug)]
pub struct BootstrapResult {
    pub shard_config: GatewayConfig,
    pub lifecycle: ShardLifecycleState,
    pub reconnect_policy: ReconnectPolicy,
    pub sample_dispatch_event: String,
    pub sample_sync_target: String,
}

impl BootstrapResult {
    pub fn summary(&self) -> String {
        format!(
            "gateway scaffold | shards={} source={} lifecycle={:?} reconnect_max_attempts={} sync_targets={}",
            self.shard_config.shard_count,
            self.shard_config.shard_count_source.as_str(),
            self.lifecycle,
            self.reconnect_policy.max_attempts,
            self.sample_sync_target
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

    let sync_raw = RawGatewayEvent::from_json_str(
        r#"{"op":0,"t":"GUILD_UPDATE","s":44,"d":{"id":"1111","name":"Test Guild"}}"#,
    )
    .expect("valid sync fixture");
    let sync_event = NormalizedGatewayEvent::from_raw(sync_raw).expect("normalize sync event");
    let sync_plan = build_plan(
        sync_event.guild_id.unwrap_or_else(|| "unknown".to_string()),
        &sync_event.event_type,
        SyncMode::Incremental,
    );
    let sample_sync_target = sync_plan
        .targets
        .iter()
        .map(|target| target.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    let _ = GuildShardRouting::new(shard_config.shard_count);

    BootstrapResult {
        shard_config,
        lifecycle,
        reconnect_policy,
        sample_dispatch_event,
        sample_sync_target,
    }
}
