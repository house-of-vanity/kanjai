use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationLog {
    pub id: i32,
    pub kanji_id: i32,
    pub operation_type: String,
    pub description: String,
    pub metadata: Option<String>, // JSON для дополнительных данных
    pub created_at: DateTime<Utc>,
}

impl OperationLog {
    #[allow(dead_code)]
    pub fn new(
        kanji_id: i32,
        operation_type: String,
        description: String,
        metadata: Option<String>,
    ) -> Self {
        Self {
            id: 0, // Будет установлен базой данных
            kanji_id,
            operation_type,
            description,
            metadata,
            created_at: Utc::now(),
        }
    }

    // Предустановленные типы операций
    #[allow(dead_code)]
    pub fn kanji_created(kanji_id: i32, kanji_char: &str) -> Self {
        Self::new(
            kanji_id,
            "kanji_created".to_string(),
            format!("Kanji '{}' was created", kanji_char),
            None,
        )
    }

    #[allow(dead_code)]
    pub fn kanji_updated(kanji_id: i32, kanji_char: &str, changes: Option<String>) -> Self {
        Self::new(
            kanji_id,
            "kanji_updated".to_string(),
            format!("Kanji '{}' was updated", kanji_char),
            changes,
        )
    }

    #[allow(dead_code)]
    pub fn kanji_deleted(kanji_id: i32, kanji_char: &str) -> Self {
        Self::new(
            kanji_id,
            "kanji_deleted".to_string(),
            format!("Kanji '{}' was deleted", kanji_char),
            None,
        )
    }

    #[allow(dead_code)]
    pub fn examples_updated(kanji_id: i32, kanji_char: &str, examples_count: usize) -> Self {
        Self::new(
            kanji_id,
            "examples_updated".to_string(),
            format!("Examples for kanji '{}' were updated ({} examples)", kanji_char, examples_count),
            Some(format!(r#"{{"examples_count": {}}}"#, examples_count)),
        )
    }

    #[allow(dead_code)]
    pub fn api_fetch(kanji_id: i32, kanji_char: &str, source: &str) -> Self {
        Self::new(
            kanji_id,
            "api_fetch".to_string(),
            format!("Kanji '{}' was fetched from API", kanji_char),
            Some(format!(r#"{{"source": "{}"}}"#, source)),
        )
    }
}