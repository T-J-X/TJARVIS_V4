use crate::gateway::shard::ShardId;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawGatewayEvent {
    pub op: i32,
    #[serde(rename = "t")]
    pub event_type: Option<String>,
    #[serde(rename = "s")]
    pub sequence: Option<u64>,
    pub d: Value,
    #[serde(default)]
    pub shard: Option<[u32; 2]>,
}

impl RawGatewayEvent {
    pub fn from_json_str(input: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(input)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum NormalizedGatewayEventType {
    Ready,
    GuildCreate,
    GuildUpdate,
    GuildDelete,
    GuildRoleCreate,
    GuildRoleUpdate,
    GuildRoleDelete,
    ChannelCreate,
    ChannelUpdate,
    ChannelDelete,
    ScheduledEventCreate,
    ScheduledEventUpdate,
    WebhooksUpdate,
    Unknown(String),
}

impl NormalizedGatewayEventType {
    pub fn from_raw(event_type: Option<&str>) -> Self {
        match event_type {
            Some("READY") => Self::Ready,
            Some("GUILD_CREATE") => Self::GuildCreate,
            Some("GUILD_UPDATE") => Self::GuildUpdate,
            Some("GUILD_DELETE") => Self::GuildDelete,
            Some("GUILD_ROLE_CREATE") => Self::GuildRoleCreate,
            Some("GUILD_ROLE_UPDATE") => Self::GuildRoleUpdate,
            Some("GUILD_ROLE_DELETE") => Self::GuildRoleDelete,
            Some("CHANNEL_CREATE") => Self::ChannelCreate,
            Some("CHANNEL_UPDATE") => Self::ChannelUpdate,
            Some("CHANNEL_DELETE") => Self::ChannelDelete,
            Some("GUILD_SCHEDULED_EVENT_CREATE") => Self::ScheduledEventCreate,
            Some("GUILD_SCHEDULED_EVENT_UPDATE") => Self::ScheduledEventUpdate,
            Some("WEBHOOKS_UPDATE") => Self::WebhooksUpdate,
            Some(other) => Self::Unknown(other.to_string()),
            None => Self::Unknown("none".to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Ready => "READY",
            Self::GuildCreate => "GUILD_CREATE",
            Self::GuildUpdate => "GUILD_UPDATE",
            Self::GuildDelete => "GUILD_DELETE",
            Self::GuildRoleCreate => "GUILD_ROLE_CREATE",
            Self::GuildRoleUpdate => "GUILD_ROLE_UPDATE",
            Self::GuildRoleDelete => "GUILD_ROLE_DELETE",
            Self::ChannelCreate => "CHANNEL_CREATE",
            Self::ChannelUpdate => "CHANNEL_UPDATE",
            Self::ChannelDelete => "CHANNEL_DELETE",
            Self::ScheduledEventCreate => "GUILD_SCHEDULED_EVENT_CREATE",
            Self::ScheduledEventUpdate => "GUILD_SCHEDULED_EVENT_UPDATE",
            Self::WebhooksUpdate => "WEBHOOKS_UPDATE",
            Self::Unknown(other) => other,
        }
    }
}

#[derive(Debug, Clone)]
pub struct NormalizedGatewayEvent {
    pub source_shard: Option<ShardId>,
    pub source_op: i32,
    pub event_type: NormalizedGatewayEventType,
    pub sequence: Option<u64>,
    pub guild_id: Option<String>,
    pub dedupe_key: String,
    pub payload: Value,
}

impl NormalizedGatewayEvent {
    pub fn from_raw(raw: RawGatewayEvent) -> Result<Self, String> {
        let event_type = NormalizedGatewayEventType::from_raw(raw.event_type.as_deref());
        let guild_id = extract_guild_id(&event_type, &raw.d);
        let dedupe_key = build_dedupe_key(&event_type, raw.sequence, guild_id.as_deref());

        Ok(Self {
            source_shard: raw.shard.and_then(|shard_ids| shard_ids.get(0).copied()),
            source_op: raw.op,
            event_type,
            sequence: raw.sequence,
            guild_id,
            dedupe_key,
            payload: raw.d,
        })
    }

    pub fn sample_ready() -> Self {
        Self {
            source_shard: Some(0),
            source_op: 10,
            event_type: NormalizedGatewayEventType::Ready,
            sequence: Some(42),
            guild_id: None,
            dedupe_key: "ready:42".to_string(),
            payload: serde_json::json!({
                "guilds": [
                    {"id": "1111", "unavailable": false},
                    {"id": "2222", "unavailable": false},
                ]
            }),
        }
    }
}

fn extract_guild_id(event_type: &NormalizedGatewayEventType, payload: &Value) -> Option<String> {
    match event_type {
        NormalizedGatewayEventType::Ready => payload
            .get("guilds")
            .and_then(|guilds| guilds.as_array())
            .and_then(|_| None),
        NormalizedGatewayEventType::GuildCreate | NormalizedGatewayEventType::GuildUpdate => {
            payload
                .get("id")
                .or_else(|| payload.get("guild_id"))
                .and_then(|id| id.as_str())
                .map(ToString::to_string)
        }
        NormalizedGatewayEventType::GuildRoleCreate
        | NormalizedGatewayEventType::GuildRoleUpdate
        | NormalizedGatewayEventType::GuildRoleDelete
        | NormalizedGatewayEventType::ChannelCreate
        | NormalizedGatewayEventType::ChannelUpdate
        | NormalizedGatewayEventType::ChannelDelete
        | NormalizedGatewayEventType::ScheduledEventCreate
        | NormalizedGatewayEventType::ScheduledEventUpdate
        | NormalizedGatewayEventType::WebhooksUpdate => payload
            .get("guild_id")
            .and_then(|id| id.as_str())
            .map(ToString::to_string),
        NormalizedGatewayEventType::GuildDelete => payload
            .get("id")
            .and_then(|id| id.as_str())
            .map(ToString::to_string)
            .or_else(|| {
                payload
                    .get("guild_id")
                    .and_then(|id| id.as_str())
                    .map(ToString::to_string)
            }),
        NormalizedGatewayEventType::Unknown(_) => payload
            .get("guild_id")
            .and_then(|id| id.as_str())
            .map(ToString::to_string),
    }
}

fn build_dedupe_key(
    event_type: &NormalizedGatewayEventType,
    sequence: Option<u64>,
    guild_id: Option<&str>,
) -> String {
    let sequence_part = sequence.unwrap_or(0);
    let guild_part = guild_id.unwrap_or("noguild");
    format!(
        "{}:{}",
        event_type.as_str(),
        format!("{guild_part}:{sequence_part}")
    )
}
