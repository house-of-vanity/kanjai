use crate::config::ConfigManager;
use crate::domain::repositories::{KanjiRepository, ExampleRepository, OperationLogRepository};
use crate::infrastructure::scheduler::task_scheduler::TaskScheduler;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub kanji_repo: Arc<dyn KanjiRepository>,
    pub example_repo: Arc<dyn ExampleRepository>,
    pub operation_log_repo: Arc<dyn OperationLogRepository>,
    pub config: Arc<ConfigManager>,
    #[allow(dead_code)]
    pub scheduler: Arc<TaskScheduler>,
}

impl AppState {
    pub fn new(
        kanji_repo: Arc<dyn KanjiRepository>,
        example_repo: Arc<dyn ExampleRepository>,
        operation_log_repo: Arc<dyn OperationLogRepository>,
        config: Arc<ConfigManager>,
        scheduler: Arc<TaskScheduler>,
    ) -> Self {
        Self {
            kanji_repo,
            example_repo,
            operation_log_repo,
            config,
            scheduler,
        }
    }
}