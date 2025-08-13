use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kanji {
    pub id: i32,
    pub level: String,
    pub kanji: String,
    pub meanings_ru: Vec<String>,
    pub on_readings: Vec<String>,
    pub kun_readings: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Kanji {
    pub fn new(
        level: String,
        kanji: String,
        meanings_ru: Vec<String>,
        on_readings: Vec<String>,
        kun_readings: Vec<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: 0, // Will be set by database
            level,
            kanji,
            meanings_ru,
            on_readings,
            kun_readings,
            created_at: now,
            updated_at: now,
        }
    }
}