use std::{future::Future, process::ExitCode};

use axum::{serve, Router};
use tjarvis_api::{api_router_with_state, AppState};

#[tokio::main]
async fn main() -> ExitCode {
    let state = AppState::default();
    let telemetry = state.telemetry.clone();
    telemetry.emit_bootstrap_started();
    let app = api_router_with_state(state);
    telemetry.emit_bootstrap_completed();

    run_http("0.0.0.0:8080", app, std::future::pending()).await
}

async fn run_http(
    address: &str,
    app: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> ExitCode {
    let listener = match tokio::net::TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("failed to bind HTTP listener: {error}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(error) = serve(listener, app).with_graceful_shutdown(shutdown).await {
        eprintln!("api server exited: {error}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn occupied_listener_reports_failure() {
        let occupied = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = occupied.local_addr().unwrap().to_string();

        let status = run_http(&address, Router::new(), std::future::ready(())).await;

        assert_eq!(status, ExitCode::FAILURE);
    }

    #[tokio::test]
    async fn invalid_listener_address_reports_failure() {
        let status = run_http("127.0.0.1:65536", Router::new(), std::future::ready(())).await;

        assert_eq!(status, ExitCode::FAILURE);
    }

    #[tokio::test]
    async fn controlled_shutdown_reports_success() {
        let status = run_http("127.0.0.1:0", Router::new(), std::future::ready(())).await;

        assert_eq!(status, ExitCode::SUCCESS);
    }
}
