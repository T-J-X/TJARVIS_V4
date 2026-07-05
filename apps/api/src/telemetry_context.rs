use std::sync::Arc;

use tjarvis_telemetry::{init_component, Component, TelemetryContext};

#[derive(Clone, Debug)]
pub struct ApiTelemetry {
    inner: Arc<TelemetryContext>,
}

impl ApiTelemetry {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(init_component(Component::Api)),
        }
    }

    pub fn emit_bootstrap_started(&self) {
        self.inner.emit_bootstrap_started();
    }

    pub fn emit_bootstrap_completed(&self) {
        self.inner.emit_bootstrap_completed();
    }
}
