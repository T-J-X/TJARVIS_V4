use axum::serve;
use tjarvis_api::{api_router_with_state, AppState};

#[tokio::main]
async fn main() {
    let state = AppState::default();
    let telemetry = state.telemetry.clone();
    telemetry.emit_bootstrap_started();
    let app = api_router_with_state(state);
    telemetry.emit_bootstrap_completed();

    let listener = match tokio::net::TcpListener::bind("0.0.0.0:8080").await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("failed to bind HTTP listener: {error}");
            return;
        }
    };

    if let Err(error) = serve(listener, app).await {
        eprintln!("api server exited: {error}");
    }
}
