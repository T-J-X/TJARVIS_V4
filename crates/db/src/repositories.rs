use async_trait::async_trait;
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

#[async_trait]
pub trait GuildRepository {
    async fn get_guild(&self, guild_id: &str) -> Result<GuildRow, RepositoryError>;
    async fn list_guilds(&self) -> Result<Vec<GuildRow>, RepositoryError>;
}

#[async_trait]
pub trait ModuleRepository {
    async fn get_guild_modules(
        &self,
        guild_id: &str,
    ) -> Result<Vec<GuildModuleRow>, RepositoryError>;
    async fn get_module_settings(
        &self,
        guild_id: &str,
    ) -> Result<Vec<ModuleSettingRow>, RepositoryError>;
    async fn get_module_state(
        &self,
        guild_id: &str,
        module_id: &str,
    ) -> Result<ModuleRow, RepositoryError>;
    async fn set_module_state(
        &self,
        guild_id: &str,
        module_id: &str,
        state: &str,
    ) -> Result<ModuleRow, RepositoryError>;
}

#[async_trait]
pub trait RuntimeConfigRepository {
    async fn get_runtime_inputs(
        &self,
        guild_id: &str,
    ) -> Result<RuntimeConfigInputs, RepositoryError>;
    async fn get_runtime_config(&self, guild_id: &str)
        -> Result<RuntimeConfigRow, RepositoryError>;
    async fn save_runtime_config(
        &self,
        row: &RuntimeConfigVersionRow,
    ) -> Result<RuntimeConfigVersionRow, RepositoryError>;
    async fn get_runtime_config_by_id(
        &self,
        runtime_config_id: &str,
    ) -> Result<RuntimeConfigRow, RepositoryError>;
}

#[async_trait]
pub trait EntitlementRepository {
    async fn get_entitlements(
        &self,
        guild_id: &str,
    ) -> Result<Vec<EntitlementRow>, RepositoryError>;
}

#[async_trait]
pub trait AuditLogRepository {
    async fn append_audit_log(&self, row: &NewAuditLogRow) -> Result<AuditLogRow, RepositoryError>;
    async fn list_audit_log(&self, guild_id: &str) -> Result<Vec<AuditLogRow>, RepositoryError>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupReadiness {
    pub guild_id: String,
    pub placeholder: bool,
}

#[async_trait]
pub trait SetupRepository {
    async fn get_setup_state(&self, guild_id: &str) -> Result<SetupStateRow, RepositoryError>;
    async fn set_setup_state(
        &self,
        state: &SetupStateRow,
    ) -> Result<SetupStateRow, RepositoryError>;
    async fn get_setup_readiness(&self, guild_id: &str) -> Result<SetupReadiness, RepositoryError>;
}
