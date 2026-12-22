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
    let festival = entity::seven_signs_festival::Entity::find()
        .all(db)
        .await
        .unwrap_or_default();
    DbEvent::SevenSignsLoaded {
        status,
        players,
        festival,
    }
}

/// `DimensionalRiftManager.loadRooms`.
pub(crate) async fn load_dimensional_rift(db: &DatabaseConnection) -> DbEvent {
    let rooms = entity::dimensional_rift::Entity::find()
        .all(db)
        .await
        .unwrap_or_default();
    DbEvent::DimensionalRiftLoaded { rooms }
}

/// `AutoSpawnHandler.restoreSpawnData`: the timed spawns the Seven Signs
/// switch on and off.
pub(crate) async fn load_auto_spawns(db: &DatabaseConnection) -> DbEvent {
    let groups = entity::random_spawn::Entity::find()
        .all(db)
        .await
        .unwrap_or_default();
    let locations = entity::random_spawn_loc::Entity::find()
        .all(db)
        .await
        .unwrap_or_default();
    DbEvent::AutoSpawnsLoaded { groups, locations }
}
