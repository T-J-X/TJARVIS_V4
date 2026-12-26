pub const PACKAGE_NAME: &str = "db";

pub mod audit_log_repository;
pub mod config;
pub mod connection;
pub mod entitlement_read_repository;
pub mod guild_read_repository;
pub mod migrations;
pub mod module_read_repository;
pub mod postgres_repositories;
pub mod repositories;
pub mod rows;
pub mod runtime_config;
pub mod runtime_config_repository;
pub mod setup_repository;

pub use audit_log_repository::PostgresAuditLogRepository;
pub use config::{DbConfig, DbConfigError};
pub use connection::{
    connect, wait_connection, DbConnection, DbConnectionDriver, DbConnectionError,
};
pub use entitlement_read_repository::PostgresEntitlementReadRepository;
pub use guild_read_repository::PostgresGuildReadRepository;
pub use migrations::migration_file_names;
pub use migrations::MIGRATIONS;
pub use module_read_repository::PostgresModuleReadRepository;
pub use postgres_repositories::PostgresRepositories;
pub use repositories::{
    AuditLogRepository, EntitlementRepository, GuildRepository, ModuleRepository, RepositoryError,
    RuntimeConfigRepository, SetupReadiness, SetupRepository,
};
pub use rows::{AuditLogRow, GuildRow, ModuleRow, NewAuditLogRow, RuntimeConfigRow, SetupStateRow};
pub use runtime_config::{
    EntitlementRow, FounderAccessRepository, FounderAccountRow, FounderEntitlementRow,
    GuildFounderAccessRow, GuildModuleRow, ModuleSettingRow, PublishPlan, PublishResult,
    RuntimeConfigInputError, RuntimeConfigInputRepository, RuntimeConfigInputs,
    RuntimeConfigPublishError, RuntimeConfigPublishRepository, RuntimeConfigVersionRow,
};
pub use runtime_config_repository::PostgresRuntimeConfigRepository;
pub use setup_repository::PostgresSetupRepository;
