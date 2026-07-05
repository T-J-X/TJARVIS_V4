mod app;
mod contracts;
mod routes;
mod telemetry_context;

use app::AppState;
use axum::serve;
use routes::router;
use telemetry_context::ApiTelemetry;

#[tokio::main]
async fn main() {
    let telemetry = ApiTelemetry::new();
    telemetry.emit_bootstrap_started();

    let app = router(AppState {
        telemetry: telemetry.clone(),
        placeholder_mode: true,
    });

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
