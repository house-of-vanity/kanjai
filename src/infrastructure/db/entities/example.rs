use sea_orm::entity::prelude::*;
use sea_orm::{Set, NotSet};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "example")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub kanji_id: i32,
    pub jp: String,
    pub kana: String,
    pub ru: String,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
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

impl From<crate::domain::entities::Example> for ActiveModel {
    fn from(example: crate::domain::entities::Example) -> Self {
        ActiveModel {
            id: if example.id == 0 { NotSet } else { Set(example.id) },
            kanji_id: Set(example.kanji_id),
            jp: Set(example.jp),
            kana: Set(example.kana),
            ru: Set(example.ru),
            created_at: Set(example.created_at.into()),
            updated_at: Set(example.updated_at.into()),
        }
    }
}

impl From<Model> for crate::domain::entities::Example {
    fn from(model: Model) -> Self {
        crate::domain::entities::Example {
            id: model.id,
            kanji_id: model.kanji_id,
            jp: model.jp,
            kana: model.kana,
            ru: model.ru,
            created_at: model.created_at.into(),
            updated_at: model.updated_at.into(),
        }
    }
}