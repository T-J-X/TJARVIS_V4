use std::sync::Arc;

use async_trait::async_trait;
use tokio_postgres::{Client, Error as PostgresError};

use crate::{RepositoryError, SetupReadiness, SetupRepository, SetupStateRow};

pub struct PostgresSetupRepository {
    client: Arc<Client>,
}

impl PostgresSetupRepository {
    pub fn new(client: Arc<Client>) -> Self {
        Self { client }
    }
}

#[async_trait]
impl SetupRepository for PostgresSetupRepository {
    async fn get_setup_state(&self, guild_id: &str) -> Result<SetupStateRow, RepositoryError> {
        if guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }

        let row = self
            .client
            .query_opt(
                "SELECT guild_id, first_run, state, last_ready_step, observed_at::text AS observed_at FROM setup_states WHERE guild_id = $1",
                &[&guild_id],
            )
            .await
            .map_err(map_db_error)?;

        match row {
            Some(row) => map_setup_state_row(row),
            None => Err(RepositoryError::NotFound {
                resource: "setup state",
            }),
        }
    }

    async fn set_setup_state(
        &self,
        state: &SetupStateRow,
    ) -> Result<SetupStateRow, RepositoryError> {
        if state.guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        if state.state.trim().is_empty() {
            return Err(RepositoryError::InvalidInput {
                field: "setup_state",
            });
        }

        // observed_at is Option<String>. Bind it as text even when it is
        // absent, then let PostgreSQL convert non-null values to TIMESTAMPTZ.
        let row = self
            .client
            .query_one(
                "INSERT INTO setup_states (guild_id, first_run, state, last_ready_step, observed_at)
                 VALUES ($1, $2, $3, $4, $5::text::timestamptz)
                 ON CONFLICT (guild_id) DO UPDATE
                 SET first_run = EXCLUDED.first_run,
                     state = EXCLUDED.state,
                     last_ready_step = EXCLUDED.last_ready_step,
                     observed_at = EXCLUDED.observed_at
                 RETURNING guild_id, first_run, state, last_ready_step, observed_at::text AS observed_at",
                &[
                    &state.guild_id,
                    &state.first_run,
                    &state.state,
                    &state.last_ready_step,
                    &state.observed_at,
                ],
            )
            .await
            .map_err(map_db_error)?;

        map_setup_state_row(row)
    }

    async fn get_setup_readiness(&self, guild_id: &str) -> Result<SetupReadiness, RepositoryError> {
        if guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }

        let row = self
            .client
            .query_opt(
                "SELECT guild_id, (first_run OR state IS DISTINCT FROM 'ready') AS placeholder FROM setup_states WHERE guild_id = $1",
                &[&guild_id],
            )
            .await
            .map_err(map_db_error)?;

        match row {
            Some(row) => map_setup_readiness_row(row),
            None => Err(RepositoryError::NotFound {
                resource: "setup readiness",
            }),
        }
    }
}

fn map_db_error(_err: PostgresError) -> RepositoryError {
    RepositoryError::DbUnavailable
}

fn map_setup_state_row(row: tokio_postgres::Row) -> Result<SetupStateRow, RepositoryError> {
    let guild_id: String = row
        .try_get("guild_id")
        .map_err(|_| RepositoryError::Internal)?;
    let first_run: bool = row
        .try_get("first_run")
        .map_err(|_| RepositoryError::Internal)?;
    let state: String = row
        .try_get("state")
        .map_err(|_| RepositoryError::Internal)?;
    let last_ready_step: Option<String> = row
        .try_get("last_ready_step")
        .map_err(|_| RepositoryError::Internal)?;
    let observed_at: Option<String> = row
        .try_get("observed_at")
        .map_err(|_| RepositoryError::Internal)?;

    Ok(SetupStateRow {
        guild_id,
        first_run,
        state,
        last_ready_step,
        observed_at,
    })
}

fn map_setup_readiness_row(row: tokio_postgres::Row) -> Result<SetupReadiness, RepositoryError> {
    let guild_id: String = row
        .try_get("guild_id")
        .map_err(|_| RepositoryError::Internal)?;
    let placeholder: bool = row
        .try_get("placeholder")
        .map_err(|_| RepositoryError::Internal)?;

    Ok(SetupReadiness {
        guild_id,
        placeholder,
    })
}
