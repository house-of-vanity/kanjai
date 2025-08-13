use crate::infrastructure::web::app_state::AppState;
use crate::config::DynamicConfig;
use crate::domain::entities::{Kanji, Example, OperationLog};
use askama::Template;
use askama_axum::IntoResponse;
use axum::{
    extract::{State, Path, Query},
    Json,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};

#[derive(Template)]
#[template(path = "admin.html")]
struct AdminTemplate {
    // Configuration
    ollama_endpoint: String,
    model_name: String,
    fetch_interval_minutes: u64,
    request_timeout_seconds: u64,
    database_url: String,
    web_server_host: String,
    web_server_port: u16,
    
    // Status
    scheduler_enabled: bool,
    total_kanji: usize,
    last_update: String,
    
    // Kanji data with pagination
    kanji_list: Vec<KanjiDisplay>,
    current_page: usize,
    total_pages: usize,
    per_page: usize,
    
    // Recent operation logs
    recent_logs: Vec<OperationLogDisplayWithKanji>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct KanjiDisplay {
    pub id: i32,
    pub kanji: String,
    pub level: String,
    pub meanings_ru: String,
    pub on_readings: String,
    pub kun_readings: String,
    pub examples_count: usize,
    pub created_at: String,
}

pub async fn admin_page(
    State(state): State<AppState>,
    Query(params): Query<AdminPageParams>,
) -> impl IntoResponse {
    // Get configuration
    let config = &state.config;
    
    // Pagination settings
    const PER_PAGE: usize = 20;
    let current_page = params.page.unwrap_or(1).max(1);
    
    // Get all kanji from database by checking different levels
    let all_kanji = get_all_kanji_from_db(&state).await;
    let total_kanji = all_kanji.len();
    let total_pages = (total_kanji + PER_PAGE - 1) / PER_PAGE;
    
    // Calculate pagination bounds
    let start = (current_page - 1) * PER_PAGE;
    let end = (start + PER_PAGE).min(total_kanji);
    
    // Get kanji for current page
    let kanji_list = if start < total_kanji {
        all_kanji[start..end].to_vec()
    } else {
        Vec::new()
    };
    
    // Get last update time (newest kanji creation time)
    let last_update = if let Some(newest) = all_kanji.first() {
        newest.created_at.clone()
    } else {
        "Never".to_string()
    };
    
    // Get recent operation logs
    let recent_logs = get_recent_operation_logs(&state).await;
    
    let template = AdminTemplate {
        // Configuration
        ollama_endpoint: config.ollama_endpoint(),
        model_name: config.model_name(),
        fetch_interval_minutes: config.fetch_interval().as_secs() / 60,
        request_timeout_seconds: config.request_timeout().as_secs(),
        database_url: mask_database_url(config.database_url()),
        web_server_host: config.web_server_host(),
        web_server_port: config.web_server_port(),
        
        // Status
        scheduler_enabled: config.scheduler_enabled(),
        total_kanji,
        last_update,
        
        // Data with pagination
        kanji_list,
        current_page,
        total_pages,
        per_page: PER_PAGE,
        
        // Recent logs
        recent_logs,
    };
    
    template
}

#[derive(Template)]
#[template(path = "learning.html")]
struct LearningTemplate;

pub async fn learning_page() -> impl IntoResponse {
    LearningTemplate
}

#[derive(Template)]
#[template(path = "kanji_edit.html")]
struct KanjiEditTemplate {
    kanji: KanjiEditData,
    examples: Vec<ExampleEditData>,
    operation_logs: Vec<OperationLogDisplay>,
}

#[derive(Serialize, Deserialize)]
pub struct KanjiEditData {
    pub id: i32,
    pub kanji: String,
    pub level: String,
    pub meanings_ru: String,
    pub on_readings: String,
    pub kun_readings: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct ExampleEditData {
    pub id: i32,
    pub jp: String,
    pub kana: String,
    pub ru: String,
}

#[derive(Serialize, Deserialize)]
pub struct OperationLogDisplay {
    pub id: i32,
    pub operation_type: String,
    pub description: String,
    pub metadata: Option<String>,
    pub created_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct OperationLogDisplayWithKanji {
    pub id: i32,
    pub kanji_id: i32,
    pub kanji_char: String,
    pub operation_type: String,
    pub description: String,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct AdminPageParams {
    pub page: Option<usize>,
}

pub async fn kanji_edit_page(
    State(state): State<AppState>,
    Path(kanji_id): Path<i32>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    // Get kanji by ID
    let kanji = match state.kanji_repo.find_by_id(kanji_id).await {
        Ok(Some(kanji)) => kanji,
        Ok(None) => {
            return Err((StatusCode::NOT_FOUND, "Kanji not found".to_string()));
        }
        Err(e) => {
            tracing::error!("Failed to fetch kanji {}: {}", kanji_id, e);
            return Err((StatusCode::INTERNAL_SERVER_ERROR, "Database error".to_string()));
        }
    };
    
    // Get examples for this kanji
    let examples = match state.example_repo.find_by_kanji_id(kanji_id).await {
        Ok(examples) => examples,
        Err(e) => {
            tracing::error!("Failed to fetch examples for kanji {}: {}", kanji_id, e);
            Vec::new()
        }
    };
    
    let kanji_edit_data = KanjiEditData {
        id: kanji.id,
        kanji: kanji.kanji,
        level: kanji.level,
        meanings_ru: kanji.meanings_ru.join(", "),
        on_readings: kanji.on_readings.join(", "),
        kun_readings: kanji.kun_readings.join(", "),
        created_at: kanji.created_at.format("%Y-%m-%d %H:%M:%S").to_string(),
        updated_at: kanji.updated_at.format("%Y-%m-%d %H:%M:%S").to_string(),
    };
    
    let examples_edit_data: Vec<ExampleEditData> = examples.into_iter().map(|e| ExampleEditData {
        id: e.id,
        jp: e.jp,
        kana: e.kana,
        ru: e.ru,
    }).collect();
    
    // Get operation logs for this kanji
    let operation_logs = match state.operation_log_repo.find_by_kanji_id(kanji_id).await {
        Ok(logs) => logs,
        Err(e) => {
            tracing::error!("Failed to fetch operation logs for kanji {}: {}", kanji_id, e);
            Vec::new()
        }
    };
    
    let operation_logs_display: Vec<OperationLogDisplay> = operation_logs.into_iter().map(|log| OperationLogDisplay {
        id: log.id,
        operation_type: log.operation_type,
        description: log.description,
        metadata: log.metadata,
        created_at: log.created_at.format("%Y-%m-%d %H:%M:%S").to_string(),
    }).collect();
    
    let template = KanjiEditTemplate {
        kanji: kanji_edit_data,
        examples: examples_edit_data,
        operation_logs: operation_logs_display,
    };
    
    Ok(template)
}

pub async fn api_kanji_list(State(state): State<AppState>) -> Result<Json<Vec<KanjiDisplay>>, String> {
    let kanji_list = get_all_kanji_from_db(&state).await;
    Ok(Json(kanji_list))
}

#[derive(Serialize)]
pub struct StatusResponse {
    pub scheduler_enabled: bool,
    pub total_kanji: usize,
    pub last_update: String,
    pub config: ConfigResponse,
}

#[derive(Serialize)]
pub struct ConfigResponse {
    pub ollama_endpoint: String,
    pub model_name: String,
    pub fetch_interval_minutes: u64,
    pub request_timeout_seconds: u64,
}

pub async fn api_status(State(state): State<AppState>) -> Result<Json<StatusResponse>, String> {
    let config = &state.config;
    
    let kanji_list = get_all_kanji_from_db(&state).await;
    let total_kanji = kanji_list.len();
    
    // Get last update time
    let last_update = if let Some(newest) = kanji_list.first() {
        newest.created_at.clone()
    } else {
        "Never".to_string()
    };
    
    let status = StatusResponse {
        scheduler_enabled: config.scheduler_enabled(),
        total_kanji,
        last_update,
        config: ConfigResponse {
            ollama_endpoint: config.ollama_endpoint(),
            model_name: config.model_name(),
            fetch_interval_minutes: config.fetch_interval().as_secs() / 60,
            request_timeout_seconds: config.request_timeout().as_secs(),
        },
    };
    
    Ok(Json(status))
}

#[derive(Deserialize)]
pub struct ConfigUpdateRequest {
    pub ollama_endpoint: String,
    pub model_name: String,
    pub fetch_interval_minutes: u64,
    pub request_timeout_seconds: u64,
    pub scheduler_enabled: bool,
    pub web_server_host: String,
    pub web_server_port: u16,
}

#[derive(Serialize)]
pub struct ConfigUpdateResponse {
    pub success: bool,
    pub message: String,
}

pub async fn update_config(
    State(state): State<AppState>,
    Json(request): Json<ConfigUpdateRequest>,
) -> Result<Json<ConfigUpdateResponse>, (StatusCode, Json<ConfigUpdateResponse>)> {
    // Validate input
    if request.ollama_endpoint.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ConfigUpdateResponse {
                success: false,
                message: "Ollama endpoint cannot be empty".to_string(),
            }),
        ));
    }
    
