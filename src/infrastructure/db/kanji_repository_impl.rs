use crate::domain::{entities::Kanji, repositories::KanjiRepository};
use crate::infrastructure::db::entities::kanji::{ActiveModel, Entity as KanjiEntity};
use anyhow::Result;
use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
};

pub struct KanjiRepositoryImpl {
    db: DatabaseConnection,
}

impl KanjiRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl KanjiRepository for KanjiRepositoryImpl {
    async fn find_by_id(&self, id: i32) -> Result<Option<Kanji>> {
        let model = KanjiEntity::find_by_id(id).one(&self.db).await?;
        Ok(model.map(Into::into))
    }

    async fn find_by_kanji(&self, kanji: &str) -> Result<Option<Kanji>> {
        let model = KanjiEntity::find()
            .filter(crate::infrastructure::db::entities::kanji::Column::Kanji.eq(kanji))
            .one(&self.db)
            .await?;
        Ok(model.map(Into::into))
    }

    async fn find_by_level(&self, level: &str) -> Result<Vec<Kanji>> {
        let models = KanjiEntity::find()
            .filter(crate::infrastructure::db::entities::kanji::Column::Level.eq(level))
            .all(&self.db)
            .await?;
        Ok(models.into_iter().map(Into::into).collect())
    }

    async fn list_all_kanji_chars(&self) -> Result<Vec<String>> {
        use sea_orm::QuerySelect;
        
        let kanji_chars: Vec<String> = KanjiEntity::find()
            .select_only()
            .column(crate::infrastructure::db::entities::kanji::Column::Kanji)
            .into_tuple()
            .all(&self.db)
            .await?;
        
        Ok(kanji_chars)
    }

    async fn save(&self, kanji: &Kanji) -> Result<Kanji> {
        let active_model: ActiveModel = kanji.clone().into();
        let model = if kanji.id == 0 {
            active_model.insert(&self.db).await?
        } else {
            active_model.update(&self.db).await?
        };
        Ok(model.into())
    }

    async fn delete(&self, id: i32) -> Result<()> {
        KanjiEntity::delete_by_id(id).exec(&self.db).await?;
        Ok(())
    }

    async fn exists(&self, kanji: &str) -> Result<bool> {
        let count = KanjiEntity::find()
            .filter(crate::infrastructure::db::entities::kanji::Column::Kanji.eq(kanji))
            .count(&self.db)
            .await?;
        Ok(count > 0)
    }
}