use std::sync::Arc;

use async_trait::async_trait;
use tokio_postgres::{Client, Error as PostgresError};

use crate::{
    EntitlementRow, GuildModuleRow, ModuleSettingRow, RepositoryError, RuntimeConfigInputs,
    RuntimeConfigRepository, RuntimeConfigRow, RuntimeConfigVersionRow,
};

const RUNTIME_INPUTS_SQL: &str = r#"SELECT 1 AS row_kind, guild_id, module_id, enabled,
       NULL::text AS setting_key, NULL::text AS setting_value,
       NULL::text AS entitlement_type, NULL::text AS state, NULL::bigint AS version
FROM guild_modules
WHERE guild_id = $1
UNION ALL
SELECT 2, ms.guild_id, ms.module_id, NULL::boolean, kv.key, kv.value,
       NULL::text, NULL::text, NULL::bigint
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
UNION ALL
SELECT 3, guild_id, module_id, NULL::boolean, NULL::text, NULL::text,
       entitlement_type, state, NULL::bigint
FROM (
    -- Removing one contradictory row could turn a denied pair into a grant.
    -- Withhold every allowing row for this module if any is outside its dates.
    SELECT guild_id, module_id, entitlement_type, state,
           bool_or(
               state IN ('active', 'trial') AND (
                   (starts_at IS NOT NULL AND starts_at > statement_timestamp())
                   OR (expires_at IS NOT NULL AND expires_at < statement_timestamp())
               )
           ) OVER (PARTITION BY guild_id, module_id) AS outside_window
    FROM entitlements
    WHERE guild_id = $1
) AS scoped
WHERE state NOT IN ('active', 'trial') OR NOT outside_window
UNION ALL
SELECT 4, latest.guild_id, NULL::text, NULL::boolean, NULL::text, NULL::text,
       NULL::text, NULL::text, latest.version
FROM (
    SELECT guild_id, version FROM runtime_config_versions
    WHERE guild_id = $1 ORDER BY version DESC LIMIT 1
) AS latest
ORDER BY row_kind, module_id, setting_key, entitlement_type"#;

pub struct PostgresRuntimeConfigRepository {
    client: Arc<Client>,
}

impl PostgresRuntimeConfigRepository {
    pub fn new(client: Arc<Client>) -> Self {
        Self { client }
    }
}

#[async_trait]
impl RuntimeConfigRepository for PostgresRuntimeConfigRepository {
    async fn get_runtime_inputs(
        &self,
        guild_id: &str,
    ) -> Result<RuntimeConfigInputs, RepositoryError> {
        if guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }

        // One read-only statement uses one PostgreSQL MVCC snapshot, even on
        // a shared Client at READ COMMITTED. Separate queries could mix module,
        // setting, entitlement and version rows across a concurrent commit.
        let rows = self
            .client
            .query(RUNTIME_INPUTS_SQL, &[&guild_id])
            .await
            .map_err(map_db_error)?;

        let mut guild_modules = Vec::new();
        let mut module_settings = Vec::new();
        let mut entitlements = Vec::new();
        let mut current_runtime_config_version = None;

        for row in rows {
            let kind: i32 = row
                .try_get("row_kind")
                .map_err(|_| RepositoryError::Internal)?;
            match kind {
                1 => guild_modules.push(map_guild_module_row(row)?),
                2 => module_settings.push(map_module_setting_row(row)?),
                3 => entitlements.push(map_entitlement_row(row)?),
                4 if current_runtime_config_version.is_none() => {
                    current_runtime_config_version = Some(
                        row.try_get::<_, i64>("version")
                            .map_err(|_| RepositoryError::Internal)?,
                    );
                }
                _ => return Err(RepositoryError::Internal),
            }
        }

