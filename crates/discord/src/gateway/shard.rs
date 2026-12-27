use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

pub type ShardId = u32;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ShardLifecycleState {
    Idle,
    Starting,
    Ready,
    Resuming,
    Reconnecting,
    Dead,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardState {
    pub shard_id: ShardId,
    pub shard_count: u32,
    pub status: ShardLifecycleState,
    pub session_id: Option<String>,
    pub resume_gateway_url: Option<String>,
    pub last_sequence: Option<u64>,
    pub last_heartbeat_ack_at_ms: Option<u64>,
    pub last_event_at_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy)]
pub struct GuildShardRouting {
    shard_count: NonZeroU32,
}

impl GuildShardRouting {
    /// A zero count has no valid destination for any guild.
    pub fn new(shard_count: u32) -> Option<Self> {
        Some(Self {
            shard_count: NonZeroU32::new(shard_count)?,
        })
    }

    pub fn guild_to_shard(&self, guild_id: u64) -> ShardId {
        ((guild_id >> 22) % u64::from(self.shard_count.get())) as ShardId
    }
}