    if request.model_name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ConfigUpdateResponse {
                success: false,
                message: "Model name cannot be empty".to_string(),
            }),
        ));
    }
    
    if request.fetch_interval_minutes == 0 || request.fetch_interval_minutes > 1440 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ConfigUpdateResponse {
                success: false,
                message: "Fetch interval must be between 1 and 1440 minutes".to_string(),
            }),
        ));
    }
    
    if request.request_timeout_seconds < 30 || request.request_timeout_seconds > 3600 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ConfigUpdateResponse {
                success: false,
                message: "Request timeout must be between 30 and 3600 seconds".to_string(),
            }),
        ));
    }
    
    // Log the changes
    tracing::info!("🔧 Configuration updated via web interface");
    tracing::info!("   Ollama Endpoint: {}", request.ollama_endpoint);
    tracing::info!("   Model Name: {}", request.model_name);
    tracing::info!("   Fetch Interval: {} minutes", request.fetch_interval_minutes);
    tracing::info!("   Request Timeout: {} seconds", request.request_timeout_seconds);
    tracing::info!("   Scheduler Enabled: {}", request.scheduler_enabled);
    
    // Create new dynamic config
    let new_config = DynamicConfig {
        ollama_endpoint: request.ollama_endpoint,
        model_name: request.model_name,
        fetch_interval_minutes: request.fetch_interval_minutes,
        request_timeout_seconds: request.request_timeout_seconds,
        scheduler_enabled: request.scheduler_enabled,
        web_server_host: request.web_server_host,
        web_server_port: request.web_server_port,
    };
    
    // Update configuration
    state.config.update_dynamic_config(new_config);
    
    Ok(Json(ConfigUpdateResponse {
        success: true,
        message: "Configuration updated successfully".to_string(),
    }))
}

