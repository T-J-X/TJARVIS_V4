use crate::gateway::shard::ShardId;
use serde::{Deserialize, Serialize};
use serde_json::Value;

mod payload;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawGatewayEvent {
    pub op: i32,
    #[serde(rename = "t")]
    pub event_type: Option<String>,
    #[serde(rename = "s")]
    pub sequence: Option<u64>,
    #[serde(deserialize_with = "payload::deserialize")]
    pub d: Value,
    #[serde(default)]
    pub shard: Option<[u32; 2]>,
}

impl RawGatewayEvent {
    /// Decode the original frame before converting to a JSON value. A
    /// pre-parsed object may already have lost repeated payload identifiers.
    pub fn from_json_str(input: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(input)
    }

    fn source_shard(
        &self,
        kind: &NormalizedGatewayEventType,
    ) -> Result<Option<ShardId>, &'static str> {
        let mut pair = self.shard;
        if matches!(kind, NormalizedGatewayEventType::Ready) {
            if let Some(value) = self.d.get("shard") {
                let ready =
                    <[u32; 2]>::deserialize(value).map_err(|_| "invalid READY shard pair")?;
                if pair.is_some_and(|envelope| envelope != ready) {
                    return Err("conflicting gateway shard pairs");
                }
                pair = Some(ready);
            }
        }

        match pair {
            Some([id, count]) if id >= count => Err("invalid gateway shard range"),
            Some([id, _]) => Ok(Some(id)),
            None => Ok(None),
        }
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
    ScheduledEventDelete,
    WebhooksUpdate,
    Unknown(String),
}

impl NormalizedGatewayEventType {
    pub fn from_raw(event_type: Option<&str>) -> Self {
        let name = event_type.unwrap_or("none");
        Self::known(name).unwrap_or_else(|| Self::Unknown(name.to_owned()))
    }

