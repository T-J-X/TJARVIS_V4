use std::sync::Arc;

use tokio_postgres::Client;

use crate::{
    PostgresAuditLogRepository, PostgresEntitlementReadRepository, PostgresGuildReadRepository,
    PostgresModuleReadRepository, PostgresRuntimeConfigRepository, PostgresSetupRepository,
};

/// Concrete repositories sharing a caller-supplied PostgreSQL connection.
/// The caller remains responsible for driving the connection until all
/// repositories using it have been dropped.
pub struct PostgresRepositories {
    pub guilds: PostgresGuildReadRepository,
    pub modules: PostgresModuleReadRepository,
    pub runtime_config: PostgresRuntimeConfigRepository,
    pub entitlements: PostgresEntitlementReadRepository,
    pub audit_log: PostgresAuditLogRepository,
    pub setup: PostgresSetupRepository,
}

impl PostgresRepositories {
    /// Wrap an existing client without connecting, querying or starting tasks.
    pub fn new(client: Arc<Client>) -> Self {
        Self {
            guilds: PostgresGuildReadRepository::new(Arc::clone(&client)),
            modules: PostgresModuleReadRepository::new(Arc::clone(&client)),
            runtime_config: PostgresRuntimeConfigRepository::new(Arc::clone(&client)),
            entitlements: PostgresEntitlementReadRepository::new(Arc::clone(&client)),
            audit_log: PostgresAuditLogRepository::new(Arc::clone(&client)),
            setup: PostgresSetupRepository::new(client),
        }
    }
}
