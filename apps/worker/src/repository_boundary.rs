use std::sync::Arc;

use tjarvis_db::runtime_config::{RuntimeConfigInputRepository, RuntimeConfigPublishRepository};

pub trait WorkerRepositoryProvider: Send + Sync {
    fn runtime_config_input_repo(&self) -> &(dyn RuntimeConfigInputRepository + Send + Sync);
    fn runtime_config_publish_repo(&self) -> &(dyn RuntimeConfigPublishRepository + Send + Sync);
}

#[derive(Clone)]
pub struct WorkerState {
    pub repositories: Option<Arc<dyn WorkerRepositoryProvider + Send + Sync>>,
}

impl Default for WorkerState {
    fn default() -> Self {
        Self { repositories: None }
    }
}

#[cfg(test)]
mod tests {
    use super::WorkerState;

    #[test]
    fn default_worker_state_is_unconfigured() {
        let state = WorkerState::default();
        assert!(state.repositories.is_none());
    }
}
