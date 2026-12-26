use std::sync::Arc;

use tjarvis_api::{ApiRepositoriesBuildError, ApiRepositoriesBuilder, AppState};
use tjarvis_db::{
    AuditLogRepository, EntitlementRepository, GuildRepository, ModuleRepository,
    PostgresAuditLogRepository, PostgresEntitlementReadRepository, PostgresGuildReadRepository,
    PostgresModuleReadRepository, PostgresRuntimeConfigRepository, PostgresSetupRepository,
    RuntimeConfigRepository, SetupRepository,
};

#[test]
fn all_six_constructors_accept_one_shared_handle_and_fit_the_provider() {
    // Type-check the public factories together without opening a connection or
    // coupling this API test to a particular driver.
    fn check<C, G, M, R, E, A, S>(
        _: fn(Arc<C>) -> G,
        _: fn(Arc<C>) -> M,
        _: fn(Arc<C>) -> R,
        _: fn(Arc<C>) -> E,
        _: fn(Arc<C>) -> A,
        _: fn(Arc<C>) -> S,
    ) where
        G: GuildRepository + Send + Sync + 'static,
        M: ModuleRepository + Send + Sync + 'static,
        R: RuntimeConfigRepository + Send + Sync + 'static,
        E: EntitlementRepository + Send + Sync + 'static,
        A: AuditLogRepository + Send + Sync + 'static,
        S: SetupRepository + Send + Sync + 'static,
    {
    }
    check(
        PostgresGuildReadRepository::new,
        PostgresModuleReadRepository::new,
        PostgresRuntimeConfigRepository::new,
        PostgresEntitlementReadRepository::new,
        PostgresAuditLogRepository::new,
        PostgresSetupRepository::new,
    );
}

#[test]
fn incomplete_builder_cannot_silently_enable_repositories() {
    assert!(matches!(
        ApiRepositoriesBuilder::new().build(),
        Err(ApiRepositoriesBuildError::MissingGuildRepository)
    ));
    let state = AppState::default();
    assert!(state.placeholder_mode);
    assert!(state.repositories.is_none());
}

#[test]
fn concrete_set_builds_the_public_api_provider_without_a_driver_dependency() {
    fn check<C>(_: fn(Arc<C>) -> tjarvis_db::PostgresRepositories) {}
    check(tjarvis_db::PostgresRepositories::new);
    let _: fn(
        tjarvis_db::PostgresRepositories,
    ) -> Result<tjarvis_api::ApiRepositories, ApiRepositoriesBuildError> =
        tjarvis_api::ApiRepositories::from_postgres;
}
