//! Merchant shop packets, CT_0 (Interlude) layouts: `BuyList` (the buy
//! window), `SellList` (the sell window, opened by the `Sell` bypass) and
//! `ShopPreviewList` (the `Wear` try-on window). Every count and price is an
//! `int` on the wire.

use commons::network::PacketWriter;

use crate::data::GameData;
use crate::data::buy_list_data::{BuyList, Product};
use crate::model::inventory::Inventory;
use crate::network::server_packets::opcodes;

/// `ItemTemplate.TYPE1_ITEM_QUESTITEM_ADENA`.
const TYPE1_ITEM_QUESTITEM_ADENA: i32 = 4;

/// `Int` clamp for the long-valued model fields CT_0 writes as `int`.
fn int(v: i64) -> i32 {
    v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// CT_0 `BuyList` — the merchant buy window.
///
/// `castle_tax_rate` is the merchant's castle buy-tax fraction (0 when the
/// caller asks for an untaxed window — the mercenary manager's lists, the GM
/// shop, the community board); it is added to the product's own `baseTax`
/// before the per-unit price is written. `stock` answers `Product.getCount()`
/// for each product — 0 for an unlimited one, the remaining count otherwise.
///
/// Java writes `_list.size()` for the entry count and *then* skips every
/// sold-out product, so its own packet claims more rows than it carries.
/// Counting after the filter, as here, is the only way the client parses it.
pub fn buy_list(
    list: &BuyList,
    adena: i64,
    data: &GameData,
    castle_tax_rate: f64,
    siege_guards_price_rate: f64,
    stock: impl Fn(&Product) -> i64,
) -> Vec<u8> {
    let products: Vec<_> = list
        .products
        .iter()
        .map(|p| (p, stock(p)))
        // `if ((product.getCount() > 0) || !product.hasLimitedStock())` — a
        // sold-out line leaves the window entirely until it restocks.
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
        let price = p.price_at(t, siege_guards_price_rate) as f64
            * (1.0 + castle_tax_rate + f64::from(p.base_tax) / 100.0);
        w.write_i32(int(price as i64));
    }
    w.into_bytes()
}

/// CT_0 `SellList` — the merchant sell window: every unequipped item whose
/// template is sellable, except the collar of the currently summoned pet
/// (`active_pet_collar` is that collar's **object** id). Each row carries
/// reference price / 2 as the unit price.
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

/// CT_0 `ShopPreviewList` — the `Wear` try-on window: the buy list's equipable
/// products at or below the player's expertise grade (`expertise` =
/// `CrystalType.getLevel()` ceiling), each at the flat `wear_price`.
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
