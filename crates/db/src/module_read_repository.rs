use std::sync::Arc;

use async_trait::async_trait;
use tokio_postgres::{Client, Error as PostgresError};

use crate::{GuildModuleRow, ModuleRepository, ModuleRow, ModuleSettingRow, RepositoryError};

pub struct PostgresModuleReadRepository {
    client: Arc<Client>,
}

impl PostgresModuleReadRepository {
    pub fn new(client: Arc<Client>) -> Self {
        Self { client }
    }
}

#[async_trait]
impl ModuleRepository for PostgresModuleReadRepository {
    async fn get_guild_modules(
        &self,
        guild_id: &str,
    ) -> Result<Vec<GuildModuleRow>, RepositoryError> {
        if guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }

        let rows = self
            .client
            .query(
                "SELECT guild_id, module_id, enabled FROM guild_modules WHERE guild_id = $1 ORDER BY module_id",
                &[&guild_id],
            )
            .await
            .map_err(map_db_error)?;

        rows.into_iter()
            .map(map_guild_module_row)
            .collect::<Result<Vec<_>, _>>()
    }

    async fn get_module_settings(
        &self,
        guild_id: &str,
    ) -> Result<Vec<ModuleSettingRow>, RepositoryError> {
        if guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }

        let rows = self
            .client
            .query(
                "SELECT ms.guild_id, ms.module_id, kv.key AS setting_key, kv.value AS setting_value
                 FROM module_settings ms
                 CROSS JOIN LATERAL (
                    SELECT key, value
                    FROM jsonb_each_text(
                        CASE
                            WHEN ms.settings IS NULL THEN '{}'::jsonb
                            WHEN jsonb_typeof(ms.settings) = 'object' THEN ms.settings
                            ELSE '{}'::jsonb
                        END
                    )
                 ) AS kv(key, value)
                 WHERE ms.guild_id = $1
                 ORDER BY ms.module_id, kv.key",
                &[&guild_id],
            )
            .await
            .map_err(map_db_error)?;

        rows.into_iter()
            .map(map_module_setting_row)
            .collect::<Result<Vec<_>, _>>()
    }

    async fn get_module_state(
        &self,
        guild_id: &str,
        module_id: &str,
    ) -> Result<ModuleRow, RepositoryError> {
        if guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        if module_id.trim().is_empty() {
            return Err(RepositoryError::MissingModuleId);
        }

        let row = self
            .client
            .query_opt(
                "SELECT guild_id, module_id, enabled FROM guild_modules WHERE guild_id = $1 AND module_id = $2",
                &[&guild_id, &module_id],
            )
            .await
            .map_err(map_db_error)?;

        match row {
            Some(row) => map_module_state_row(row),
            None => Err(RepositoryError::NotFound {
                resource: "module state",
            }),
        }
    }

    async fn set_module_state(
        &self,
        guild_id: &str,
        module_id: &str,
        state: &str,
    ) -> Result<ModuleRow, RepositoryError> {
        if guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        if module_id.trim().is_empty() {
            return Err(RepositoryError::MissingModuleId);
        }
        if state.trim().is_empty() {
            return Err(RepositoryError::InvalidInput {
                field: "module_state",
            });
        }

        Err(RepositoryError::ConstraintViolation)
    }
}

fn map_db_error(err: PostgresError) -> RepositoryError {
    let _ = err;
    RepositoryError::DbUnavailable
}

fn map_module_state_row(row: tokio_postgres::Row) -> Result<ModuleRow, RepositoryError> {
    let guild_id: String = row
        .try_get("guild_id")
        .map_err(|_| RepositoryError::Internal)?;
    let module_id: String = row
        .try_get("module_id")
        .map_err(|_| RepositoryError::Internal)?;
    let enabled: bool = row
        .try_get("enabled")
        .map_err(|_| RepositoryError::Internal)?;

    Ok(ModuleRow {
        guild_id,
        module_id,
        state: if enabled { "live" } else { "disabled" }.to_string(),
        enabled,
    })
}

fn map_guild_module_row(row: tokio_postgres::Row) -> Result<GuildModuleRow, RepositoryError> {
    let guild_id: String = row
        .try_get("guild_id")
        .map_err(|_| RepositoryError::Internal)?;
    let module_id: String = row
        .try_get("module_id")
        .map_err(|_| RepositoryError::Internal)?;
    let enabled: bool = row
        .try_get("enabled")
        .map_err(|_| RepositoryError::Internal)?;

    Ok(GuildModuleRow {
        guild_id,
        module_id,
        state: if enabled { "live" } else { "disabled" }.to_string(),
    })
}

fn map_module_setting_row(row: tokio_postgres::Row) -> Result<ModuleSettingRow, RepositoryError> {
    let guild_id: String = row
        .try_get("guild_id")
        .map_err(|_| RepositoryError::Internal)?;
    let module_id: String = row
        .try_get("module_id")
        .map_err(|_| RepositoryError::Internal)?;
    let setting_key: String = row
        .try_get("setting_key")
        .map_err(|_| RepositoryError::Internal)?;
    let setting_value: String = row
        .try_get("setting_value")
        .map_err(|_| RepositoryError::Internal)?;

    Ok(ModuleSettingRow {
        guild_id,
        module_id,
        setting_key,
        setting_value,
    })
}
