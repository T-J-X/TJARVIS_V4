use serde::{Deserialize, Serialize};

use crate::rows::{
    AuditLogRow, GuildRow, ModuleRow, NewAuditLogRow, RuntimeConfigRow, SetupStateRow,
};
use crate::runtime_config::{
    EntitlementRow, GuildModuleRow, ModuleSettingRow, RuntimeConfigInputs, RuntimeConfigVersionRow,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepositoryError {
    MissingGuildId,
    MissingModuleId,
    NotFound { resource: &'static str },
    InvalidInput { field: &'static str },
    ConstraintViolation,
    DbUnavailable,
    Internal,
}

impl std::fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingGuildId => write!(f, "missing guild id"),
            Self::MissingModuleId => write!(f, "missing module id"),
            Self::NotFound { resource } => write!(f, "{resource} not found"),
            Self::InvalidInput { field } => write!(f, "invalid input for {field}"),
            Self::ConstraintViolation => write!(f, "constraint would be violated"),
            Self::DbUnavailable => write!(f, "database unavailable"),
            Self::Internal => write!(f, "internal repository error"),
        }
    }
}

impl std::error::Error for RepositoryError {}

pub trait GuildRepository {
    fn get_guild(&self, guild_id: &str) -> Result<GuildRow, RepositoryError>;
    fn list_guilds(&self) -> Result<Vec<GuildRow>, RepositoryError>;
}

pub trait ModuleRepository {
    fn get_guild_modules(&self, guild_id: &str) -> Result<Vec<GuildModuleRow>, RepositoryError>;
    fn get_module_settings(&self, guild_id: &str)
        -> Result<Vec<ModuleSettingRow>, RepositoryError>;
    fn get_module_state(
        &self,
        guild_id: &str,
        module_id: &str,
    ) -> Result<ModuleRow, RepositoryError>;
    fn set_module_state(
        &self,
        guild_id: &str,
        module_id: &str,
        state: &str,
    ) -> Result<ModuleRow, RepositoryError>;
}

pub trait RuntimeConfigRepository {
    fn get_runtime_inputs(&self, guild_id: &str) -> Result<RuntimeConfigInputs, RepositoryError>;
    fn get_runtime_config(&self, guild_id: &str) -> Result<RuntimeConfigRow, RepositoryError>;
    fn save_runtime_config(
        &self,
        row: &RuntimeConfigVersionRow,
    ) -> Result<RuntimeConfigVersionRow, RepositoryError>;
    fn get_runtime_config_by_id(
        &self,
        runtime_config_id: &str,
    ) -> Result<RuntimeConfigRow, RepositoryError>;
}

pub trait EntitlementRepository {
    fn get_entitlements(&self, guild_id: &str) -> Result<Vec<EntitlementRow>, RepositoryError>;
}

pub trait AuditLogRepository {
    fn append_audit_log(&self, row: &NewAuditLogRow) -> Result<AuditLogRow, RepositoryError>;
    fn list_audit_log(&self, guild_id: &str) -> Result<Vec<AuditLogRow>, RepositoryError>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupReadiness {
    pub guild_id: String,
    pub placeholder: bool,
}

pub trait SetupRepository {
    fn get_setup_state(&self, guild_id: &str) -> Result<SetupStateRow, RepositoryError>;
    fn set_setup_state(&self, state: &SetupStateRow) -> Result<SetupStateRow, RepositoryError>;
    fn get_setup_readiness(&self, guild_id: &str) -> Result<SetupReadiness, RepositoryError>;
}
