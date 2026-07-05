use std::sync::Arc;

use tjarvis_db::{
    AuditLogRepository, EntitlementRepository, GuildRepository, ModuleRepository,
    RuntimeConfigRepository, SetupRepository,
};

use crate::app::ApiRepositoryProvider;
use std::fmt;

#[derive(Clone)]
pub struct ApiRepositories {
    guild_repository: Arc<dyn GuildRepository + Send + Sync>,
    module_repository: Arc<dyn ModuleRepository + Send + Sync>,
    runtime_config_repository: Arc<dyn RuntimeConfigRepository + Send + Sync>,
    entitlement_repository: Arc<dyn EntitlementRepository + Send + Sync>,
    audit_log_repository: Arc<dyn AuditLogRepository + Send + Sync>,
    setup_repository: Arc<dyn SetupRepository + Send + Sync>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiRepositoriesBuildError {
    MissingGuildRepository,
    MissingModuleRepository,
    MissingRuntimeConfigRepository,
    MissingEntitlementRepository,
    MissingAuditLogRepository,
    MissingSetupRepository,
}

impl fmt::Display for ApiRepositoriesBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingGuildRepository => write!(f, "missing guild repository"),
            Self::MissingModuleRepository => write!(f, "missing module repository"),
            Self::MissingRuntimeConfigRepository => write!(f, "missing runtime config repository"),
            Self::MissingEntitlementRepository => write!(f, "missing entitlement repository"),
            Self::MissingAuditLogRepository => write!(f, "missing audit log repository"),
            Self::MissingSetupRepository => write!(f, "missing setup repository"),
        }
    }
}

impl std::error::Error for ApiRepositoriesBuildError {}

#[derive(Default)]
pub struct ApiRepositoriesBuilder {
    guild_repository: Option<Arc<dyn GuildRepository + Send + Sync>>,
    module_repository: Option<Arc<dyn ModuleRepository + Send + Sync>>,
    runtime_config_repository: Option<Arc<dyn RuntimeConfigRepository + Send + Sync>>,
    entitlement_repository: Option<Arc<dyn EntitlementRepository + Send + Sync>>,
    audit_log_repository: Option<Arc<dyn AuditLogRepository + Send + Sync>>,
    setup_repository: Option<Arc<dyn SetupRepository + Send + Sync>>,
}

impl ApiRepositoriesBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn guild(mut self, repo: Arc<dyn GuildRepository + Send + Sync>) -> Self {
        self.guild_repository = Some(repo);
        self
    }

    pub fn modules(mut self, repo: Arc<dyn ModuleRepository + Send + Sync>) -> Self {
        self.module_repository = Some(repo);
        self
    }

    pub fn runtime_config(mut self, repo: Arc<dyn RuntimeConfigRepository + Send + Sync>) -> Self {
        self.runtime_config_repository = Some(repo);
        self
    }

    pub fn entitlements(mut self, repo: Arc<dyn EntitlementRepository + Send + Sync>) -> Self {
        self.entitlement_repository = Some(repo);
        self
    }

    pub fn audit_log(mut self, repo: Arc<dyn AuditLogRepository + Send + Sync>) -> Self {
        self.audit_log_repository = Some(repo);
        self
    }

    pub fn setup(mut self, repo: Arc<dyn SetupRepository + Send + Sync>) -> Self {
        self.setup_repository = Some(repo);
        self
    }

    pub fn build(self) -> Result<ApiRepositories, ApiRepositoriesBuildError> {
        Ok(ApiRepositories::new(
            self.guild_repository
                .ok_or(ApiRepositoriesBuildError::MissingGuildRepository)?,
            self.module_repository
                .ok_or(ApiRepositoriesBuildError::MissingModuleRepository)?,
            self.runtime_config_repository
                .ok_or(ApiRepositoriesBuildError::MissingRuntimeConfigRepository)?,
            self.entitlement_repository
                .ok_or(ApiRepositoriesBuildError::MissingEntitlementRepository)?,
            self.audit_log_repository
                .ok_or(ApiRepositoriesBuildError::MissingAuditLogRepository)?,
            self.setup_repository
                .ok_or(ApiRepositoriesBuildError::MissingSetupRepository)?,
        ))
    }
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
