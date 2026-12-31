//! Packets for shops: buying, selling and trying on. All counts and prices are 32-bit
//! numbers.

use commons::network::PacketWriter;

use crate::data::GameData;
use crate::data::buy_list_data::{BuyList, Product};
use crate::data::merchant_price_config::price_with_tax;
use crate::model::inventory::Inventory;
use crate::network::server_packets::opcodes;

const TYPE1_ITEM_QUESTITEM_ADENA: i32 = 4;

/// Limits a number to 32 bits.
fn int(v: i64) -> i32 {
    v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// The window for buying from a merchant (0x11).
///
/// `tax_percent` is added to each price. It is 0 for mercenary posting,
/// the GM shop and the community board. `stock` gives how many of an item are left, or 0 if
/// there is no limit.
///
/// Items that are sold out are not sent. They must not be counted either, or the client
/// reads the packet wrong.
pub fn buy_list(
    list: &BuyList,
    adena: i64,
    data: &GameData,
    tax_percent: i32,
    siege_guards_price_rate: f64,
    stock: impl Fn(&Product) -> i64,
) -> Vec<u8> {
    let products: Vec<_> = list
        .products
        .iter()
        .map(|p| (p, stock(p)))
        // An item that is sold out is not shown until the shop has it again.
        .filter(|&(p, left)| left > 0 || !p.has_limited_stock())
        .filter_map(|(p, left)| data.item_data.get(p.item_id).map(|t| (p, t, left)))
        .collect();

    let mut w = PacketWriter::new();
    w.write_u8(opcodes::BUY_LIST);
    w.write_i32(int(adena));
    w.write_i32(list.list_id);
    w.write_i16(products.len() as i16);
    for (p, t, left) in products {
        w.write_i16(t.type1 as i16);
        w.write_i32(0); // object id
        w.write_i32(p.item_id);
        w.write_i32(int(left.max(0)));
        w.write_i16(t.type2 as i16);
        w.write_i16(0); // isEquipped
        let body_part = if t.type1 != TYPE1_ITEM_QUESTITEM_ADENA {
            t.body_part
        } else {
            0
        };
        w.write_i32(body_part);
        w.write_i16(0); // enchant level
        w.write_i16(0);
        w.write_i16(0);
        let price = price_with_tax(p.price_at(t, siege_guards_price_rate), tax_percent);
        w.write_i32(int(price));
    }
    w.into_bytes()
}

/// The window for selling to a merchant (0x10): all items that can be sold and are not
/// equipped, at half their reference price. The collar of the summoned pet is left out.
/// `active_pet_collar` is its object id.
pub fn sell_list(
    inventory: &Inventory,
    data: &GameData,
    active_pet_collar: Option<i32>,
) -> Vec<u8> {
    let sellable: Vec<_> = inventory
        .items()
        .iter()
        .filter(|i| inventory.paperdoll_slot_of(i.object_id).is_none())
        .filter(|i| Some(i.object_id) != active_pet_collar)
        .filter_map(|i| data.item_data.get(i.item_id).map(|t| (i, t)))
        .filter(|(_, t)| t.is_sellable)
        .collect();

    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SELL_LIST);
    w.write_i32(int(inventory.adena()));
    w.write_i32(0);
    w.write_i16(sellable.len() as i16);
    for (item, t) in sellable {
        w.write_i16(t.type1 as i16);
        w.write_i32(item.object_id);
        w.write_i32(item.item_id);
        w.write_i32(int(item.count));
        w.write_i16(t.type2 as i16);
        w.write_i16(item.custom_type1 as i16);
        w.write_i32(t.body_part);
        w.write_i16(item.enchant_level as i16);
        w.write_i16(item.custom_type2 as i16);
        w.write_i16(0);
        w.write_i32(int(t.price / 2));
    }
    w.into_bytes()
}

/// The window for trying on items (0xEF): what the merchant sells and the player can wear.
/// `expertise` is the highest grade the player can use. Trying on always costs
/// `wear_price`.
pub fn shop_preview_list(
    list: &BuyList,
    adena: i64,
    expertise: i32,
    data: &GameData,
    wear_price: i32,
) -> Vec<u8> {
    let rows: Vec<_> = list
        .products
        .iter()
        .filter_map(|p| data.item_data.get(p.item_id).map(|t| (p, t)))
        .filter(|(_, t)| t.crystal_type.level() <= expertise && t.is_equipable())
        .collect();

    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SHOP_PREVIEW_LIST);
    w.write_u8(0xC0);
    w.write_u8(0x13);
    w.write_u8(0);
    w.write_u8(0);
    w.write_i32(int(adena));
    w.write_i32(list.list_id);
    w.write_i16(rows.len() as i16);
    for (p, t) in rows {
        w.write_i32(p.item_id);
        w.write_i16(t.type2 as i16);
        let body_part = if t.type1 != TYPE1_ITEM_QUESTITEM_ADENA {
            t.body_part
        } else {
            0
        };
        w.write_i16(body_part as i16);
        w.write_i32(wear_price);
    }
    w.into_bytes()
}
