//! Enchant window server packets: `ChooseInventoryItem` (opens the enchant
//! window for a scroll) and `EnchantResult` (closes it with the outcome).

use commons::network::PacketWriter;

use super::opcodes;

/// CT_0 `ChooseInventoryItem` — tells the client to open the enchant window
/// for scroll `item_id` (sent by the `EnchantScrolls` item handler).
pub fn choose_inventory_item(item_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHOOSE_INVENTORY_ITEM);
    w.write_i32(item_id);
    w.into_bytes()
}

/// CT_0 `EnchantResult` — a single int: the item's new enchant level after a
/// successful enchant, `0` for every failure/cancel (`RequestEnchantItem`
/// sends `new EnchantResult(0)` on all other paths).
pub fn enchant_result(result: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ENCHANT_RESULT);
    w.write_i32(result);
    w.into_bytes()
}
