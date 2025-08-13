mod application;
mod config;
mod domain;
mod infrastructure;

use anyhow::Result;
use application::KanjiService;
use config::ConfigManager;
use infrastructure::{
    db::{establish_connection, example_repository_impl::ExampleRepositoryImpl, kanji_repository_impl::KanjiRepositoryImpl, operation_log_repository_impl::OperationLogRepositoryImpl},
    http::ApiClient,
    scheduler::TaskScheduler,
    web::{app_state::AppState, server},
};
use migration::{Migrator, MigratorTrait};
use sea_orm::DatabaseConnection;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();

    tracing::info!("Starting Kanjai application");

    let config = Arc::new(ConfigManager::new()?);
    let db = establish_connection(config.database_url()).await?;
    
    run_migrations(&db).await?;

    let repositories = create_repositories(db);
    let api_client = Arc::new(ApiClient::new(config.request_timeout())?);
    let kanji_service = Arc::new(KanjiService::new(
        repositories.0.clone(),
        repositories.1.clone(),
        repositories.2.clone(),
        api_client,
        config.clone(),
    ));

    let scheduler = Arc::new(TaskScheduler::new(config.clone()).await?);
    
    // Create a shared flag for task execution
    let task_running = Arc::new(Mutex::new(false));
    
    // Execute initial kanji fetch immediately
    tracing::info!("Executing initial kanji fetch on startup...");
    let initial_service = kanji_service.clone();
    let initial_task_running = task_running.clone();
    tokio::spawn(async move {
        let task_id = uuid::Uuid::new_v4();
        tracing::info!("🚀 Initial startup task triggered! Task ID: {}", task_id);
        
        // Try to acquire the lock
        let mut is_running = initial_task_running.lock().await;
        if *is_running {
            tracing::warn!("⏳ Initial task {} skipped - another task is running", task_id);
            return;
        }
        *is_running = true;
        drop(is_running);
        
        let result = initial_service.fetch_and_store_kanji().await;
        
        // Clear the running flag
        let mut is_running = initial_task_running.lock().await;
        *is_running = false;
        drop(is_running);
        
        match result {
            Ok(kanji) => {
                tracing::info!("✅ Initial task {} completed successfully: {}", task_id, kanji.kanji);
            }
            Err(e) => {
                tracing::error!("❌ Initial task {} failed: {}", task_id, e);
                tracing::error!("Error details: {:?}", e);
            }
        }
    });
    
    setup_scheduled_tasks(&scheduler, &kanji_service, task_running).await?;
    
    scheduler.start().await?;

    // Start web server
    let app_state = AppState::new(
        repositories.0.clone(),
        repositories.1.clone(),
        repositories.2.clone(),
        config.clone(),
        scheduler.clone(),
    );
    
    let app = server::create_app(app_state);
    let web_host = config.web_server_host();
    let web_port = config.web_server_port();
    
    tracing::info!("Kanjai application started successfully");
    tracing::info!("Press Ctrl+C to stop the application");

    // Run web server and wait for shutdown signal concurrently
    tokio::select! {
        result = server::start_server(app, &web_host, web_port) => {
            if let Err(e) = result {
                tracing::error!("Web server error: {}", e);
            }
        }
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("Received shutdown signal");
        }
    };
    
    tracing::info!("Shutting down Kanjai application");
    
    Ok(())
}

fn init_tracing() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "kanjai=debug,tower=warn,hyper=warn,reqwest=warn".into()),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_thread_ids(true)
                .with_line_number(true)
        )
        .init();
}

async fn run_migrations(db: &DatabaseConnection) -> Result<()> {
    tracing::info!("Running database migrations");
    Migrator::up(db, None).await?;
    tracing::info!("Database migrations completed");
    Ok(())
}

fn create_repositories(
    db: DatabaseConnection,
) -> (
    Arc<dyn domain::repositories::KanjiRepository>,
    Arc<dyn domain::repositories::ExampleRepository>,
    Arc<dyn domain::repositories::OperationLogRepository>,
) {
    let kanji_repo = Arc::new(KanjiRepositoryImpl::new(db.clone()));
    let example_repo = Arc::new(ExampleRepositoryImpl::new(db.clone()));
    let operation_log_repo = Arc::new(OperationLogRepositoryImpl::new(db));
    (kanji_repo, example_repo, operation_log_repo)
}

async fn setup_scheduled_tasks(
    scheduler: &TaskScheduler,
    kanji_service: &Arc<KanjiService>,
    task_running: Arc<Mutex<bool>>,
) -> Result<()> {
    let service = kanji_service.clone();
    
    scheduler
        .add_kanji_fetch_job(move || {
            let service = service.clone();
            let task_running = task_running.clone();
            let task_id = uuid::Uuid::new_v4();
            tracing::info!("🚀 Scheduled task triggered! Task ID: {}", task_id);
            
            tokio::spawn(async move {
                // Try to acquire the lock
                let mut is_running = task_running.lock().await;
                if *is_running {
                    tracing::warn!("⏳ Task {} skipped - previous task still running", task_id);
                    return;
                }
                
                // Set the flag to indicate task is running
                *is_running = true;
                drop(is_running); // Release the lock early
                
                tracing::info!("📋 Task {} starting execution", task_id);
                let start_time = std::time::Instant::now();
                
                let result = service.fetch_and_store_kanji().await;
                
                // Clear the running flag
                let mut is_running = task_running.lock().await;
                *is_running = false;
                drop(is_running);
                
                match result {
                    Ok(kanji) => {
                        let duration = start_time.elapsed();
                        tracing::info!("✅ Task {} completed successfully in {:?}: {}", task_id, duration, kanji.kanji);
                    }
                    Err(e) => {
                        let duration = start_time.elapsed();
                        tracing::error!("❌ Task {} failed after {:?}: {}", task_id, duration, e);
                        tracing::error!("Error details: {:?}", e);
                    }
                }
            });
        })
        .await?;

    tracing::info!("Scheduled tasks configured");
    Ok(())
}