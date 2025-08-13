use crate::config::ConfigManager;
use crate::domain::repositories::{KanjiRepository, ExampleRepository};
use crate::infrastructure::scheduler::task_scheduler::TaskScheduler;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub kanji_repo: Arc<dyn KanjiRepository>,
    pub example_repo: Arc<dyn ExampleRepository>,
    pub config: Arc<ConfigManager>,
    pub scheduler: Arc<TaskScheduler>,
}

impl AppState {
    pub fn new(
        kanji_repo: Arc<dyn KanjiRepository>,
        example_repo: Arc<dyn ExampleRepository>,
        config: Arc<ConfigManager>,
        scheduler: Arc<TaskScheduler>,
    ) -> Self {
        Self {
            kanji_repo,
            example_repo,
            config,
            scheduler,
        }
    }
}