#[derive(Deserialize)]
pub struct KanjiUpdateRequest {
    pub id: i32,
    pub kanji: String,
    pub level: String,
    pub meanings_ru: Vec<String>,
    pub on_readings: Vec<String>,
    pub kun_readings: Vec<String>,
    pub examples: Vec<ExampleUpdateRequest>,
}

#[derive(Deserialize)]
pub struct ExampleUpdateRequest {
    #[allow(dead_code)]
    pub id: Option<i32>, // None for new examples
    pub jp: String,
    pub kana: String,
    pub ru: String,
}

#[derive(Serialize)]
pub struct KanjiUpdateResponse {
    pub success: bool,
    pub message: String,
}

pub async fn update_kanji(
    State(state): State<AppState>,
    Path(kanji_id): Path<i32>,
    Json(request): Json<KanjiUpdateRequest>,
) -> Result<Json<KanjiUpdateResponse>, (StatusCode, Json<KanjiUpdateResponse>)> {
    // Validate request
    if request.id != kanji_id {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(KanjiUpdateResponse {
                success: false,
                message: "Kanji ID mismatch".to_string(),
            }),
        ));
    }
    
    if request.kanji.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(KanjiUpdateResponse {
                success: false,
                message: "Kanji character cannot be empty".to_string(),
            }),
        ));
    }
    
    // Get existing kanji
    let mut existing_kanji = match state.kanji_repo.find_by_id(kanji_id).await {
        Ok(Some(kanji)) => kanji,
        Ok(None) => {
            return Err((
                StatusCode::NOT_FOUND,
                Json(KanjiUpdateResponse {
                    success: false,
                    message: "Kanji not found".to_string(),
                }),
            ));
        }
        Err(e) => {
            tracing::error!("Failed to fetch kanji {}: {}", kanji_id, e);
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(KanjiUpdateResponse {
                    success: false,
                    message: "Database error".to_string(),
                }),
            ));
        }
    };
    
    // Update kanji fields
    existing_kanji.kanji = request.kanji;
    existing_kanji.level = request.level;
    existing_kanji.meanings_ru = request.meanings_ru;
    existing_kanji.on_readings = request.on_readings;
    existing_kanji.kun_readings = request.kun_readings;
    existing_kanji.updated_at = chrono::Utc::now().into();
    
    // Save updated kanji
    let updated_kanji = match state.kanji_repo.save(&existing_kanji).await {
        Ok(kanji) => kanji,
        Err(e) => {
            tracing::error!("Failed to update kanji {}: {}", kanji_id, e);
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(KanjiUpdateResponse {
                    success: false,
                    message: "Failed to update kanji".to_string(),
                }),
            ));
        }
    };
    
    // Handle examples - delete all existing and create new ones
    // First, get existing examples to delete them
    let existing_examples = match state.example_repo.find_by_kanji_id(kanji_id).await {
        Ok(examples) => examples,
        Err(e) => {
            tracing::error!("Failed to fetch existing examples for kanji {}: {}", kanji_id, e);
            Vec::new()
        }
    };
    
    // Delete existing examples (we'll recreate them)
    for example in existing_examples {
        if let Err(e) = state.example_repo.delete(example.id).await {
            tracing::warn!("Failed to delete example {}: {}", example.id, e);
        }
    }
    
    // Create new examples
    let new_examples: Vec<Example> = request.examples.into_iter().map(|ex| {
        Example::new(kanji_id, ex.jp, ex.kana, ex.ru)
    }).collect();
    
    if !new_examples.is_empty() {
        if let Err(e) = state.example_repo.save_many(&new_examples).await {
            tracing::error!("Failed to save examples for kanji {}: {}", kanji_id, e);
            // Don't fail the entire request if examples fail
        }
    }
    
    // Create operation log for kanji update
    let operation_log = OperationLog::kanji_updated(kanji_id, &updated_kanji.kanji, None);
    if let Err(e) = state.operation_log_repo.save(&operation_log).await {
        tracing::warn!("Failed to save operation log for kanji update: {}", e);
    }

    tracing::info!("🔧 Kanji {} updated via web interface: {}", kanji_id, updated_kanji.kanji);
    
    Ok(Json(KanjiUpdateResponse {
        success: true,
        message: "Kanji updated successfully".to_string(),
    }))
}

