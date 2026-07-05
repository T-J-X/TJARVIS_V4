use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum Capability {
    DiscordEventsCreate,
    DiscordMessagesSend,
    DiscordMessagesManage,
    DiscordModeration,
    Custom(String),
}

impl Capability {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DiscordEventsCreate => "discord.events.create",
            Self::DiscordMessagesSend => "discord.messages.send",
            Self::DiscordMessagesManage => "discord.messages.manage",
            Self::DiscordModeration => "discord.moderation",
            Self::Custom(value) => value.as_str(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CapabilityProfile {
    pub module_id: String,
    pub feature_key: String,
    pub required_capability: Capability,
    pub required: bool,
    pub fallback_without_intent: Option<String>,
}
