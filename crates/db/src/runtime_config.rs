use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleSettingRow {
    pub guild_id: String,
    pub module_id: String,
    pub setting_key: String,
    pub setting_value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildModuleRow {
    pub guild_id: String,
    pub module_id: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntitlementRow {
    pub guild_id: String,
    pub module_id: String,
    pub entitlement_type: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FounderEntitlementRow {
    pub guild_id: String,
    pub user_id: String,
    pub entitlement_type: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FounderAccountRow {
    pub guild_id: String,
    pub user_id: String,
    pub discord_user_id: String,
    pub username: String,
    pub is_primary_owner: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildFounderAccessRow {
    pub guild_id: String,
    pub is_founder: bool,
    pub access_level: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeConfigVersionRow {
    pub runtime_config_id: String,
    pub guild_id: String,
    pub version: i64,
    pub compiled_config: String,
    pub config_hash: String,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeConfigInputs {
    pub guild_id: String,
    pub guild_modules: Vec<GuildModuleRow>,
    pub module_settings: Vec<ModuleSettingRow>,
    pub entitlements: Vec<EntitlementRow>,
    pub current_runtime_config_version: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishPlan {
    pub guild_id: String,
    pub runtime_config_id: String,
    pub version: i64,
    pub module_count: usize,
    pub compiled_config: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishResult {
    pub runtime_config_id: String,
    pub guild_id: String,
    pub version: i64,
    pub published: bool,
}

#[derive(Debug)]
pub enum RuntimeConfigInputError {
    MissingGuildId,
    NotFound,
    UnknownProfile,
    Internal(String),
}

impl std::fmt::Display for RuntimeConfigInputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingGuildId => write!(f, "missing guild id"),
            Self::NotFound => write!(f, "inputs not found"),
            Self::UnknownProfile => write!(f, "unknown profile"),
            Self::Internal(err) => write!(f, "{}", err),
        }
    }
}

#[derive(Debug)]
pub enum RuntimeConfigPublishError {
    NoChange,
    ValidationError(String),
    Internal(String),
}

impl std::fmt::Display for RuntimeConfigPublishError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoChange => write!(f, "no config change"),
            Self::ValidationError(err) => write!(f, "{}", err),
            Self::Internal(err) => write!(f, "{}", err),
        }
    }
}

pub trait RuntimeConfigInputRepository {
    fn load_inputs(&self, guild_id: &str) -> Result<RuntimeConfigInputs, RuntimeConfigInputError>;
}

pub trait RuntimeConfigPublishRepository {
    fn publish(&self, plan: &PublishPlan) -> Result<PublishResult, RuntimeConfigPublishError>;

    fn publish_invalidation_marker(&self) {
        // Intentionally interface-only for now.
    }
}

pub trait FounderAccessRepository {
    fn load_founder_accounts(
        &self,
        guild_id: &str,
    ) -> Result<Vec<FounderAccountRow>, RuntimeConfigInputError>;

    fn load_guild_founder_access(
        &self,
        guild_id: &str,
    ) -> Result<GuildFounderAccessRow, RuntimeConfigInputError>;

    fn load_guild_founder_entitlements(
        &self,
        guild_id: &str,
    ) -> Result<Vec<FounderEntitlementRow>, RuntimeConfigInputError>;
}