pub async fn delete_kanji(
    State(state): State<AppState>,
    Path(kanji_id): Path<i32>,
) -> Result<Json<KanjiUpdateResponse>, (StatusCode, Json<KanjiUpdateResponse>)> {
    // Check if kanji exists and get its character for logging
    let kanji_char = match state.kanji_repo.find_by_id(kanji_id).await {
        Ok(Some(kanji)) => kanji.kanji,
        Ok(None) => {
            return Err((
                StatusCode::NOT_FOUND,
                Json(KanjiUpdateResponse {
                    success: false,
                    message: "Kanji not found".to_string(),
                }),
            ));
        }
        Err(e) => {
            tracing::error!("Failed to fetch kanji {}: {}", kanji_id, e);
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(KanjiUpdateResponse {
                    success: false,
                    message: "Database error".to_string(),
                }),
            ));
        }
    };

    // Create operation log before deletion
    let operation_log = OperationLog::kanji_deleted(kanji_id, &kanji_char);
    if let Err(e) = state.operation_log_repo.save(&operation_log).await {
        tracing::warn!("Failed to save operation log for kanji deletion: {}", e);
    }
    
    // Delete examples first (foreign key constraint)
    let existing_examples = match state.example_repo.find_by_kanji_id(kanji_id).await {
        Ok(examples) => examples,
        Err(e) => {
            tracing::error!("Failed to fetch examples for kanji {}: {}", kanji_id, e);
            Vec::new()
        }
    };
    
    for example in existing_examples {
        if let Err(e) = state.example_repo.delete(example.id).await {
            tracing::error!("Failed to delete example {}: {}", example.id, e);
        }
    }
    
    // Delete kanji
    if let Err(e) = state.kanji_repo.delete(kanji_id).await {
        tracing::error!("Failed to delete kanji {}: {}", kanji_id, e);
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(KanjiUpdateResponse {
                success: false,
                message: "Failed to delete kanji".to_string(),
            }),
        ));
    }
    
    tracing::info!("🗑️ Kanji {} deleted via web interface", kanji_char);
    
    Ok(Json(KanjiUpdateResponse {
        success: true,
        message: "Kanji deleted successfully".to_string(),
    }))
}

#[derive(Deserialize)]
pub struct RandomKanjiQuery {
    pub level: Option<String>,
}

#[derive(Serialize)]
pub struct RandomKanjiResponse {
    pub id: i32,
    pub kanji: String,
    pub level: String,
    pub meanings_ru: Vec<String>,
    pub on_readings: Vec<String>,
    pub kun_readings: Vec<String>,
    pub examples: Vec<ExampleResponse>,
}

#[derive(Serialize)]
pub struct ExampleResponse {
    pub jp: String,
    pub kana: String,
    pub ru: String,
}