    // Keep the public Unknown variant from shadowing a recognized dispatch kind.
    pub(super) fn known(name: &str) -> Option<Self> {
        Some(match name {
            "READY" => Self::Ready,
            "GUILD_CREATE" => Self::GuildCreate,
            "GUILD_UPDATE" => Self::GuildUpdate,
            "GUILD_DELETE" => Self::GuildDelete,
            "GUILD_ROLE_CREATE" => Self::GuildRoleCreate,
            "GUILD_ROLE_UPDATE" => Self::GuildRoleUpdate,
            "GUILD_ROLE_DELETE" => Self::GuildRoleDelete,
            "CHANNEL_CREATE" => Self::ChannelCreate,
            "CHANNEL_UPDATE" => Self::ChannelUpdate,
            "CHANNEL_DELETE" => Self::ChannelDelete,
            "GUILD_SCHEDULED_EVENT_CREATE" => Self::ScheduledEventCreate,
            "GUILD_SCHEDULED_EVENT_UPDATE" => Self::ScheduledEventUpdate,
            "GUILD_SCHEDULED_EVENT_DELETE" => Self::ScheduledEventDelete,
            "WEBHOOKS_UPDATE" => Self::WebhooksUpdate,
            _ => return None,
        })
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
            Self::ScheduledEventDelete => "GUILD_SCHEDULED_EVENT_DELETE",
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

pub(super) fn valid_key(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

impl NormalizedGatewayEvent {
    pub fn from_raw(raw: RawGatewayEvent) -> Result<Self, String> {
        let event_type = NormalizedGatewayEventType::from_raw(raw.event_type.as_deref());
        let guild_id = extract_guild_id(&event_type, &raw.d);
        let dedupe_key = build_dedupe_key(&event_type, raw.sequence, guild_id.as_deref());

        Ok(Self {
            source_shard: raw.source_shard(&event_type)?,
            source_op: raw.op,
            event_type,
            sequence: raw.sequence,
            guild_id,
            dedupe_key,
            payload: raw.d,
        })
    }

    /// Check the caller's expected guild against both the normalized scope
    /// and the original payload before dispatch or incremental sync.
    pub(super) fn matches_guild(&self, guild: &str) -> bool {
        use NormalizedGatewayEventType as Kind;

        if guild == "*" || !valid_key(guild) || self.guild_id.as_deref() != Some(guild) {
            return false;
        }

        // A normalized event can also be constructed directly. Recheck the payload
        // without treating a channel, message or role ID as a tenant identifier.
        let guild_id = self.payload.get("guild_id");
        match &self.event_type {
            Kind::Ready => false,
            Kind::GuildCreate | Kind::GuildUpdate | Kind::GuildDelete => {
                let id = self.payload.get("id");
                (id.is_some() || guild_id.is_some())
                    && [id, guild_id]
                        .into_iter()
                        .flatten()
                        .all(|value| value.as_str() == Some(guild))
            }
            Kind::Unknown(name)
                if name == "none" || !valid_key(name) || Kind::known(name).is_some() =>
            {
                false
            }
            _ => guild_id.and_then(serde_json::Value::as_str) == Some(guild),
        }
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
        // READY describes a session even when it lists only one guild.
        NormalizedGatewayEventType::Ready => None,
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
        | NormalizedGatewayEventType::ScheduledEventDelete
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
    format!("{}:{guild_part}:{sequence_part}", event_type.as_str())
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::{NormalizedGatewayEvent, NormalizedGatewayEventType as EventType, RawGatewayEvent};

    fn normalize(input: Value) -> NormalizedGatewayEvent {
        let raw = RawGatewayEvent::from_json_str(&input.to_string()).unwrap();
        NormalizedGatewayEvent::from_raw(raw).unwrap()
    }

    #[test]
    fn ready_never_selects_a_single_guild() {
        for payload in [
            json!({}),
            json!({"guilds": []}),
            json!({"guilds": [{"id": "a"}]}),
            json!({"guilds": [{"id": "a"}, {"id": "b"}]}),
            json!({"guilds": null, "guild_id": "a", "id": "b"}),
        ] {
            let event = normalize(json!({"op": 0, "t": "READY", "s": 42, "d": payload}));
            assert_eq!(event.event_type, EventType::Ready);
            assert_eq!(event.guild_id, None);
            assert_eq!(event.dedupe_key, "READY:noguild:42");
            assert_eq!(event.payload, payload);
        }
    }

    #[test]
    fn shard_id_and_count_do_not_change_a_guild_event_key() {
        for shard in [[0, 2], [3, 8]] {
            let event = normalize(json!({
                "op": 0, "t": "GUILD_UPDATE", "s": 17, "shard": shard,
                "d": {"id": "primary", "guild_id": "fallback"}
            }));
            assert_eq!(event.source_shard, Some(shard[0]));
            assert_eq!(event.event_type, EventType::GuildUpdate);
            assert_eq!(event.guild_id.as_deref(), Some("primary"));
            assert_eq!(event.dedupe_key, "GUILD_UPDATE:primary:17");
        }
    }

    #[test]
    fn absent_sequence_uses_zero_only_in_the_key() {
        let mut input = json!({
            "op": 0, "t": "CHANNEL_UPDATE", "d": {"id": "channel", "guild_id": "a"}
        });
        let event = normalize(input.clone());
        assert_eq!(event.source_shard, None);
        assert_eq!(event.sequence, None);
        assert_eq!(event.guild_id.as_deref(), Some("a"));
        assert_eq!(event.dedupe_key, "CHANNEL_UPDATE:a:0");

        input["s"] = json!(0);
        let zero = normalize(input);
        assert_eq!(zero.sequence, Some(0));
        assert_eq!(zero.dedupe_key, event.dedupe_key);
    }

    #[test]
    fn unknown_event_preserves_its_name_and_uses_only_explicit_guild_scope() {
        for (payload, guild, key) in [
            (json!({"id": "other"}), None, "GUILD_TEST:noguild:9"),
            (json!({"guild_id": "a"}), Some("a"), "GUILD_TEST:a:9"),
        ] {
            let event = normalize(json!({"op": 0, "t": "GUILD_TEST", "s": 9, "d": payload}));
            assert_eq!(event.event_type, EventType::Unknown("GUILD_TEST".into()));
            assert_eq!(event.guild_id.as_deref(), guild);
            assert_eq!(event.dedupe_key, key);
        }
    }

    #[test]
    fn malformed_shard_pair_is_rejected_before_normalization() {
        let input = r#"{"op":0,"t":"READY","shard":[1],"d":{}}"#;
        assert!(RawGatewayEvent::from_json_str(input).is_err());
    }
}
