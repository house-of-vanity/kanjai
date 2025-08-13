use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize)]
pub struct OllamaRequest {
    pub model: String,
    pub prompt: String,
    pub stream: bool,
}

#[derive(Debug, Deserialize)]
pub struct OllamaResponse {
    #[allow(dead_code)]
    pub model: String,
    #[allow(dead_code)]
    pub created_at: String,
    pub response: String,
    #[allow(dead_code)]
    pub done: bool,
}

#[derive(Debug, Deserialize)]
pub struct KanjiExample {
    pub jp: String,
    pub kana: String,
    pub ru: String,
}

#[derive(Debug, Deserialize)]
pub struct KanjiResponse {
    pub level: String,
    pub kanji: String,
    pub meanings_ru: Vec<String>,
    pub on_readings: Vec<String>,
    pub kun_readings: Vec<String>,
    pub examples: Vec<KanjiExample>,
}

pub struct ApiClient {
    client: Client,
}

impl ApiClient {
    pub fn new(timeout: Duration) -> Result<Self> {
        let client = Client::builder()
            .timeout(timeout)
            .connect_timeout(Duration::from_secs(30)) // Отдельный таймаут для подключения
            .build()?;
        
        Ok(Self { client })
    }

    pub async fn fetch_kanji(
        &self,
        ollama_endpoint: &str,
        model_name: &str,
        level: &str,
        avoid_kanji: &[String],
    ) -> Result<KanjiResponse> {
        let prompt = if avoid_kanji.is_empty() {
            level.to_string()
        } else {
            format!("{},avoid:{{{}}}", level, avoid_kanji.join(","))
        };

        let request = OllamaRequest {
            model: model_name.to_string(),
            prompt: prompt.clone(),
            stream: false,
        };

        tracing::info!("=== Preparing Ollama API request ===");
        tracing::info!("Endpoint: {}/api/generate", ollama_endpoint);
        tracing::info!("Model: {}", model_name);
        tracing::info!("Prompt: {}", prompt);
        tracing::info!("Request body: {}", serde_json::to_string_pretty(&request).unwrap_or_else(|_| "Failed to serialize".to_string()));
        
        let endpoint = format!("{}/api/generate", ollama_endpoint);
        
        tracing::info!("Sending HTTP POST request to {}...", endpoint);
        let start_time = std::time::Instant::now();
        
        let response = self
            .client
            .post(&endpoint)
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    tracing::error!("Request timed out. Current timeout setting may be too low.");
                    anyhow::anyhow!("Request to Ollama API timed out. Try increasing KANJAI_REQUEST_TIMEOUT_SECONDS")
                } else if e.is_connect() {
                    tracing::error!("Failed to connect to Ollama server at {}", endpoint);
                    anyhow::anyhow!("Cannot connect to Ollama server. Check KANJAI_OLLAMA_ENDPOINT and ensure Ollama is running")
                } else {
                    tracing::error!("Network error: {}", e);
                    anyhow::anyhow!("Network error: {}", e)
                }
            })?;

        let request_duration = start_time.elapsed();
        tracing::info!("HTTP request completed in {:?}", request_duration);
        
        let status = response.status();
        tracing::info!("Response status: {}", status);

        if !status.is_success() {
            let error_body = response.text().await.unwrap_or_else(|_| "Unable to read error body".to_string());
            tracing::error!("Ollama API error response body: {}", error_body);
            anyhow::bail!("Ollama API request failed with status: {}", status);
        }

        tracing::debug!("Reading response body...");
        let ollama_response: OllamaResponse = response.json().await?;
        
        tracing::info!("Raw Ollama response length: {} chars", ollama_response.response.len());
        tracing::debug!("Raw Ollama response: {}", ollama_response.response);
        
        // Parse JSON from Ollama response
        tracing::debug!("Parsing JSON from Ollama response...");
        let kanji_response: KanjiResponse = serde_json::from_str(&ollama_response.response)
            .map_err(|e| {
                tracing::error!("JSON parsing failed. Raw response: {}", ollama_response.response);
                anyhow::anyhow!("Failed to parse Ollama response as JSON: {}", e)
            })?;
        
        tracing::info!("=== Successfully parsed kanji response ===");
        tracing::info!("Kanji: {}", kanji_response.kanji);
        tracing::info!("Level: {}", kanji_response.level);
        tracing::info!("Meanings: {:?}", kanji_response.meanings_ru);
        tracing::info!("On readings: {:?}", kanji_response.on_readings);
        tracing::info!("Kun readings: {:?}", kanji_response.kun_readings);
        tracing::info!("Examples count: {}", kanji_response.examples.len());
        
        Ok(kanji_response)
    }
}