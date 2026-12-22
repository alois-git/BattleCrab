//! Seven Signs reads.

use super::super::DbEvent;
use models::entity;
use models::sea_orm::DatabaseConnection;
use models::sea_orm::{ColumnTrait, EntityTrait, QueryFilter};

/// `SevenSigns.restoreSevenSignsData`: every `seven_signs` row and the single
/// `seven_signs_status` row.
pub(crate) async fn load_seven_signs(db: &DatabaseConnection) -> DbEvent {
    let players = entity::seven_signs::Entity::find()
        .all(db)
        .await
        .unwrap_or_default();
    let status = entity::seven_signs_status::Entity::find()
        .filter(entity::seven_signs_status::Column::Id.eq(0))
        .one(db)
        .await
        .ok()
        .flatten();
    DbEvent::SevenSignsLoaded { status, players }
}
