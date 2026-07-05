use std::sync::Arc;

use async_trait::async_trait;
use tokio_postgres::{Client, Error as PostgresError};

use crate::{GuildRepository, GuildRow, RepositoryError};

pub struct PostgresGuildReadRepository {
    client: Arc<Client>,
}

impl PostgresGuildReadRepository {
    pub fn new(client: Arc<Client>) -> Self {
        Self { client }
    }
}

#[async_trait]
impl GuildRepository for PostgresGuildReadRepository {
    async fn get_guild(&self, guild_id: &str) -> Result<GuildRow, RepositoryError> {
        if guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }

        let row = self
            .client
            .query_opt(
                "SELECT guild_id, owner_user_id, NULL::text AS guild_name FROM guilds WHERE guild_id = $1",
                &[&guild_id],
            )
            .await
            .map_err(map_db_error)?;

        match row {
            Some(row) => map_guild_row(row),
            None => Err(RepositoryError::NotFound { resource: "guild" }),
        }
    }

    async fn list_guilds(&self) -> Result<Vec<GuildRow>, RepositoryError> {
        let rows = self
            .client
            .query(
                "SELECT guild_id, owner_user_id, NULL::text AS guild_name FROM guilds ORDER BY guild_id",
                &[],
            )
            .await
            .map_err(map_db_error)?;

        rows.into_iter()
            .map(map_guild_row)
            .collect::<Result<Vec<_>, _>>()
    }
}

fn map_db_error(_err: PostgresError) -> RepositoryError {
    RepositoryError::DbUnavailable
}

fn map_guild_row(row: tokio_postgres::Row) -> Result<GuildRow, RepositoryError> {
    let guild_id: String = row
        .try_get("guild_id")
        .map_err(|_| RepositoryError::Internal)?;
    let owner_user_id: Option<String> = row
        .try_get("owner_user_id")
        .map_err(|_| RepositoryError::Internal)?;
    let guild_name: Option<String> = row
        .try_get("guild_name")
        .map_err(|_| RepositoryError::Internal)?;

    Ok(GuildRow {
        guild_id,
        owner_user_id,
        guild_name,
    })
}
