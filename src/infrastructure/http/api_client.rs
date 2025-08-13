use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use std::sync::RwLock;
use std::collections::HashMap;

#[derive(Debug, Serialize)]
pub struct OllamaRequest {
    pub model: String,
    pub prompt: String,
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<Vec<i32>>,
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
    #[serde(default)]
    pub context: Option<Vec<i32>>,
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
    context_cache: RwLock<HashMap<String, (Vec<i32>, std::time::Instant)>>,
}

impl ApiClient {
    pub fn new(timeout: Duration) -> Result<Self> {
        let client = Client::builder()
            .timeout(timeout)
            .connect_timeout(Duration::from_secs(30)) // Отдельный таймаут для подключения
            .build()?;
        
        Ok(Self { 
            client,
            context_cache: RwLock::new(HashMap::new()),
        })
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

        // Try to get cached context for this model
        let cached_context = self.get_cached_context(model_name);
        
        let request = OllamaRequest {
            model: model_name.to_string(),
            prompt: prompt.clone(),
            stream: false,
            context: cached_context,
        };

        tracing::info!("=== Preparing Ollama API request ===");
        tracing::info!("Endpoint: {}/api/generate", ollama_endpoint);
        tracing::info!("Model: {}", model_name);
        tracing::info!("Prompt: {}", prompt);
        if request.context.is_some() {
            tracing::info!("Using cached context (size: {} tokens)", request.context.as_ref().unwrap().len());
        } else {
            tracing::info!("No cached context available, sending fresh request");
        }
        // Don't log full request body as context can be very large
        tracing::debug!("Request contains {} fields", if request.context.is_some() { "prompt, model, stream, context" } else { "prompt, model, stream" });
        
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
        let response_text = response.text().await?;
        tracing::info!("Got response from Ollama, length: {} chars", response_text.len());
        // Don't log full response as it contains large context array
        tracing::debug!("Parsing response...");
        
        let ollama_response: OllamaResponse = serde_json::from_str(&response_text)
            .map_err(|e| {
                tracing::error!("Failed to parse Ollama response. Error: {}", e);
                // Only log first 500 chars to avoid huge context dumps
                tracing::error!("Response preview (first 500 chars): {}", &response_text.chars().take(500).collect::<String>());
                anyhow::anyhow!("Failed to parse Ollama response: {}", e)
            })?;
        
        tracing::info!("Successfully parsed OllamaResponse");
        tracing::info!("Response field length: {} chars", ollama_response.response.len());
        tracing::debug!("Response field content: {}", ollama_response.response);
        
        // Cache the context if present
        if let Some(context) = &ollama_response.context {
            self.cache_context(model_name, context.clone());
            tracing::info!("Cached context for model {} (size: {} tokens)", model_name, context.len());
        } else {
            tracing::info!("No context in response to cache");
        }
        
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
    
    fn get_cached_context(&self, model_name: &str) -> Option<Vec<i32>> {
        const CONTEXT_TTL_SECS: u64 = 300; // 5 minutes TTL
        
        let cache = self.context_cache.read().ok()?;
        if let Some((context, timestamp)) = cache.get(model_name) {
            if timestamp.elapsed().as_secs() < CONTEXT_TTL_SECS {
                tracing::debug!("Using cached context for model {} (age: {:?})", model_name, timestamp.elapsed());
                return Some(context.clone());
            }
        }
        None
    }
    
    fn cache_context(&self, model_name: &str, context: Vec<i32>) {
        if let Ok(mut cache) = self.context_cache.write() {
            cache.insert(model_name.to_string(), (context, std::time::Instant::now()));
            
            // Clean up old entries
            const MAX_CACHE_SIZE: usize = 10;
            if cache.len() > MAX_CACHE_SIZE {
                let mut entries: Vec<_> = cache.iter()
                    .map(|(k, (_, t))| (k.clone(), *t))
                    .collect();
                entries.sort_by_key(|(_, t)| *t);
                
                // Remove oldest entries
                for (key, _) in entries.iter().take(cache.len() - MAX_CACHE_SIZE) {
                    cache.remove(key);
                }
            }
        }
    }
}