use crate::domain::entities::Kanji;
use async_trait::async_trait;
use anyhow::Result;

#[async_trait]
pub trait KanjiRepository: Send + Sync {
    #[allow(dead_code)]
    async fn find_by_id(&self, id: i32) -> Result<Option<Kanji>>;
    #[allow(dead_code)]
    async fn find_by_kanji(&self, kanji: &str) -> Result<Option<Kanji>>;
    #[allow(dead_code)]
    async fn find_by_level(&self, level: &str) -> Result<Vec<Kanji>>;
    async fn list_all_kanji_chars(&self) -> Result<Vec<String>>;
    async fn save(&self, kanji: &Kanji) -> Result<Kanji>;
    #[allow(dead_code)]
    async fn delete(&self, id: i32) -> Result<()>;
    #[allow(dead_code)]
    async fn exists(&self, kanji: &str) -> Result<bool>;
}