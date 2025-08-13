use sea_orm::entity::prelude::*;
use sea_orm::{Set, NotSet};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "operation_log")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub kanji_id: i32,
    pub operation_type: String,
    pub description: String,
    pub metadata: Option<String>,
    pub created_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::kanji::Entity",
        from = "Column::KanjiId",
        to = "super::kanji::Column::Id",
        on_update = "Cascade",
        on_delete = "Cascade"
    )]
    Kanji,
}

impl Related<super::kanji::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Kanji.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

impl From<crate::domain::entities::OperationLog> for ActiveModel {
    fn from(operation_log: crate::domain::entities::OperationLog) -> Self {
        Self {
            id: if operation_log.id == 0 {
                NotSet
            } else {
                Set(operation_log.id)
            },
            kanji_id: Set(operation_log.kanji_id),
            operation_type: Set(operation_log.operation_type),
            description: Set(operation_log.description),
            metadata: Set(operation_log.metadata),
            created_at: Set(operation_log.created_at.into()),
        }
    }
}

impl From<Model> for crate::domain::entities::OperationLog {
    fn from(model: Model) -> Self {
        Self {
            id: model.id,
            kanji_id: model.kanji_id,
            operation_type: model.operation_type,
            description: model.description,
            metadata: model.metadata,
            created_at: model.created_at.into(),
        }
    }
}