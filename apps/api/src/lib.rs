use axum::Router;

pub mod app;
pub mod contracts;
pub mod repository_provider;
mod routes;
mod telemetry_context;

pub use app::{ApiRepositoryProvider, AppState};
pub use repository_provider::{ApiRepositories, ApiRepositoriesBuildError, ApiRepositoriesBuilder};

pub fn api_router() -> Router {
    routes::router(AppState::default())
}
