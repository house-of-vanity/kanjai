use arc_swap::ArcSwap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    // Static configuration (не изменяется в рантайме)
    pub database_url: String,
    
    // Dynamic configuration (может изменяться в рантайме)
    pub dynamic: DynamicConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DynamicConfig {
    pub ollama_endpoint: String,
    pub model_name: String,
    pub fetch_interval_minutes: u64,
    pub request_timeout_seconds: u64,
    pub scheduler_enabled: bool,
    pub web_server_host: String,
    pub web_server_port: u16,
}

pub struct ConfigManager {
    static_config: Config,
    dynamic_config: Arc<ArcSwap<DynamicConfig>>,
}

impl ConfigManager {
    pub fn new() -> anyhow::Result<Self> {
        let config = Self::load_from_env()?;
        let dynamic_config = Arc::new(ArcSwap::from_pointee(config.dynamic.clone()));
        
        Ok(Self {
            static_config: config,
            dynamic_config,
        })
    }
    
    fn load_from_env() -> anyhow::Result<Config> {
        dotenvy::dotenv().ok();
        
        let database_url = std::env::var("KANJAI_DATABASE_URL")
            .map_err(|_| anyhow::anyhow!("KANJAI_DATABASE_URL is required"))?;
            
        let ollama_endpoint = std::env::var("KANJAI_OLLAMA_ENDPOINT")
            .unwrap_or_else(|_| "http://localhost:11434".to_string());
            
        let model_name = std::env::var("KANJAI_MODEL_NAME")
            .unwrap_or_else(|_| "jlpt-kanji".to_string());
            
        let fetch_interval_minutes = std::env::var("KANJAI_FETCH_INTERVAL_MINUTES")
            .unwrap_or_else(|_| "10".to_string())
            .parse::<u64>()
            .unwrap_or(10);
            
        let request_timeout_seconds = std::env::var("KANJAI_REQUEST_TIMEOUT_SECONDS")
            .unwrap_or_else(|_| "1200".to_string())  // Увеличиваем до 20 минут
            .parse::<u64>()
            .unwrap_or(1200);
            
        let scheduler_enabled = std::env::var("KANJAI_SCHEDULER_ENABLED")
            .unwrap_or_else(|_| "true".to_string())
            .parse::<bool>()
            .unwrap_or(true);
            
        let web_server_host = std::env::var("KANJAI_WEB_SERVER_HOST")
            .unwrap_or_else(|_| "0.0.0.0".to_string());
            
        let web_server_port = std::env::var("KANJAI_WEB_SERVER_PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .unwrap_or(3000);
        
        Ok(Config {
            database_url,
            dynamic: DynamicConfig {
                ollama_endpoint,
                model_name,
                fetch_interval_minutes,
                request_timeout_seconds,
                scheduler_enabled,
                web_server_host,
                web_server_port,
            },
        })
    }
    
    // Getters for static config
    pub fn database_url(&self) -> &str {
        &self.static_config.database_url
    }
    
    // Getters for dynamic config
    pub fn ollama_endpoint(&self) -> String {
        self.dynamic_config.load().ollama_endpoint.clone()
    }
    
    pub fn model_name(&self) -> String {
        self.dynamic_config.load().model_name.clone()
    }
    
    pub fn fetch_interval(&self) -> Duration {
        let minutes = self.dynamic_config.load().fetch_interval_minutes;
        Duration::from_secs(minutes * 60)
    }
    
    pub fn request_timeout(&self) -> Duration {
        let seconds = self.dynamic_config.load().request_timeout_seconds;
        Duration::from_secs(seconds)
    }
    
    pub fn scheduler_enabled(&self) -> bool {
        self.dynamic_config.load().scheduler_enabled
    }
    
    pub fn web_server_host(&self) -> String {
        self.dynamic_config.load().web_server_host.clone()
    }
    
    pub fn web_server_port(&self) -> u16 {
        self.dynamic_config.load().web_server_port
    }
    
    // Update dynamic config
    #[allow(dead_code)]
    pub fn update_dynamic_config(&self, new_config: DynamicConfig) {
        self.dynamic_config.store(Arc::new(new_config));
    }
    
    // Get a reference to dynamic config for watching changes
    #[allow(dead_code)]
    pub fn dynamic_config_ref(&self) -> Arc<ArcSwap<DynamicConfig>> {
        self.dynamic_config.clone()
    }
}