pub async fn random_kanji(
    State(state): State<AppState>,
    Query(query): Query<RandomKanjiQuery>,
) -> Result<Json<RandomKanjiResponse>, (StatusCode, String)> {
    use rand::seq::SliceRandom;
    
    // Get kanji based on level filter
    let kanji_list = if let Some(level) = query.level {
        match state.kanji_repo.find_by_level(&level).await {
            Ok(kanji) => kanji,
            Err(e) => {
                tracing::error!("Failed to fetch kanji for level {}: {}", level, e);
                return Err((StatusCode::INTERNAL_SERVER_ERROR, "Database error".to_string()));
            }
        }
    } else {
        // Get all kanji from all levels
        get_all_kanji_from_repository(&state).await.unwrap_or_default()
    };
    
    if kanji_list.is_empty() {
        return Err((StatusCode::NOT_FOUND, "No kanji found".to_string()));
    }
    
    // Select random kanji
    let random_kanji = kanji_list.choose(&mut rand::thread_rng()).unwrap();
    
    // Get examples for this kanji
    let examples = match state.example_repo.find_by_kanji_id(random_kanji.id).await {
        Ok(examples) => examples.into_iter().map(|e| ExampleResponse {
            jp: e.jp,
            kana: e.kana,
            ru: e.ru,
        }).collect(),
        Err(e) => {
            tracing::error!("Failed to fetch examples for kanji {}: {}", random_kanji.id, e);
            Vec::new()
        }
    };
    
    let response = RandomKanjiResponse {
        id: random_kanji.id,
        kanji: random_kanji.kanji.clone(),
        level: random_kanji.level.clone(),
        meanings_ru: random_kanji.meanings_ru.clone(),
        on_readings: random_kanji.on_readings.clone(),
        kun_readings: random_kanji.kun_readings.clone(),
        examples,
    };
    
    Ok(Json(response))
}

// Helper function to get all kanji from repository for random selection
async fn get_all_kanji_from_repository(state: &AppState) -> anyhow::Result<Vec<Kanji>> {
    let levels = ["N5", "N4", "N3", "N2", "N1"];
    let mut all_kanji = Vec::new();
    
    for level in levels {
        if let Ok(kanji_for_level) = state.kanji_repo.find_by_level(level).await {
            all_kanji.extend(kanji_for_level);
        }
    }
    
    Ok(all_kanji)
}

// Helper function to get all kanji from database
async fn get_all_kanji_from_db(state: &AppState) -> Vec<KanjiDisplay> {
    // Try different levels and combine results
    let levels = ["N5", "N4", "N3", "N2", "N1"];
    let mut all_kanji = Vec::new();
    
    for level in levels {
        if let Ok(kanji_for_level) = state.kanji_repo.find_by_level(level).await {
            all_kanji.extend(kanji_for_level);
        }
    }
    
    // Sort by creation date, newest first
    all_kanji.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    
    let mut display_list = Vec::new();
    for k in all_kanji {
        // Get examples count for each kanji
        let examples_count = match state.example_repo.find_by_kanji_id(k.id).await {
            Ok(examples) => examples.len(),
            Err(_) => 0,
        };
        
        display_list.push(KanjiDisplay {
            id: k.id,
            kanji: k.kanji,
            level: k.level,
            meanings_ru: k.meanings_ru.join(", "),
            on_readings: k.on_readings.join(", "),
            kun_readings: k.kun_readings.join(", "),
            examples_count,
            created_at: k.created_at.format("%Y-%m-%d %H:%M").to_string(),
        });
    }
    
    display_list
}

// Utility function to mask sensitive parts of database URL
fn mask_database_url(url: &str) -> String {
    if let Some(at_pos) = url.find('@') {
        if let Some(colon_pos) = url[..at_pos].rfind(':') {
            let before_password = &url[..colon_pos + 1];
            let after_at = &url[at_pos..];
            format!("{}***{}", before_password, after_at)
        } else {
            url.to_string()
        }
    } else {
        url.to_string()
    }
}

// Helper function to get recent operation logs with kanji info
async fn get_recent_operation_logs(state: &AppState) -> Vec<OperationLogDisplayWithKanji> {
    const RECENT_LOGS_LIMIT: u64 = 10;
    
    match state.operation_log_repo.find_recent(RECENT_LOGS_LIMIT).await {
        Ok(logs) => {
            let mut result = Vec::new();
            
            for log in logs {
                // Try to get kanji info
                let kanji_char = match state.kanji_repo.find_by_id(log.kanji_id).await {
                    Ok(Some(kanji)) => kanji.kanji,
                    _ => "?".to_string(),
                };
                
                result.push(OperationLogDisplayWithKanji {
                    id: log.id,
                    kanji_id: log.kanji_id,
                    kanji_char,
                    operation_type: log.operation_type,
                    description: log.description,
                    created_at: log.created_at.format("%Y-%m-%d %H:%M").to_string(),
                });
            }
            
            result
        }
        Err(e) => {
            tracing::error!("Failed to fetch recent operation logs: {}", e);
            Vec::new()
        }
    }
}