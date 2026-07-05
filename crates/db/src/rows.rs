use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildRow {
    pub guild_id: String,
    pub guild_name: Option<String>,
    pub owner_user_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleRow {
    pub guild_id: String,
    pub module_id: String,
    pub state: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditLogRow {
    pub record_id: String,
    pub guild_id: String,
    pub actor_user_id: String,
    pub action: String,
    pub target: Option<String>,
    pub details: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewAuditLogRow {
    pub guild_id: String,
    pub actor_user_id: String,
    pub action: String,
    pub target: Option<String>,
    pub details: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeConfigRow {
    pub runtime_config_id: String,
    pub guild_id: String,
    pub version: i64,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupStateRow {
    pub guild_id: String,
    pub first_run: bool,
    pub state: String,
    pub last_ready_step: Option<String>,
    pub observed_at: Option<String>,
}
