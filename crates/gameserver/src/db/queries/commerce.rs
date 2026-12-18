//! Offline traders, buy-list stock and item auctions.

use super::super::CharData;
use super::character_load::load_character;
use models::entity;

use models::sea_orm::DatabaseConnection;
use models::sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use tracing::warn;

/// One row of `character_offline_trade` with its `character_offline_trade_items`
/// lines and the full character behind it.
#[derive(Debug, Clone)]
pub struct OfflineTraderRow {
    pub char: CharData,
    /// `time` — when the shop first went offline.
    pub time: i64,
    /// `type` — a `PrivateStoreType` id.
    pub store_type: i32,
    pub title: String,
    /// `(item, count, price)` — see [`DbCommand::StoreOfflineTrader`].
    pub items: Vec<(i32, i64, i64)>,
}
/// `LOAD_OFFLINE_STATUS` + `LOAD_OFFLINE_ITEMS`, joined per trader. A row whose
/// character no longer exists is dropped (Java's `Player.load` returning null
/// lands in its catch block).
pub(crate) async fn load_offline_traders(db: &DatabaseConnection) -> Vec<OfflineTraderRow> {
    let rows = entity::character_offline_trade::Entity::find()
        .all(db)
        .await
        .unwrap_or_default();
    let mut out = Vec::new();
    for row in rows {
        let items = entity::character_offline_trade_items::Entity::find()
            .filter(entity::character_offline_trade_items::Column::CharId.eq(row.char_id))
            .all(db)
            .await
            .unwrap_or_default();
        let Some(char) = load_character(db, row.char_id).await else {
            warn!(
                "DB thread: offline shop for missing character {}; skipped.",
                row.char_id
            );
            continue;
        };
        out.push(OfflineTraderRow {
            char,
            time: row.time,
            store_type: row.r#type,
            title: row.title.unwrap_or_default(),
            items: items
                .into_iter()
                .map(|i| (i.item, i.count, i.price))
                .collect(),
        });
    }
    out
}
/// `ClanTable`'s boot restore: every `clan_data` row + its member roster
/// from `characters WHERE clanid=?` (Java `Clan.restore`).
/// `SELECT * FROM buylists` — the stock counters `BuyListData.load` restores
/// after parsing the XML. Rows for lists or items the datapack no longer
/// declares are dropped on the game thread, where the lists are.
pub(crate) async fn load_buy_list_stock(db: &DatabaseConnection) -> Vec<(i32, i32, i64, i64)> {
    entity::buylists::Entity::find()
        .all(db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|r| (r.buylist_id, r.item_id, r.count, r.next_restock_time))
        .collect()
}
