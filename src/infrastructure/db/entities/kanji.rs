use sea_orm::entity::prelude::*;
use sea_orm::{Set, NotSet};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq, Serialize, Deserialize)]
#[sea_orm(table_name = "kanji")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub level: String,
    #[sea_orm(unique)]
    pub kanji: String,
    pub meanings_ru: Json,
    pub on_readings: Json,
    pub kun_readings: Json,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::example::Entity")]
    Example,
}

impl Related<super::example::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Example.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}

impl From<crate::domain::entities::Kanji> for ActiveModel {
    fn from(kanji: crate::domain::entities::Kanji) -> Self {
        ActiveModel {
            id: if kanji.id == 0 { NotSet } else { Set(kanji.id) },
            level: Set(kanji.level),
            kanji: Set(kanji.kanji),
            meanings_ru: Set(Json::from(kanji.meanings_ru)),
            on_readings: Set(Json::from(kanji.on_readings)),
            kun_readings: Set(Json::from(kanji.kun_readings)),
            created_at: Set(kanji.created_at.into()),
            updated_at: Set(kanji.updated_at.into()),
        }
    }
}

impl From<Model> for crate::domain::entities::Kanji {
    fn from(model: Model) -> Self {
        crate::domain::entities::Kanji {
            id: model.id,
            level: model.level,
            kanji: model.kanji,
            meanings_ru: model.meanings_ru.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect(),
            on_readings: model.on_readings.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect(),
            kun_readings: model.kun_readings.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect(),
            created_at: model.created_at.into(),
            updated_at: model.updated_at.into(),
        }
    }
}