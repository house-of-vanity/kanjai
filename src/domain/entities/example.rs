use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Example {
    pub id: i32,
    pub kanji_id: i32,
    pub jp: String,
    pub kana: String,
    pub ru: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Example {
    pub fn new(
        kanji_id: i32,
        jp: String,
        kana: String,
        ru: String,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: 0, // Will be set by database
            kanji_id,
            jp,
            kana,
            ru,
            created_at: now,
            updated_at: now,
        }
    }
}