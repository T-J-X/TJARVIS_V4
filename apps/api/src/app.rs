use std::sync::Arc;

use crate::telemetry_context::ApiTelemetry;
use tjarvis_db::{
    AuditLogRepository, EntitlementRepository, GuildRepository, ModuleRepository,
    RuntimeConfigRepository, SetupRepository,
};

#[derive(Clone)]
pub struct AppState {
    pub telemetry: ApiTelemetry,
    pub placeholder_mode: bool,
    pub repositories: Option<Arc<dyn ApiRepositoryProvider + Send + Sync>>,
}

pub trait ApiRepositoryProvider: Send + Sync {
    fn guild_repo(&self) -> &(dyn GuildRepository + Send + Sync);
    fn module_repo(&self) -> &(dyn ModuleRepository + Send + Sync);
    fn runtime_config_repo(&self) -> &(dyn RuntimeConfigRepository + Send + Sync);
    fn entitlement_repo(&self) -> &(dyn EntitlementRepository + Send + Sync);
    fn audit_log_repo(&self) -> &(dyn AuditLogRepository + Send + Sync);
    fn setup_repo(&self) -> &(dyn SetupRepository + Send + Sync);
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            telemetry: ApiTelemetry::new(),
            placeholder_mode: true,
            repositories: None,
        }
    }
}

impl AppState {
    pub fn with_repositories(repositories: Arc<dyn ApiRepositoryProvider + Send + Sync>) -> Self {
        Self {
            repositories: Some(repositories),
            ..Self::default()
        }
    }
}
