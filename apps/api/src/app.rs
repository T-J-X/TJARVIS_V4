use crate::telemetry_context::ApiTelemetry;

#[derive(Clone)]
pub struct AppState {
    pub telemetry: ApiTelemetry,
    pub placeholder_mode: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            telemetry: ApiTelemetry::new(),
            placeholder_mode: true,
        }
    }
}
