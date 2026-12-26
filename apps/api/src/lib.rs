use axum::Router;

pub mod app;
pub mod contracts;
mod postgres_provider;
pub mod repository_provider;
mod routes;
mod telemetry_context;

pub use app::{ApiRepositoryProvider, AppState};
pub use repository_provider::{ApiRepositories, ApiRepositoriesBuildError, ApiRepositoriesBuilder};

pub fn api_router() -> Router {
    api_router_with_state(AppState::default())
}

/// Use the same routes as the API binary with caller-supplied application state.
pub fn api_router_with_state(state: AppState) -> Router {
    routes::router(state)
}
