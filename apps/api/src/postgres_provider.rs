use std::sync::Arc;

use tjarvis_db::PostgresRepositories;

use crate::{ApiRepositories, ApiRepositoriesBuildError, ApiRepositoriesBuilder};

impl ApiRepositories {
    /// Adapt an already constructed DB repository set to the API provider.
    /// This does not activate routes or change the default application state.
    pub fn from_postgres(repos: PostgresRepositories) -> Result<Self, ApiRepositoriesBuildError> {
        ApiRepositoriesBuilder::new()
            .guild(Arc::new(repos.guilds))
            .modules(Arc::new(repos.modules))
            .runtime_config(Arc::new(repos.runtime_config))
            .entitlements(Arc::new(repos.entitlements))
            .audit_log(Arc::new(repos.audit_log))
            .setup(Arc::new(repos.setup))
            .build()
    }
}
