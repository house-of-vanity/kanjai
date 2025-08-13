use crate::domain::entities::OperationLog;
use async_trait::async_trait;

#[async_trait]
#[allow(dead_code)]
pub trait OperationLogRepository: Send + Sync {
    async fn save(&self, operation_log: &OperationLog) -> anyhow::Result<OperationLog>;
    async fn save_many(&self, operation_logs: &[OperationLog]) -> anyhow::Result<Vec<OperationLog>>;
    async fn find_by_id(&self, id: i32) -> anyhow::Result<Option<OperationLog>>;
    async fn find_by_kanji_id(&self, kanji_id: i32) -> anyhow::Result<Vec<OperationLog>>;
    async fn find_by_operation_type(&self, operation_type: &str) -> anyhow::Result<Vec<OperationLog>>;
    async fn find_all(&self) -> anyhow::Result<Vec<OperationLog>>;
    async fn find_recent(&self, limit: u64) -> anyhow::Result<Vec<OperationLog>>;
    async fn delete(&self, id: i32) -> anyhow::Result<()>;
    async fn delete_by_kanji_id(&self, kanji_id: i32) -> anyhow::Result<()>;
}