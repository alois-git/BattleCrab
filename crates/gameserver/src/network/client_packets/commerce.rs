//! Buying, selling and the stores of players: shops, private stores, manufacture, warehouse
//! and trade. All counts and prices are 32-bit numbers.

use super::items::read_item_lines;
use commons::network::PacketReader;

/// One purchase line of `RequestBuyItem`.
pub struct BuyLine {
    pub item_id: i32,
    pub count: i64,
}

/// Buys from a shop (0x1F): the list and pairs of item id and count. The whole packet is
/// refused if an id or a count is not positive, or if a count is above 10000.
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

/// Puts items into a warehouse (0x31) or takes them out (0x32): pairs of object id and
/// count. The size of the packet must match the number of items exactly.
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

/// Adds an item to a trade (0x16). The packet starts with the trade id, which is not used.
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
    pub enchant: i32,
    pub count: i64,
    pub price: i64,
}

/// A player sells to the private store of someone who buys (0x96).
pub struct StoreSellRequest {
    pub store_player: i32,
    pub items: Vec<StoreSellLine>,
}

/// One line of a buy store's wanted list (`SetPrivateStoreListBuy`).
pub struct WantedLine {
    pub item_id: i32,
    pub enchant: i32,
    pub count: i64,
    pub price: i64,
}

/// The items of a private store, as object id, count and price. Used for offering them
/// (0x74) and for buying them from a store (0x79).
pub struct PrivateStoreItemList {
    /// `RequestPrivateStoreBuy` only: the seller's object id (`0` for a set-list).
    pub target_object_id: i32,
    pub items: Vec<(i32, i64, i64)>,
}

impl PrivateStoreItemList {
    /// Reads the items that a player offers (0x74). The flag is true if they are only sold
    /// together as a package.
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

    /// Reads the items that a player wants to buy (0x91). They are given by item id,
    /// because the player does not have them yet.
    pub fn read_set_list_buy(body_after_opcode: &[u8]) -> Option<Vec<WantedLine>> {
        let mut r = PacketReader::new(body_after_opcode);
        let count = r.read_i32()?;
        if !(1..=500).contains(&count) || count as usize * 12 > r.remaining() {
            return None;
        }
        let mut items = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let item_id = r.read_i32()?;
            let enchant = i32::from(r.read_i16()?);
            let _unknown = r.read_i16()?;
            let cnt = i64::from(r.read_i32()?);
            let price = i64::from(r.read_i32()?);
            if item_id < 1 || cnt < 1 || price < 0 {
                return None;
            }
            items.push(WantedLine {
                item_id,
                enchant,
                count: cnt,
                price,
            });
        }
        Some(items)
    }

    /// Reads the items that a player sells to a buying store (0x96): the owner of the
    /// store, then the items, each with the price the client believes the store pays.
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
            let enchant = i32::from(r.read_i16()?);
            let _unknown = r.read_i16()?;
            let cnt = i64::from(r.read_i32()?);
            let price = i64::from(r.read_i32()?);
            if object_id < 1 || item_id < 1 || cnt < 1 || price < 0 {
                return None;
            }
            items.push(StoreSellLine {
                object_id,
                item_id,
                enchant,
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

/// Sells items to a shop (0x1E): the list, then the object id, item id and count of each
/// item.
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

/// One recipe in a manufacture store and what the player asks for it, in adena.
#[derive(Debug, Clone, Copy)]
pub struct ManufactureLine {
    pub recipe_id: i32,
    pub cost: i64,
}

/// `RequestRecipeShopListSet`: `count(int)`, then `count` times `(id:int, price:int)`.
/// The list is empty when the count does not fit the packet. `None` when there is not
/// even a count.
pub fn read_recipe_shop_list_set(body: &[u8]) -> Option<Vec<ManufactureLine>> {
    const LINE_BYTES: usize = 8;
    let mut r = PacketReader::new(body);
    let count = usize::try_from(r.read_i32()?).unwrap_or(0);
    if count.checked_mul(LINE_BYTES) != Some(r.remaining()) {
        return Some(Vec::new());
    }
    (0..count)
        .map(|_| {
            Some(ManufactureLine {
                recipe_id: r.read_i32()?,
                cost: i64::from(r.read_i32()?),
            })
        })
        .collect()
}

/// `RequestRecipeShopMakeItem`: a customer orders an item at the price that their
/// window shows.
#[derive(Debug, Clone, Copy)]
pub struct WorkshopOrder {
    pub manufacturer: i32,
    pub recipe_id: i32,
    pub price_seen: i64,
}

pub fn read_recipe_shop_make_item(body: &[u8]) -> Option<WorkshopOrder> {
    let mut r = PacketReader::new(body);
    Some(WorkshopOrder {
        manufacturer: r.read_i32()?,
        recipe_id: r.read_i32()?,
        price_seen: i64::from(r.read_i32()?),
    })
}

/// Asks for one recipe of a manufacture store (0xB5): the owner of the store and the
/// recipe.
pub fn read_recipe_shop_make_info(body: &[u8]) -> Option<(i32, i32)> {
    let mut r = PacketReader::new(body);
    Some((r.read_i32()?, r.read_i32()?))
}

/// Reads the recipe id of the packets that delete a recipe (0xAD), show it (0xAE) or craft
/// it (0xAF).
pub fn read_recipe_single_int(body: &[u8]) -> Option<i32> {
    PacketReader::new(body).read_i32()
}

/// Sets the title of a manufacture store (0xB1).
pub fn read_recipe_shop_message_set(body: &[u8]) -> Option<String> {
    PacketReader::new(body).read_string()
}
