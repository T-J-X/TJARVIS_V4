use std::sync::Arc;

use async_trait::async_trait;
use tokio_postgres::{Client, Error as PostgresError};

use crate::{EntitlementRepository, EntitlementRow, RepositoryError};

pub struct PostgresEntitlementReadRepository {
    client: Arc<Client>,
}

impl PostgresEntitlementReadRepository {
    pub fn new(client: Arc<Client>) -> Self {
        Self { client }
    }
}

#[async_trait]
impl EntitlementRepository for PostgresEntitlementReadRepository {
    async fn get_entitlements(
        &self,
        guild_id: &str,
    ) -> Result<Vec<EntitlementRow>, RepositoryError> {
        if guild_id.trim().is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }

        let rows = self
            .client
            .query(
                "SELECT guild_id, module_id, entitlement_type, state FROM entitlements WHERE guild_id = $1 ORDER BY guild_id, module_id, entitlement_type",
                &[&guild_id],
            )
            .await
            .map_err(map_db_error)?;

        rows.into_iter()
            .map(map_entitlement_row)
            .collect::<Result<Vec<_>, _>>()
    }
}

fn map_db_error(_err: PostgresError) -> RepositoryError {
    RepositoryError::DbUnavailable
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
