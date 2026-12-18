//! Warehouse window packets, CT_0 (Interlude) layouts: `WareHouseDepositList`
//! (the player's inventory items available to deposit),
//! `WareHouseWithdrawalList` (the warehouse contents), and the freight pair
//! `PackageToList` / `PackageSendableList`. Every count is an `int`; the rows
//! are warehouse-specific, not the shared item block.

use commons::network::PacketWriter;

use super::opcodes;
use crate::data::item_data::template::ItemTemplate;
use crate::model::inventory::ItemInstance;
use crate::network::enter_world::item_augmentation_id;

/// `WareHouseDepositList`/`WareHouseWithdrawalList` `whType` values.
pub const WH_TYPE_PRIVATE: i16 = 1;
pub const WH_TYPE_CLAN: i16 = 2;
pub const WH_TYPE_FREIGHT: i16 = 4;

fn int(v: i64) -> i32 {
    v.clamp(0, i64::from(i32::MAX)) as i32
}

/// The row both warehouse lists share: type1, object id, item id, count,
/// type2, customType1, body part, enchant, `0`, customType2, object id again,
/// then the augmentation split into its low and high 16 bits (or a zero long).
fn write_warehouse_row(w: &mut PacketWriter, item: &ItemInstance, template: &ItemTemplate) {
    w.write_i16(template.type1 as i16);
    w.write_i32(item.object_id);
    w.write_i32(item.item_id);
    w.write_i32(int(item.count));
    w.write_i16(template.type2 as i16);
    w.write_i16(item.custom_type1 as i16);
    w.write_i32(template.body_part);
    w.write_i16(item.enchant_level as i16);
    w.write_i16(0);
    w.write_i16(item.custom_type2 as i16);
    w.write_i32(item.object_id);
    let augmentation = item_augmentation_id(item);
    if augmentation != 0 {
        w.write_i32(augmentation & 0xFFFF);
        w.write_i32(augmentation >> 16);
    } else {
        w.write_i64(0);
    }
}

/// CT_0 `WareHouseDepositList` — the deposit window: `whType`, the player's
/// adena, then the inventory items that can go into the warehouse.
pub fn warehouse_deposit_list(
    wh_type: i16,
    adena: i64,
    items: &[(&ItemInstance, &ItemTemplate)],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::WAREHOUSE_DEPOSIT_LIST);
    w.write_i16(wh_type);
    w.write_i32(int(adena));
    w.write_i16(items.len() as i16);
    for (item, template) in items {
        write_warehouse_row(&mut w, item, template);
    }
    w.into_bytes()
}

/// CT_0 `WareHouseWithdrawalList` — the withdraw window: `whType`, the
/// player's adena, then the warehouse contents.
pub fn warehouse_withdrawal_list(
    wh_type: i16,
    adena: i64,
    items: &[(&ItemInstance, &ItemTemplate)],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::WAREHOUSE_WITHDRAW_LIST);
    w.write_i16(wh_type);
    w.write_i32(int(adena));
    w.write_i16(items.len() as i16);
    for (item, template) in items {
        write_warehouse_row(&mut w, item, template);
    }
    w.into_bytes()
}

/// CT_0 `PackageToList` — the freight "send to" chooser: every other
/// character on the account, by object id and name.
pub fn package_to_list(chars: &[(i32, String)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PACKAGE_TO_LIST);
    w.write_i32(chars.len() as i32);
    for (object_id, name) in chars {
        w.write_i32(*object_id);
        w.write_string(name);
    }
    w.into_bytes()
}

/// CT_0 `PackageSendableList` — the sender's freightable items and adena, for
/// the character chosen in [`package_to_list`]. Rows: type1, object id, item
/// id, count, type2, `0`, body part, enchant, `0`, `0`, object id again.
pub fn package_sendable_list(
    recipient_object_id: i32,
    adena: i64,
    items: &[(&ItemInstance, &ItemTemplate)],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PACKAGE_SENDABLE_LIST);
    w.write_i32(recipient_object_id);
    w.write_i32(int(adena));
    w.write_i32(items.len() as i32);
    for (item, template) in items {
        w.write_i16(template.type1 as i16);
        w.write_i32(item.object_id);
        w.write_i32(item.item_id);
        w.write_i32(int(item.count));
        w.write_i16(template.type2 as i16);
        w.write_i16(0);
        w.write_i32(template.body_part);
        w.write_i16(item.enchant_level as i16);
        w.write_i16(0);
        w.write_i16(0);
        w.write_i32(item.object_id);
    }
    w.into_bytes()
}
