use crate::config::ConfigManager;
use anyhow::Result;
use std::sync::Arc;
use tokio_cron_scheduler::{Job, JobScheduler};

pub struct TaskScheduler {
    scheduler: JobScheduler,
    config: Arc<ConfigManager>,
}

impl TaskScheduler {
    pub async fn new(config: Arc<ConfigManager>) -> Result<Self> {
        let scheduler = JobScheduler::new().await?;
        Ok(Self { scheduler, config })
    }

    pub async fn start(&self) -> Result<()> {
        self.scheduler.start().await?;
        tracing::info!("Task scheduler started");
        Ok(())
    }

    #[allow(dead_code)]
    pub async fn stop(&mut self) -> Result<()> {
        self.scheduler.shutdown().await?;
        tracing::info!("Task scheduler stopped");
        Ok(())
    }

    pub async fn add_kanji_fetch_job<F>(&self, task_fn: F) -> Result<()>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let config = self.config.clone();
        let task_fn = Arc::new(task_fn);
        
        // Schedule based on fetch interval
        let interval_minutes = self.config.fetch_interval().as_secs() / 60;
        let cron_expr = if interval_minutes >= 60 {
            // For intervals >= 60 minutes, use hourly pattern
            let hours = interval_minutes / 60;
            format!("0 0 */{} * * *", hours)
        } else {
            // For intervals < 60 minutes, use minute pattern
            format!("0 */{} * * * *", interval_minutes)
        };

        let job = Job::new_async(&cron_expr, move |_uuid, _l| {
            let config = config.clone();
            let task_fn = task_fn.clone();
            
            Box::pin(async move {
                // Check if scheduler is enabled
                if config.scheduler_enabled() {
                    tracing::info!("Executing scheduled kanji fetch task");
                    task_fn();
                } else {
                    tracing::debug!("Scheduler is disabled, skipping task");
                }
            })
        })?;

        self.scheduler.add(job).await?;
        tracing::info!("Added kanji fetch job with interval: {} minutes", interval_minutes);
        Ok(())
    }

    #[allow(dead_code)]
    pub async fn trigger_immediate_fetch<F>(&self, task_fn: F) -> Result<()>
    where
        F: Fn() + Send + Sync + 'static,
    {
        if self.config.scheduler_enabled() {
            tracing::info!("Triggering immediate kanji fetch");
            tokio::spawn(async move {
                task_fn();
            });
        } else {
            tracing::debug!("Scheduler is disabled, skipping immediate fetch");
        }
        Ok(())
    }
}