        Ok(RuntimeConfigInputs {
            guild_id: guild_id.to_string(),
            guild_modules,
            module_settings,
            entitlements,
            current_runtime_config_version,
        })
    }

    async fn get_runtime_config(
        &self,
        guild_id: &str,
    ) -> Result<RuntimeConfigRow, RepositoryError> {
        if guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }

        let row = self
            .client
            .query_opt(
                "SELECT runtime_config_id, guild_id, version, active FROM runtime_config_versions WHERE guild_id = $1 AND active = TRUE ORDER BY version DESC LIMIT 1",
                &[&guild_id],
            )
            .await
            .map_err(map_db_error)?;

        match row {
            Some(row) => map_runtime_config_row(row),
            None => Err(RepositoryError::NotFound {
                resource: "runtime config",
            }),
        }
    }

    async fn save_runtime_config(
        &self,
        state: &RuntimeConfigVersionRow,
    ) -> Result<RuntimeConfigVersionRow, RepositoryError> {
        if state.guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        if state.runtime_config_id.trim().is_empty() {
            return Err(RepositoryError::InvalidInput {
                field: "runtime_config_id",
            });
        }
        if state.compiled_config.trim().is_empty() {
            return Err(RepositoryError::InvalidInput {
                field: "compiled_config",
            });
        }
        if state.config_hash.trim().is_empty() {
            return Err(RepositoryError::InvalidInput {
                field: "config_hash",
            });
        }
        if state.version <= 0 {
            return Err(RepositoryError::InvalidInput { field: "version" });
        }

        // Consume the deactivation CTE before writing the next active row.
        // Match both identifiers. A conflicting ID from a different guild
        // must fail the primary key check and roll back the whole statement,
        // including any deactivation, rather than moving or skipping a row.
        let row = self
            .client
            .query_one(
                "WITH deactivate_previous AS (
  UPDATE runtime_config_versions
  SET active = FALSE,
      updated_at = now()
  WHERE $6::boolean = TRUE
    AND guild_id = $2
    AND active = TRUE
    AND runtime_config_id <> $1
  RETURNING runtime_config_id
)
MERGE INTO runtime_config_versions AS target
USING (
  SELECT $1::text AS runtime_config_id, $2::text AS guild_id,
         $3::bigint AS version, $4::text::jsonb AS compiled_config,
         $5::text AS config_hash, $6::boolean AS active
  FROM (SELECT count(*) FROM deactivate_previous) AS completed
) AS incoming
ON target.runtime_config_id = incoming.runtime_config_id
   AND target.guild_id = incoming.guild_id
WHEN MATCHED THEN UPDATE
  SET version = incoming.version,
      compiled_config = incoming.compiled_config,
      config_hash = incoming.config_hash,
      active = incoming.active,
      updated_at = now()
WHEN NOT MATCHED THEN INSERT
  (runtime_config_id, guild_id, version, compiled_config, config_hash, active)
  VALUES (incoming.runtime_config_id, incoming.guild_id, incoming.version,
          incoming.compiled_config, incoming.config_hash, incoming.active)
RETURNING target.runtime_config_id,
          target.guild_id,
          target.version,
          target.compiled_config::text AS compiled_config,
          target.config_hash,
          target.active",
                &[
                    &state.runtime_config_id,
                    &state.guild_id,
                    &state.version,
                    &state.compiled_config,
                    &state.config_hash,
                    &state.active,
                ],
            )
            .await
            .map_err(map_db_error)?;

        map_runtime_config_version_row(row)
    }

    async fn get_runtime_config_by_id(
        &self,
        runtime_config_id: &str,
    ) -> Result<RuntimeConfigRow, RepositoryError> {
        if runtime_config_id.trim().is_empty() {
            return Err(RepositoryError::InvalidInput {
                field: "runtime_config_id",
            });
        }

        let row = self
            .client
            .query_opt(
                "SELECT runtime_config_id, guild_id, version, active FROM runtime_config_versions WHERE runtime_config_id = $1",
                &[&runtime_config_id],
            )
            .await
            .map_err(map_db_error)?;

        match row {
            Some(row) => map_runtime_config_row(row),
            None => Err(RepositoryError::NotFound {
                resource: "runtime config version",
            }),
        }
    }
}

fn map_db_error(_err: PostgresError) -> RepositoryError {
    RepositoryError::DbUnavailable
}

fn map_runtime_config_row(row: tokio_postgres::Row) -> Result<RuntimeConfigRow, RepositoryError> {
    let runtime_config_id: String = row
        .try_get("runtime_config_id")
        .map_err(|_| RepositoryError::Internal)?;
    let guild_id: String = row
        .try_get("guild_id")
        .map_err(|_| RepositoryError::Internal)?;
    let version: i64 = row
        .try_get("version")
        .map_err(|_| RepositoryError::Internal)?;
    let active: bool = row
        .try_get("active")
        .map_err(|_| RepositoryError::Internal)?;

    Ok(RuntimeConfigRow {
        runtime_config_id,
        guild_id,
        version,
        active,
    })
}

fn map_runtime_config_version_row(
    row: tokio_postgres::Row,
) -> Result<RuntimeConfigVersionRow, RepositoryError> {
    let runtime_config_id: String = row
        .try_get("runtime_config_id")
        .map_err(|_| RepositoryError::Internal)?;
    let guild_id: String = row
        .try_get("guild_id")
        .map_err(|_| RepositoryError::Internal)?;
    let version: i64 = row
        .try_get("version")
        .map_err(|_| RepositoryError::Internal)?;
    let compiled_config: String = row
        .try_get("compiled_config")
        .map_err(|_| RepositoryError::Internal)?;
    let config_hash: String = row
        .try_get("config_hash")
        .map_err(|_| RepositoryError::Internal)?;
    let active: bool = row
        .try_get("active")
        .map_err(|_| RepositoryError::Internal)?;

    Ok(RuntimeConfigVersionRow {
        runtime_config_id,
        guild_id,
        version,
        compiled_config,
        config_hash,
        active,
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

fn map_entitlement_row(row: tokio_postgres::Row) -> Result<EntitlementRow, RepositoryError> {
    let guild_id: String = row
        .try_get("guild_id")
        .map_err(|_| RepositoryError::Internal)?;
    let module_id: String = row
        .try_get("module_id")
        .map_err(|_| RepositoryError::Internal)?;
    let entitlement_type: String = row
        .try_get("entitlement_type")
        .map_err(|_| RepositoryError::Internal)?;
    let state: String = row
        .try_get("state")
        .map_err(|_| RepositoryError::Internal)?;

    Ok(EntitlementRow {
        guild_id,
        module_id,
        entitlement_type,
        state,
    })
}
