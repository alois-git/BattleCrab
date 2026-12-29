//! Enchant window server packets: `ChooseInventoryItem` (opens the enchant
//! window for a scroll) and `EnchantResult` (closes it with the outcome).

use commons::network::PacketWriter;

use super::opcodes;

/// Opens the enchant window for a scroll (0x6F).
pub fn choose_inventory_item(item_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHOOSE_INVENTORY_ITEM);
    w.write_i32(item_id);
    w.into_bytes()
}

/// The result of enchanting an item (0x81): the new level, or 0 if it failed or was
/// cancelled.
pub fn enchant_result(result: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ENCHANT_RESULT);
    w.write_i32(result);
    w.into_bytes()
}
