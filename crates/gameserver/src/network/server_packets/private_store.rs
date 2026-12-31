//! Packets for private stores: the window for setting one up, what a customer sees, and the
//! title above the owner. All counts and prices are 32-bit numbers. Each packet writes its
//! items in its own way. The reference price is the `price` of the item.
//!
//! In a buying store, the owner lists the wanted items, and customers sell to it.

use commons::network::PacketWriter;

use super::opcodes;
use crate::data::item_data::template::ItemTemplate;
use crate::model::inventory::ItemInstance;

/// An item line as shown in a store window: the instance + its unit price.
/// For a wanted (buy-store) line the instance is synthetic (object id 0,
/// `count` = the wanted amount).
pub struct StoreLine<'a> {
    pub item: ItemInstance,
    pub template: &'a ItemTemplate,
    pub price: i64,
}

fn int(v: i64) -> i32 {
    v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

impl StoreLine<'_> {
    fn reference_price(&self) -> i32 {
        int(self.template.price)
    }

    /// The sell-side row head shared by the three sell windows: type2,
    /// object id, item id, count, `0`, enchant.
    fn write_sell_head(&self, w: &mut PacketWriter) {
        w.write_i32(self.template.type2);
        w.write_i32(self.item.object_id);
        w.write_i32(self.item.item_id);
        w.write_i32(int(self.item.count));
        w.write_i16(0);
        w.write_i16(self.item.enchant_level as i16);
    }

    /// The buy-side row head shared by `PrivateStoreManageListBuy`'s two
    /// sections: item id, enchant, count, reference price, `0`, body
    /// part, type2.
    fn write_buy_manage_head(&self, w: &mut PacketWriter) {
        w.write_i32(self.item.item_id);
        w.write_i16(self.item.enchant_level as i16);
        w.write_i32(int(self.item.count));
        w.write_i32(self.reference_price());
        w.write_i16(0);
        w.write_i32(self.template.body_part);
        w.write_i16(self.template.type2 as i16);
    }
}

/// The window for setting up a selling store (0x9A): first the items that can still be
/// added, with the reference price, and then the items in the store, with the owner's
/// price.
pub fn manage_list_sell(
    owner_object_id: i32,
    owner_adena: i64,
    sellable: &[StoreLine],
    in_store: &[StoreLine],
    packaged: bool,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PRIVATE_STORE_MANAGE_LIST_SELL);
    w.write_i32(owner_object_id);
    w.write_i32(i32::from(packaged));
    w.write_i32(int(owner_adena));
    w.write_i32(sellable.len() as i32);
    for line in sellable {
        line.write_sell_head(&mut w);
        w.write_i16(line.item.custom_type2 as i16);
        w.write_i32(line.template.body_part);
        w.write_i32(line.reference_price()); // `TradeItem` priced at reference
    }
    w.write_i32(in_store.len() as i32);
    for line in in_store {
        line.write_sell_head(&mut w);
        w.write_i16(0);
        w.write_i32(line.template.body_part);
        w.write_i32(int(line.price));
        w.write_i32(line.reference_price());
    }
    w.into_bytes()
}

/// What a customer sees of a selling store (0x9B).
pub fn list_sell(
    seller_object_id: i32,
    buyer_adena: i64,
    items: &[StoreLine],
    packaged: bool,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PRIVATE_STORE_LIST_SELL);
    w.write_i32(seller_object_id);
    w.write_i32(i32::from(packaged));
    w.write_i32(int(buyer_adena));
    w.write_i32(items.len() as i32);
    for line in items {
        line.write_sell_head(&mut w);
        w.write_i16(line.item.custom_type2 as i16);
        w.write_i32(line.template.body_part);
        w.write_i32(int(line.price));
        w.write_i32(line.reference_price());
    }
    w.into_bytes()
}

/// The title above a selling store (0x9C).
pub fn msg_sell(owner_object_id: i32, title: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PRIVATE_STORE_MSG_SELL);
    w.write_i32(owner_object_id);
    w.write_string(title);
    w.into_bytes()
}

/// The window for setting up a buying store (0xB7): first each kind of item that the owner
/// has, and then the wanted items with the owner's price.
pub fn manage_list_buy(
    owner_object_id: i32,
    owner_adena: i64,
    inventory: &[StoreLine],
    wanted: &[StoreLine],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PRIVATE_STORE_BUY_MANAGE_LIST);
    w.write_i32(owner_object_id);
    w.write_i32(int(owner_adena));
    w.write_i32(inventory.len() as i32);
    for line in inventory {
        line.write_buy_manage_head(&mut w);
    }
    w.write_i32(wanted.len() as i32);
    for line in wanted {
        line.write_buy_manage_head(&mut w);
        w.write_i32(int(line.price));
        w.write_i32(line.reference_price());
    }
    w.into_bytes()
}

/// What a customer sees of a buying store (0xB8). Each wanted item shows how many the
/// customer can sell, which is the smaller of the wanted amount and what the customer has.
/// `store_count` is the wanted amount.
pub fn list_buy(owner_object_id: i32, viewer_adena: i64, items: &[(StoreLine, i64)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PRIVATE_STORE_BUY_LIST);
    w.write_i32(owner_object_id);
    w.write_i32(int(viewer_adena));
    w.write_i32(items.len() as i32);
    for (line, store_count) in items {
        w.write_i32(line.item.object_id);
        w.write_i32(line.item.item_id);
        w.write_i16(line.item.enchant_level as i16);
        w.write_i32(int(line.item.count)); // max possible sell amount
        w.write_i32(line.reference_price());
        w.write_i16(0);
        w.write_i32(line.template.body_part);
        w.write_i16(line.template.type2 as i16);
        w.write_i32(int(line.price)); // buyer's price
        w.write_i32(int(*store_count)); // maximum possible trade count
    }
    w.into_bytes()
}

/// The title above a buying store (0xB9).
pub fn msg_buy(owner_object_id: i32, title: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PRIVATE_STORE_BUY_MSG);
    w.write_i32(owner_object_id);
    w.write_string(title);
    w.into_bytes()
}
