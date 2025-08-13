use crate::domain::{entities::Example, repositories::ExampleRepository};
use crate::infrastructure::db::entities::example::{ActiveModel, Entity as ExampleEntity};
use anyhow::Result;
use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
};

pub struct ExampleRepositoryImpl {
    db: DatabaseConnection,
}

impl ExampleRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl ExampleRepository for ExampleRepositoryImpl {
    async fn find_by_id(&self, id: i32) -> Result<Option<Example>> {
        let model = ExampleEntity::find_by_id(id).one(&self.db).await?;
        Ok(model.map(Into::into))
    }

    async fn find_by_kanji_id(&self, kanji_id: i32) -> Result<Vec<Example>> {
        let models = ExampleEntity::find()
            .filter(crate::infrastructure::db::entities::example::Column::KanjiId.eq(kanji_id))
            .all(&self.db)
            .await?;
        Ok(models.into_iter().map(Into::into).collect())
    }

    async fn save(&self, example: &Example) -> Result<Example> {
        let active_model: ActiveModel = example.clone().into();
        let model = if example.id == 0 {
            active_model.insert(&self.db).await?
        } else {
            active_model.update(&self.db).await?
        };
        Ok(model.into())
    }

    async fn save_many(&self, examples: &[Example]) -> Result<Vec<Example>> {
        let mut results = Vec::new();
        for example in examples {
            let saved = self.save(example).await?;
            results.push(saved);
        }
        Ok(results)
    }

    async fn delete(&self, id: i32) -> Result<()> {
        ExampleEntity::delete_by_id(id).exec(&self.db).await?;
        Ok(())
    }

    async fn delete_by_kanji_id(&self, kanji_id: i32) -> Result<()> {
        ExampleEntity::delete_many()
            .filter(crate::infrastructure::db::entities::example::Column::KanjiId.eq(kanji_id))
            .exec(&self.db)
            .await?;
        Ok(())
    }
}