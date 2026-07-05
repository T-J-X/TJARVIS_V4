use axum::Router;

mod v1;

use crate::app::AppState;

pub fn router(state: AppState) -> Router {
    Router::new().nest("/v1", v1::router()).with_state(state)
}
