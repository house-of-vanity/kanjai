use crate::config::ConfigManager;
use crate::domain::{
    entities::{Kanji, Example, OperationLog},
    repositories::{KanjiRepository, ExampleRepository, OperationLogRepository},
};
use crate::infrastructure::http::{ApiClient, api_client::KanjiResponse};
use anyhow::Result;
use std::sync::Arc;
use std::time::Instant;
use rand::Rng;

pub struct KanjiService {
    kanji_repo: Arc<dyn KanjiRepository>,
    example_repo: Arc<dyn ExampleRepository>,
    operation_log_repo: Arc<dyn OperationLogRepository>,
    api_client: Arc<ApiClient>,
    config: Arc<ConfigManager>,
}

impl KanjiService {
    pub fn new(
        kanji_repo: Arc<dyn KanjiRepository>,
        example_repo: Arc<dyn ExampleRepository>,
        operation_log_repo: Arc<dyn OperationLogRepository>,
        api_client: Arc<ApiClient>,
        config: Arc<ConfigManager>,
    ) -> Self {
        Self {
            kanji_repo,
            example_repo,
            operation_log_repo,
            api_client,
            config,
        }
    }

    pub async fn fetch_and_store_kanji(&self) -> Result<Kanji> {
        let start_time = Instant::now();
        
        // Generate random level N1-N5
        let level_num = rand::thread_rng().gen_range(1..=5);
        let level = format!("N{}", level_num);
        
        tracing::info!("=== Starting kanji fetch task for random level: {} ===", level);
        
        // Get existing kanji to avoid duplicates
        tracing::debug!("Querying database for existing kanji...");
        let existing_kanji = self.kanji_repo.list_all_kanji_chars().await?;
        
        tracing::info!(
            "Found {} existing kanji in database, using all as avoid list: {:?}",
            existing_kanji.len(),
            existing_kanji
        );
        
        if existing_kanji.len() <= 20 {
            tracing::debug!("Avoid list: {}", existing_kanji.join(","));
        } else {
            tracing::debug!("Large avoid list with {} kanji (first 10): {}...", 
                           existing_kanji.len(), 
                           existing_kanji.iter().take(10).cloned().collect::<Vec<_>>().join(","));
        }

        // Call API to get new kanji
        tracing::info!("Calling Ollama API...");
        let api_response = match self
            .api_client
            .fetch_kanji(
                &self.config.ollama_endpoint(),
                &self.config.model_name(),
                &level,
                &existing_kanji
            )
            .await {
                Ok(response) => {
                    tracing::info!("API call succeeded");
                    response
                },
                Err(e) => {
                    tracing::error!("API call failed: {}", e);
                    return Err(e);
                }
            };

        let elapsed = start_time.elapsed();
        tracing::info!("API call completed in {:?}", elapsed);

        tracing::debug!("Converting API response to domain entities...");
        // Convert API response to domain entities
        let kanji = self.create_kanji_from_response(&api_response)?;
        let examples = self.create_examples_from_response(&api_response)?;

        tracing::info!(
            "Created kanji entity: {} (level: {}, meanings: {:?}, {} examples)",
            kanji.kanji, kanji.level, kanji.meanings_ru, examples.len()
        );

        // Check if kanji already exists before saving
        if self.kanji_repo.exists(&kanji.kanji).await? {
            tracing::warn!("Kanji '{}' already exists in database, skipping...", kanji.kanji);
            return Err(anyhow::anyhow!("Kanji '{}' already exists", kanji.kanji));
        }

        // Save to database
        tracing::debug!("Saving kanji to database...");
        let saved_kanji = self.kanji_repo.save(&kanji).await?;
        tracing::debug!("Kanji saved with ID: {}", saved_kanji.id);
        
        // Create examples with correct kanji_id
        let examples_with_kanji_id: Vec<Example> = examples
            .into_iter()
            .map(|mut example| {
                example.kanji_id = saved_kanji.id;
                example
            })
            .collect();

        tracing::debug!("Saving {} examples to database...", examples_with_kanji_id.len());
        self.example_repo.save_many(&examples_with_kanji_id).await?;

        // Create operation log for API fetch
        let operation_log = OperationLog::api_fetch(saved_kanji.id, &saved_kanji.kanji, "Ollama API");
        if let Err(e) = self.operation_log_repo.save(&operation_log).await {
            tracing::warn!("Failed to save operation log: {}", e);
        }

        tracing::info!("=== Successfully stored kanji: {} with {} examples ===", 
                      saved_kanji.kanji, examples_with_kanji_id.len());

        // If the request took longer than the interval, trigger immediate next fetch
        if elapsed > self.config.fetch_interval() {
            tracing::warn!(
                "API request took {:?}, which is longer than fetch interval {:?}. Consider triggering immediate next fetch.",
                elapsed,
                self.config.fetch_interval()
            );
        }

        Ok(saved_kanji)
    }

    #[allow(dead_code)]
    pub async fn get_kanji_by_level(&self, level: &str) -> Result<Vec<Kanji>> {
        self.kanji_repo.find_by_level(level).await
    }

    #[allow(dead_code)]
    pub async fn get_kanji_with_examples(&self, kanji_id: i32) -> Result<Option<(Kanji, Vec<Example>)>> {
        if let Some(kanji) = self.kanji_repo.find_by_id(kanji_id).await? {
            let examples = self.example_repo.find_by_kanji_id(kanji_id).await?;
            Ok(Some((kanji, examples)))
        } else {
            Ok(None)
        }
    }

    #[allow(dead_code)]
    pub async fn kanji_exists(&self, kanji_char: &str) -> Result<bool> {
        self.kanji_repo.exists(kanji_char).await
    }

    fn create_kanji_from_response(&self, response: &KanjiResponse) -> Result<Kanji> {
        Ok(Kanji::new(
            response.level.clone(),
            response.kanji.clone(),
            response.meanings_ru.clone(),
            response.on_readings.clone(),
            response.kun_readings.clone(),
        ))
    }

    fn create_examples_from_response(&self, response: &KanjiResponse) -> Result<Vec<Example>> {
        let examples = response
            .examples
            .iter()
            .map(|example| {
                Example::new(
                    0, // Will be set when kanji is saved
                    example.jp.clone(),
                    example.kana.clone(),
                    example.ru.clone(),
                )
            })
            .collect();
        
        Ok(examples)
    }
}