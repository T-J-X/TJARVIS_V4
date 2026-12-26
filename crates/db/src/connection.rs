use std::{fmt, future::Future, sync::Arc};

use tokio::task::JoinHandle;
use tokio_postgres::{Client, Error as PgError, NoTls};

use crate::{config::DbConfig, PostgresRepositories};

pub struct DbConnection {
    pub client: Client,
    driver: DbConnectionDriver,
}

impl DbConnection {
    fn spawn_driver(
        client: Client,
        connection: impl Future<Output = Result<(), PgError>> + Send + 'static,
    ) -> Self {
        Self {
            client,
            driver: DbConnectionDriver {
                task: tokio::spawn(connection),
            },
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Share this session across all six repositories and transfer supervision
    /// of its existing driver to the caller. No new task or query is started.
    ///
    /// ```no_run
    /// # async fn example(connection: tjarvis_db::DbConnection) -> Result<(), tjarvis_db::DbConnectionError> {
    /// let (repositories, driver) = connection.into_repositories();
    /// // Finish work and release every owner of the repositories.
    /// drop(repositories);
    /// driver.wait().await?;
    /// # Ok(())
    /// # }
    /// ```
    #[must_use = "retain the driver and await it after releasing all repositories"]
    pub fn into_repositories(self) -> (PostgresRepositories, DbConnectionDriver) {
        (
            PostgresRepositories::new(Arc::new(self.client)),
            self.driver,
        )
    }
}

/// Owns only the join handle. Dropping it detaches the running task.
#[must_use = "await the driver to observe its result"]
pub struct DbConnectionDriver {
    task: JoinHandle<Result<(), PgError>>,
}

impl DbConnectionDriver {
    /// Observe driver failure or orderly shutdown. For a healthy session,
    /// release all repository owners and finish outstanding work before joining.
    pub async fn wait(self) -> Result<(), DbConnectionError> {
        match self.task.await {
            Ok(result) => result.map_err(|_| DbConnectionError::ConnectFailed),
            Err(_) => Err(DbConnectionError::BackgroundTaskPanicked),
        }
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

    Ok(DbConnection::spawn_driver(client, connection))
}

/// Release the original client so its driver can shut down before joining it.
pub async fn wait_connection(connection: DbConnection) -> Result<(), DbConnectionError> {
    drop(connection.client);
    connection.driver.wait().await
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::{
        io::{duplex, AsyncReadExt, AsyncWriteExt, DuplexStream},
        time::timeout,
    };
    use tokio_postgres::Config;

    use super::*;

    async fn bounded<T>(future: impl Future<Output = T>) -> T {
        timeout(Duration::from_secs(2), future)
            .await
            .expect("database driver lifecycle timed out")
    }

    async fn fixture() -> (DbConnection, DuplexStream) {
        let (stream, mut peer) = duplex(1024);
        let mut config = Config::new();
        config.user("synthetic-reader");
        let (result, ()) = tokio::join!(config.connect_raw(stream, NoTls), async {
            let len = peer.read_u32().await.unwrap();
            assert!((8..=1024).contains(&len));
            let mut startup = vec![0; len as usize - 4];
            peer.read_exact(&mut startup).await.unwrap();
            assert_eq!(&startup[..4], &[0, 3, 0, 0]);
            // AuthenticationOk and ReadyForQuery (idle).
            peer.write_all(b"R\0\0\0\x08\0\0\0\0Z\0\0\0\x05I")
                .await
                .unwrap();
        });
        let (client, connection) = result.unwrap();
        (DbConnection::spawn_driver(client, connection), peer)
    }

    async fn assert_terminated(mut peer: DuplexStream) {
        let mut bytes = Vec::new();
        peer.read_to_end(&mut bytes).await.unwrap();
        assert_eq!(bytes, b"X\0\0\0\x04");
    }

    #[tokio::test]
    async fn wait_connection_releases_its_own_client() {
        bounded(async {
            let (db, peer) = fixture().await;
            wait_connection(db).await.unwrap();
            assert_terminated(peer).await;
        })
        .await;
    }

    async fn check_last_owner<T>(keep: impl FnOnce(PostgresRepositories) -> T) {
        let (db, peer) = fixture().await;
        let (repositories, driver) = db.into_repositories();
        let last = keep(repositories);
        // A timeout must leave the same wait future available for shutdown.
        let mut wait = std::pin::pin!(driver.wait());
        assert!(timeout(Duration::from_millis(10), &mut wait).await.is_err());
        drop(last);
        wait.await.unwrap();
        assert_terminated(peer).await;
    }

    #[tokio::test]
    async fn each_repository_keeps_the_driver_alive_until_the_last_drop() {
        bounded(async {
            check_last_owner(|r| r.guilds).await;
            check_last_owner(|r| r.modules).await;
            check_last_owner(|r| r.runtime_config).await;
            check_last_owner(|r| r.entitlements).await;
            check_last_owner(|r| r.audit_log).await;
            check_last_owner(|r| r.setup).await;
        })
        .await;
    }

    #[tokio::test]
    async fn driver_reports_loss_while_repositories_are_still_alive() {
        bounded(async {
            let (db, peer) = fixture().await;
            let (repositories, driver) = db.into_repositories();
            drop(peer);
            let error = driver.wait().await.unwrap_err();
            assert!(matches!(error, DbConnectionError::ConnectFailed));
            assert_eq!(error.to_string(), "failed to establish database connection");
            drop(repositories);
        })
        .await;
    }

    #[tokio::test]
    async fn driver_join_error_omits_the_panic_payload() {
        let driver = DbConnectionDriver {
            task: tokio::spawn(async { panic!("synthetic task failure") }),
        };
        let error = bounded(driver.wait()).await.unwrap_err();
        assert!(matches!(error, DbConnectionError::BackgroundTaskPanicked));
        assert_eq!(
            error.to_string(),
            "database connection maintenance task ended unexpectedly"
        );
    }

    #[tokio::test]
    async fn wait_connection_preserves_the_join_error_on_cancellation() {
        bounded(async {
            let (db, _peer) = fixture().await;
            db.driver.task.abort();
            assert!(matches!(
                wait_connection(db).await,
                Err(DbConnectionError::BackgroundTaskPanicked)
            ));
        })
        .await;
    }
}
