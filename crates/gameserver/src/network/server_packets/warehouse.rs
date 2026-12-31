//! Packets for warehouses and for sending items to another character of the account. All
//! counts are 32-bit numbers. An item is written differently here than in the lists of
//! items.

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
    w.write_i16(item.custom_type2 as i16);
    w.write_i16(0);
    w.write_i32(item.object_id);
    let augmentation = item_augmentation_id(item);
    if augmentation != 0 {
        w.write_i32(augmentation & 0xFFFF);
        w.write_i32(augmentation >> 16);
    } else {
        w.write_i64(0);
    }
}

/// Opens the window for putting items into a warehouse (0x41): the type of the warehouse,
/// the player's adena and the items that can go in.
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

/// Opens the window for taking items out of a warehouse (0x42): the type of the warehouse,
/// the player's adena and the items in it.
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

/// The other characters of the account, to choose who gets the items (0xC2).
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

/// The items that can be sent to the chosen character, and the player's adena (0xC3).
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
