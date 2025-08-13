use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Create kanji table
        manager
            .create_table(
                Table::create()
                    .table(Kanji::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Kanji::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Kanji::Level).string().not_null())
                    .col(ColumnDef::new(Kanji::Kanji).string().not_null().unique_key())
                    .col(ColumnDef::new(Kanji::MeaningsRu).json().not_null())
                    .col(ColumnDef::new(Kanji::OnReadings).json().not_null())
                    .col(ColumnDef::new(Kanji::KunReadings).json().not_null())
                    .col(
                        ColumnDef::new(Kanji::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Kanji::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;

        // Create index on level for faster queries
        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_kanji_level")
                    .table(Kanji::Table)
                    .col(Kanji::Level)
                    .to_owned(),
            )
            .await?;

        // Create example table
        manager
            .create_table(
                Table::create()
                    .table(Example::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Example::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Example::KanjiId).integer().not_null())
                    .col(ColumnDef::new(Example::Jp).text().not_null())
                    .col(ColumnDef::new(Example::Kana).text().not_null())
                    .col(ColumnDef::new(Example::Ru).text().not_null())
                    .col(
                        ColumnDef::new(Example::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Example::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_example_kanji")
                            .from(Example::Table, Example::KanjiId)
                            .to(Kanji::Table, Kanji::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // Create index on kanji_id for faster queries
        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_example_kanji_id")
                    .table(Example::Table)
                    .col(Example::KanjiId)
                    .to_owned(),
            )
            .await?;

        // Create operation_logs table
        manager
            .create_table(
                Table::create()
                    .table(OperationLog::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(OperationLog::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(OperationLog::KanjiId)
                            .integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OperationLog::OperationType)
                            .string()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OperationLog::Description)
                            .text()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(OperationLog::Metadata)
                            .text()
                            .null(),
                    )
                    .col(
                        ColumnDef::new(OperationLog::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_operation_log_kanji_id")
                            .from(OperationLog::Table, OperationLog::KanjiId)
                            .to(Kanji::Table, Kanji::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        // Create indexes for operation_logs
        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_operation_log_kanji_id")
                    .table(OperationLog::Table)
                    .col(OperationLog::KanjiId)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_operation_log_operation_type")
                    .table(OperationLog::Table)
                    .col(OperationLog::OperationType)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_operation_log_created_at")
                    .table(OperationLog::Table)
                    .col(OperationLog::CreatedAt)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(OperationLog::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Example::Table).to_owned())
            .await?;
        manager
            .drop_table(Table::drop().table(Kanji::Table).to_owned())
            .await?;
        Ok(())
    }
}

#[derive(DeriveIden)]
enum Kanji {
    Table,
    Id,
    Level,
    Kanji,
    MeaningsRu,
    OnReadings,
    KunReadings,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Example {
    Table,
    Id,
    KanjiId,
    Jp,
    Kana,
    Ru,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum OperationLog {
    Table,
    Id,
    KanjiId,
    OperationType,
    Description,
    Metadata,
    CreatedAt,
}