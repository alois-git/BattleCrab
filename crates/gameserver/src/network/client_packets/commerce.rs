//! Buying, selling and the player-run shops: NPC buy/sell, private store and
//! manufacture lists, warehouse and trade. CT_0 (Interlude) layouts: every
//! count and price on the wire is an `int`.

use super::items::read_item_lines;
use commons::network::PacketReader;

/// One purchase line of `RequestBuyItem`.
pub struct BuyLine {
    pub item_id: i32,
    pub count: i64,
}

/// CT_0 `RequestBuyItem.readImpl`: list id + `(itemId, count)` int lines
/// (8 bytes each, `size * 8` must equal the rest of the body); any
/// non-positive id/count, or a count over 10000, invalidates the whole request
/// (Java nulls `_items` and the handler answers ActionFailed — here the packet
/// just fails to parse).
pub struct RequestBuyItem {
    pub list_id: i32,
    pub items: Vec<BuyLine>,
}

impl RequestBuyItem {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let list_id = r.read_i32()?;
        let size = r.read_i32()?;
        if size <= 0 || size > 500 || r.remaining() != size as usize * 8 {
            return None;
        }
        let mut items = Vec::with_capacity(size as usize);
        for _ in 0..size {
            let item_id = r.read_i32()?;
            let count = i64::from(r.read_i32()?);
            if item_id < 1 || !(1..=10_000).contains(&count) {
                return None;
            }
            items.push(BuyLine { item_id, count });
        }
        Some(Self { list_id, items })
    }
}

/// CT_0 `SendWareHouseDepositList` / `SendWareHouseWithDrawList` (`d[dd]`):
/// a count-prefixed list of `(object_id, count)` int pairs — the items to move
/// into or out of the warehouse. The body must be exactly `count * 8` bytes.
pub struct WarehouseItemList {
    pub items: Vec<(i32, i64)>,
}

impl WarehouseItemList {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let count = r.read_i32()?;
        if count <= 0 || count > 500 || r.remaining() != count as usize * 8 {
            return None;
        }
        let items = read_item_lines(&mut r, count)?;
        Some(Self { items })
    }
}

/// CT_0 `AddTradeItem` (`ddd`): the trade id, the inventory item object id,
/// and how many to add.
pub struct AddTradeItem {
    pub object_id: i32,
    pub count: i64,
}

impl AddTradeItem {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        r.read_i32()?; // trade id — unused (one active trade per player)
        let object_id = r.read_i32()?;
        let count = i64::from(r.read_i32()?);
        Some(Self { object_id, count })
    }
}

/// One offered line of `RequestPrivateStoreSell`.
pub struct StoreSellLine {
    pub object_id: i32,
    pub item_id: i32,
    pub count: i64,
    pub price: i64,
}

/// `RequestPrivateStoreSell` — a customer filling someone's buy store.
pub struct StoreSellRequest {
    pub store_player: i32,
    pub items: Vec<StoreSellLine>,
}

/// One line of a buy store's wanted list (`SetPrivateStoreListBuy`).
pub struct WantedLine {
    pub item_id: i32,
    pub count: i64,
    pub price: i64,
}

/// CT_0 `SetPrivateStoreListSell` (`d d[ddd]`): the items to offer —
/// `(object_id, count, price)`. `RequestPrivateStoreBuy` (`d d[ddd]`) shares
/// the same trailing layout but leads with the seller's object id.
pub struct PrivateStoreItemList {
    /// `RequestPrivateStoreBuy` only: the seller's object id (`0` for a set-list).
    pub target_object_id: i32,
    pub items: Vec<(i32, i64, i64)>,
}

impl PrivateStoreItemList {
    /// `SetPrivateStoreListSell`: `packageSale(int)` then the item lines.
    /// Returns the leading **package-sale** flag alongside the lines: `1` opens
    /// a `PACKAGE_SELL` store (Java `SetPrivateStoreListSell._packageSale`).
    pub fn read_set_list(body_after_opcode: &[u8]) -> Option<(bool, Self)> {
        let mut r = PacketReader::new(body_after_opcode);
        let packaged = r.read_i32()? == 1;
        Self::read_lines(&mut r, 0).map(|lines| (packaged, lines))
    }

    /// `RequestPrivateStoreBuy`: `storePlayerId(int)` then the item lines.
    pub fn read_buy(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let seller = r.read_i32()?;
        Self::read_lines(&mut r, seller)
    }

