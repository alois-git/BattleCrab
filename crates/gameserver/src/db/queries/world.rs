//! World-state reads: NPC respawns, grand bosses, ground items, global
//! variables, and the object-id watermark.

use super::super::FIRST_OID;
use super::super::GroundItemRow;
use super::warn_err;
use models::entity;

use models::sea_orm::ActiveValue::Set;
use models::sea_orm::DatabaseConnection;
use models::sea_orm::{ColumnTrait, EntityTrait, QueryOrder, QuerySelect, TransactionTrait};
use tracing::{error, warn};

/// When a raid boss comes back.
#[derive(Debug, Clone, Copy)]
pub struct NpcRespawnRow {
    pub npc_id: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub heading: i32,
    /// When the boss comes back, in Unix milliseconds. 0 while it is alive.
    pub respawn_time: i64,
    pub cur_hp: f64,
    pub cur_mp: f64,
}
/// Loads the respawn times of the raid bosses. A failure is logged, because an empty result
/// looks like a world without raid bosses.
pub(crate) async fn load_npc_respawns(db: &DatabaseConnection) -> Vec<NpcRespawnRow> {
    match entity::npc_respawns::Entity::find().all(db).await {
        Ok(rows) => rows
            .into_iter()
            .map(|row| NpcRespawnRow {
                npc_id: row.id,
                x: row.x,
                y: row.y,
                z: row.z,
                heading: row.heading,
                respawn_time: row.respawn_time,
                cur_hp: row.current_hp,
                cur_mp: row.current_mp,
            })
            .collect(),
        Err(e) => {
            warn!("load_npc_respawns: {e}; no raid boss will be restored");
            Vec::new()
        }
    }
}
/// Finds the first free object id. All kinds of objects share one range of ids, so it must
/// be higher than the ids in every table that stores one.
///
/// The id columns are `INTEGER`, so their maximum must be read as `i32`: PostgreSQL refuses
/// `i64`. A failure is logged, because starting again from [`FIRST_OID`] would hand out ids
/// that are already in use.
pub(crate) async fn load_next_id(db: &DatabaseConnection) -> i64 {
    async fn max_of<E: EntityTrait>(db: &DatabaseConnection, col: E::Column, what: &str) -> i64 {
        match E::find()
            .select_only()
            .column_as(col.max(), "m")
            .into_tuple::<Option<i32>>()
            .one(db)
            .await
        {
            Ok(max) => max.flatten().map_or(0, i64::from),
            Err(e) => {
                error!("load_next_id: cannot read the highest {what} id: {e}");
                0
            }
        }
    }
    let max_char =
        max_of::<entity::characters::Entity>(db, entity::characters::Column::CharId, "character")
            .await;
    let max_item =
        max_of::<entity::items::Entity>(db, entity::items::Column::ObjectId, "item").await;
    (max_char.max(max_item) + 1).max(FIRST_OID)
}
/// Loads the state of the grand bosses. A failure is logged, because an empty result looks
/// like a world without grand bosses.
pub(crate) async fn load_grandboss_data(
    db: &DatabaseConnection,
) -> Vec<crate::model::grand_boss::GrandBoss> {
    match entity::grandboss_data::Entity::find()
        .order_by_asc(entity::grandboss_data::Column::BossId)
        .all(db)
        .await
    {
        Ok(rows) => rows
            .into_iter()
            .map(|r| crate::model::grand_boss::GrandBoss {
                boss_id: r.boss_id,
                loc_x: r.loc_x,
                loc_y: r.loc_y,
                loc_z: r.loc_z,
                heading: r.heading,
                respawn_time: r.respawn_time,
                current_hp: r.current_hp,
                current_mp: r.current_mp,
                status: r.status,
            })
            .collect(),
        Err(e) => {
            warn!("load_grandboss_data: {e}; no grand boss will be spawned");
            Vec::new()
        }
    }
}
/// Every global variable.
pub(crate) async fn load_global_variables(db: &DatabaseConnection) -> Vec<(String, String)> {
    entity::global_variables::Entity::find()
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|r| (r.var, r.value.unwrap_or_default()))
        .collect()
}
/// Every saved item on the ground.
pub(crate) async fn load_ground_items(db: &DatabaseConnection) -> Vec<GroundItemRow> {
    match entity::itemsonground::Entity::find().all(db).await {
        Ok(rows) => rows
            .into_iter()
            .map(|r| GroundItemRow {
                object_id: r.object_id,
                item_id: r.item_id.unwrap_or(0),
                count: r.count,
                enchant_level: r.enchant_level.unwrap_or(0),
                x: r.x.unwrap_or(0),
                y: r.y.unwrap_or(0),
                z: r.z.unwrap_or(0),
                drop_time_ms: r.drop_time,
                equipable: r.equipable.unwrap_or(0) != 0,
            })
            .collect(),
        Err(e) => {
            warn!("load_ground_items: {e}");
            Vec::new()
        }
    }
}
pub(crate) async fn clear_ground_items(db: &DatabaseConnection) {
    warn_err(entity::itemsonground::Entity::delete_many().exec(db).await);
}
/// Replaces all stored ground items with the current ones.
pub(crate) async fn store_ground_items(db: &DatabaseConnection, items: &[GroundItemRow]) {
    clear_ground_items(db).await;
    if items.is_empty() {
        return;
    }
    let Ok(tx) = db.begin().await else {
        warn!("store_ground_items: could not open a transaction");
        return;
    };
    for it in items {
        warn_err(
            entity::itemsonground::Entity::insert(entity::itemsonground::ActiveModel {
                object_id: Set(it.object_id),
                item_id: Set(Some(it.item_id)),
                count: Set(it.count),
                enchant_level: Set(Some(it.enchant_level)),
                x: Set(Some(it.x)),
                y: Set(Some(it.y)),
                z: Set(Some(it.z)),
                drop_time: Set(it.drop_time_ms),
                equipable: Set(Some(i32::from(it.equipable))),
            })
            .exec(&tx)
            .await,
        );
    }
    warn_err(tx.commit().await);
}
