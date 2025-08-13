pub mod entities;
pub mod kanji_repository_impl;
pub mod example_repository_impl;
pub mod operation_log_repository_impl;

use sea_orm::{Database, DatabaseConnection};
use anyhow::Result;

pub async fn establish_connection(database_url: &str) -> Result<DatabaseConnection> {
    let db = Database::connect(database_url).await?;
    Ok(db)
}