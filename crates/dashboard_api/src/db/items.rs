//! Reads items. This module never writes them (DASHBOARD.md §3.2): the game server keeps
//! inventories in memory and would overwrite the change.

use models::entity::items::{Column, Entity, Model};
use models::sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};

use crate::error::ApiResult;

/// The only storage locations the dashboard shows. Everything else the column
/// can hold (pet inventories, freight, mail attachments) stays out until a
/// view actually needs it.
pub const LOC_EQUIPPED: &str = "PAPERDOLL";
pub const LOC_INVENTORY: &str = "INVENTORY";
pub const LOC_WAREHOUSE: &str = "WAREHOUSE";

pub struct OwnedItem {
    pub object_id: i32,
    pub item_id: i32,
    pub count: i64,
    pub enchant: i32,
    pub loc: String,
    /// The place within `loc`: the equipment slot or the position in the bag.
    pub loc_data: i32,
}

/// Explicit projection, like `characters`': the full row carries columns
/// (variation ids, time-of-use) no response needs.
fn to_owned_item(row: Model) -> OwnedItem {
    OwnedItem {
        object_id: row.object_id,
        item_id: row.item_id.unwrap_or(0),
        count: row.count,
        enchant: row.enchant_level.unwrap_or(0),
        loc: row.loc.clone().unwrap_or_default(),
        loc_data: row.loc_data.unwrap_or(0),
    }
}

/// Everything a character carries, wears, or has warehoused.
pub async fn for_character(db: &DatabaseConnection, char_id: i32) -> ApiResult<Vec<OwnedItem>> {
    let rows = Entity::find()
        .filter(Column::OwnerId.eq(char_id))
        .filter(Column::Loc.is_in([LOC_EQUIPPED, LOC_INVENTORY, LOC_WAREHOUSE]))
        .all(db)
        .await?;
    Ok(rows.into_iter().map(to_owned_item).collect())
}
