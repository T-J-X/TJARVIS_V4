use axum::Router;

pub mod app;
pub mod contracts;
mod routes;
mod telemetry_context;

pub use app::AppState;

pub fn api_router() -> Router {
    routes::router(AppState::default())
}
