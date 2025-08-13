use crate::domain::entities::Example;
use async_trait::async_trait;
use anyhow::Result;

#[async_trait]
pub trait ExampleRepository: Send + Sync {
    #[allow(dead_code)]
    async fn find_by_id(&self, id: i32) -> Result<Option<Example>>;
    #[allow(dead_code)]
    async fn find_by_kanji_id(&self, kanji_id: i32) -> Result<Vec<Example>>;
    async fn save(&self, example: &Example) -> Result<Example>;
    async fn save_many(&self, examples: &[Example]) -> Result<Vec<Example>>;
    #[allow(dead_code)]
    async fn delete(&self, id: i32) -> Result<()>;
    #[allow(dead_code)]
    async fn delete_by_kanji_id(&self, kanji_id: i32) -> Result<()>;
}