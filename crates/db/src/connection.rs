use std::fmt;

use tokio::task::JoinHandle;
use tokio_postgres::{Client, Error as PgError, NoTls};

use crate::config::DbConfig;

pub struct DbConnection {
    pub client: Client,
    connection_task: JoinHandle<Result<(), PgError>>,
}

impl DbConnection {
    pub fn client(&self) -> &Client {
        &self.client
    }
}

#[derive(Debug, Clone)]
pub enum DbConnectionError {
    ConnectFailed,
    BackgroundTaskPanicked,
}

impl fmt::Display for DbConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConnectFailed => write!(f, "failed to establish database connection"),
            Self::BackgroundTaskPanicked => {
                write!(f, "database connection maintenance task ended unexpectedly")
            }
        }
    }
}

impl std::error::Error for DbConnectionError {}

pub async fn connect(config: &DbConfig) -> Result<DbConnection, DbConnectionError> {
    let (client, connection) = tokio_postgres::connect(config.database_url(), NoTls)
        .await
        .map_err(|_| DbConnectionError::ConnectFailed)?;

    let connection_task = tokio::spawn(connection);

    Ok(DbConnection {
        client,
        connection_task,
    })
}

pub async fn wait_connection(connection: DbConnection) -> Result<(), DbConnectionError> {
    match connection.connection_task.await {
        Ok(result) => result.map_err(|_| DbConnectionError::ConnectFailed),
        Err(_) => Err(DbConnectionError::BackgroundTaskPanicked),
    }
}
