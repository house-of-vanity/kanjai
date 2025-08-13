use crate::domain::{entities::OperationLog, repositories::OperationLogRepository};
use crate::infrastructure::db::entities;
use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect};

pub struct OperationLogRepositoryImpl {
    db: DatabaseConnection,
}

impl OperationLogRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl OperationLogRepository for OperationLogRepositoryImpl {
    async fn save(&self, operation_log: &OperationLog) -> anyhow::Result<OperationLog> {
        let active_model: entities::operation_log::ActiveModel = operation_log.clone().into();
        let model = active_model.insert(&self.db).await?;
        Ok(model.into())
    }

    async fn save_many(&self, operation_logs: &[OperationLog]) -> anyhow::Result<Vec<OperationLog>> {
        let mut results = Vec::new();
        
        for log in operation_logs {
            let active_model: entities::operation_log::ActiveModel = log.clone().into();
            let model = active_model.insert(&self.db).await?;
            results.push(model.into());
        }
        
        Ok(results)
    }

    async fn find_by_id(&self, id: i32) -> anyhow::Result<Option<OperationLog>> {
        let model = entities::operation_log::Entity::find_by_id(id)
            .one(&self.db)
            .await?;
        
        Ok(model.map(|m| m.into()))
    }

    async fn find_by_kanji_id(&self, kanji_id: i32) -> anyhow::Result<Vec<OperationLog>> {
        let models = entities::operation_log::Entity::find()
            .filter(entities::operation_log::Column::KanjiId.eq(kanji_id))
            .order_by_desc(entities::operation_log::Column::CreatedAt)
            .all(&self.db)
            .await?;
        
        Ok(models.into_iter().map(|model| model.into()).collect())
    }

    async fn find_by_operation_type(&self, operation_type: &str) -> anyhow::Result<Vec<OperationLog>> {
        let models = entities::operation_log::Entity::find()
            .filter(entities::operation_log::Column::OperationType.eq(operation_type))
            .order_by_desc(entities::operation_log::Column::CreatedAt)
            .all(&self.db)
            .await?;
        
        Ok(models.into_iter().map(|model| model.into()).collect())
    }

    async fn find_all(&self) -> anyhow::Result<Vec<OperationLog>> {
        let models = entities::operation_log::Entity::find()
            .order_by_desc(entities::operation_log::Column::CreatedAt)
            .all(&self.db)
            .await?;
        
        Ok(models.into_iter().map(|model| model.into()).collect())
    }

    async fn find_recent(&self, limit: u64) -> anyhow::Result<Vec<OperationLog>> {
        let models = entities::operation_log::Entity::find()
            .order_by_desc(entities::operation_log::Column::CreatedAt)
            .limit(limit)
            .all(&self.db)
            .await?;
        
        Ok(models.into_iter().map(|model| model.into()).collect())
    }

    async fn delete(&self, id: i32) -> anyhow::Result<()> {
        entities::operation_log::Entity::delete_by_id(id)
            .exec(&self.db)
            .await?;
        Ok(())
    }

    async fn delete_by_kanji_id(&self, kanji_id: i32) -> anyhow::Result<()> {
        entities::operation_log::Entity::delete_many()
            .filter(entities::operation_log::Column::KanjiId.eq(kanji_id))
            .exec(&self.db)
            .await?;
        Ok(())
    }
}