use crate::gateway::reconnect::ReconnectPolicy;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ShardCountSource {
    DiscordRecommended,
    Manual,
    Autoscale,
}

impl ShardCountSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::DiscordRecommended => "discord_recommended",
            Self::Manual => "manual",
            Self::Autoscale => "autoscale",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardSpec {
    pub shard_id: u32,
    pub shard_count: u32,
    pub owner_instance_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardPlan {
    pub shard_count: u32,
    pub source: ShardCountSource,
    pub planned_shards: Vec<ShardSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    pub shard_count: u32,
    pub shard_count_source: ShardCountSource,
    pub instance_id: String,
    pub reconnect: ReconnectPolicy,
}

impl GatewayConfig {
    pub fn for_development() -> Self {
        Self {
            shard_count: 1,
            shard_count_source: ShardCountSource::Manual,
            instance_id: "local-dev-instance".to_string(),
            reconnect: ReconnectPolicy::default(),
        }
    }

    /// Build the configured plan only when at least one shard can receive events.
    pub fn shard_plan(&self) -> Option<ShardPlan> {
        if self.shard_count == 0 {
            return None;
        }

        let planned_shards = (0..self.shard_count)
            .map(|shard_id| ShardSpec {
                shard_id,
                shard_count: self.shard_count,
                owner_instance_id: Some(self.instance_id.clone()),
            })
            .collect();

        Some(ShardPlan {
            shard_count: self.shard_count,
            source: self.shard_count_source.clone(),
            planned_shards,
        })
    }
}