    /// CT_0 `SetPrivateStoreListBuy`: the wanted lines, keyed by **item id**
    /// (the owner doesn't own them yet) — `itemId(int)`, two shorts Java skips
    /// (the first is the enchant level), `count(int)`, `price(int)`. Java only
    /// checks `count * 12 <= remaining` here.
    pub fn read_set_list_buy(body_after_opcode: &[u8]) -> Option<Vec<WantedLine>> {
        let mut r = PacketReader::new(body_after_opcode);
        let count = r.read_i32()?;
        if !(1..=500).contains(&count) || count as usize * 12 > r.remaining() {
            return None;
        }
        let mut items = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let item_id = r.read_i32()?;
            let _enchant = r.read_i16()?;
            let _unknown = r.read_i16()?;
            let cnt = i64::from(r.read_i32()?);
            let price = i64::from(r.read_i32()?);
            if item_id < 1 || cnt < 1 || price < 0 {
                return None;
            }
            items.push(WantedLine {
                item_id,
                count: cnt,
                price,
            });
        }
        Some(items)
    }

    /// CT_0 `RequestPrivateStoreSell`: the store owner's object id, then the
    /// lines the customer offers (20 bytes each, `count * 20` must equal the
    /// rest) — inventory object id, item id, two skipped shorts, count and the
    /// price the client believes the store pays.
    pub fn read_store_sell(body_after_opcode: &[u8]) -> Option<StoreSellRequest> {
        let mut r = PacketReader::new(body_after_opcode);
        let store_player = r.read_i32()?;
        let count = r.read_i32()?;
        if !(1..=500).contains(&count) || r.remaining() != count as usize * 20 {
            return None;
        }
        let mut items = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let object_id = r.read_i32()?;
            let item_id = r.read_i32()?;
            let _enchant = r.read_i16()?;
            let _unknown = r.read_i16()?;
            let cnt = i64::from(r.read_i32()?);
            let price = i64::from(r.read_i32()?);
            if object_id < 1 || item_id < 1 || cnt < 1 || price < 0 {
                return None;
            }
            items.push(StoreSellLine {
                object_id,
                item_id,
                count: cnt,
                price,
            });
        }
        Some(StoreSellRequest {
            store_player,
            items,
        })
    }

    fn read_lines(r: &mut PacketReader, target: i32) -> Option<Self> {
        let count = r.read_i32()?;
        if !(1..=500).contains(&count) || r.remaining() != count as usize * 12 {
            return None;
        }
        let mut items = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let object_id = r.read_i32()?;
            let cnt = i64::from(r.read_i32()?);
            let price = i64::from(r.read_i32()?);
            if object_id < 1 || cnt < 1 || price < 0 {
                return None;
            }
            items.push((object_id, cnt, price));
        }
        Some(Self {
            target_object_id: target,
            items,
        })
    }
}

/// CT_0 `RequestSellItem` (`dd [ddd]`, 12 bytes a line): the buy-list id and
/// the items to sell — `(object_id, item_id, count)`.
pub struct RequestSellItem {
    pub list_id: i32,
    pub items: Vec<(i32, i32, i64)>,
}

impl RequestSellItem {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let list_id = r.read_i32()?;
        let size = r.read_i32()?;
        if size <= 0 || size > 500 || r.remaining() != size as usize * 12 {
            return None;
        }
        let mut items = Vec::with_capacity(size as usize);
        for _ in 0..size {
            let object_id = r.read_i32()?;
            let item_id = r.read_i32()?;
            let count = i64::from(r.read_i32()?);
            if object_id < 1 || item_id < 1 || count < 1 {
                return None;
            }
            items.push((object_id, item_id, count));
        }
        Some(Self { list_id, items })
    }
}

/// One line of a `RequestRecipeShopListSet` manufacture list: recipe-list id +
/// adena cost (an `int` on the wire, widened for the store model).
#[derive(Debug, Clone, Copy)]
pub struct ManufactureLine {
    pub recipe_id: i32,
    pub cost: i64,
}

/// CT_0 `RequestRecipeShopListSet`: `count(int)` then `count × (id:int,
/// cost:int)`. Java leaves `_items` null when the count is outside 1..=10, the
/// batch length (8) disagrees with the bytes left, or a cost is negative; that
/// case comes back as an **empty** list, which the handler treats as Java's
/// null branch (close the workshop). `None` only for a truncated header.
pub fn read_recipe_shop_list_set(body: &[u8]) -> Option<Vec<ManufactureLine>> {
    const BATCH_LENGTH: usize = 8;
    let mut r = PacketReader::new(body);
    let count = r.read_i32()?;
    if !(1..=10).contains(&count) || count as usize * BATCH_LENGTH != r.remaining() {
        return Some(Vec::new());
    }
    let mut items = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let recipe_id = r.read_i32()?;
        let cost = r.read_i32()?;
        if cost < 0 {
            return Some(Vec::new());
        }
        items.push(ManufactureLine {
            recipe_id,
            cost: i64::from(cost),
        });
    }
    Some(items)
}

/// CT_0 `RequestRecipeShopMakeItem`: `manufacturerId(int)`, `recipeId(int)`,
/// then an int CT_0 ignores. The C4 server reads it as the price the customer
/// saw.
pub fn read_recipe_shop_make_item(body: &[u8]) -> Option<(i32, i32)> {
    let mut r = PacketReader::new(body);
    let manufacturer = r.read_i32()?;
    let recipe_id = r.read_i32()?;
    let _price_seen_in_c4 = r.read_i32()?;
    Some((manufacturer, recipe_id))
}

/// CT_0 `RequestRecipeShopMakeInfo`: `playerObjectId(int)`, `recipeId(int)`.
pub fn read_recipe_shop_make_info(body: &[u8]) -> Option<(i32, i32)> {
    let mut r = PacketReader::new(body);
    Some((r.read_i32()?, r.read_i32()?))
}

/// The single-int recipe packets (CT_0 `RequestRecipeBookDestroy`,
/// `RequestRecipeItemMakeInfo`, `RequestRecipeItemMakeSelf`): one int.
pub fn read_recipe_single_int(body: &[u8]) -> Option<i32> {
    PacketReader::new(body).read_i32()
}

/// CT_0 `RequestRecipeShopMessageSet`: the store title string.
pub fn read_recipe_shop_message_set(body: &[u8]) -> Option<String> {
    PacketReader::new(body).read_string()
}
