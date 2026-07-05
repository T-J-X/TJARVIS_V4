use std::sync::Arc;

use tjarvis_db::{
    AuditLogRepository, EntitlementRepository, GuildRepository, ModuleRepository,
    RuntimeConfigRepository, SetupRepository,
};

use crate::app::ApiRepositoryProvider;

#[derive(Clone)]
pub struct ApiRepositories {
    guild_repository: Arc<dyn GuildRepository + Send + Sync>,
    module_repository: Arc<dyn ModuleRepository + Send + Sync>,
    runtime_config_repository: Arc<dyn RuntimeConfigRepository + Send + Sync>,
    entitlement_repository: Arc<dyn EntitlementRepository + Send + Sync>,
    audit_log_repository: Arc<dyn AuditLogRepository + Send + Sync>,
    setup_repository: Arc<dyn SetupRepository + Send + Sync>,
}

impl ApiRepositories {
    pub fn new(
        guild_repository: Arc<dyn GuildRepository + Send + Sync>,
        module_repository: Arc<dyn ModuleRepository + Send + Sync>,
        runtime_config_repository: Arc<dyn RuntimeConfigRepository + Send + Sync>,
        entitlement_repository: Arc<dyn EntitlementRepository + Send + Sync>,
        audit_log_repository: Arc<dyn AuditLogRepository + Send + Sync>,
        setup_repository: Arc<dyn SetupRepository + Send + Sync>,
    ) -> Self {
        Self {
            guild_repository,
            module_repository,
            runtime_config_repository,
            entitlement_repository,
            audit_log_repository,
            setup_repository,
        }
    }
}

impl ApiRepositoryProvider for ApiRepositories {
    fn guild_repo(&self) -> &(dyn GuildRepository + Send + Sync) {
        self.guild_repository.as_ref()
    }

    fn module_repo(&self) -> &(dyn ModuleRepository + Send + Sync) {
        self.module_repository.as_ref()
    }

    fn runtime_config_repo(&self) -> &(dyn RuntimeConfigRepository + Send + Sync) {
        self.runtime_config_repository.as_ref()
    }

    fn entitlement_repo(&self) -> &(dyn EntitlementRepository + Send + Sync) {
        self.entitlement_repository.as_ref()
    }

    fn audit_log_repo(&self) -> &(dyn AuditLogRepository + Send + Sync) {
        self.audit_log_repository.as_ref()
    }

    fn setup_repo(&self) -> &(dyn SetupRepository + Send + Sync) {
        self.setup_repository.as_ref()
    }
}
