//! Packets for augmenting weapons.

use super::ex;
use super::opcodes;

/// Opens the window for augmenting a weapon (0xFE 0x50). It has no content.
pub fn ex_show_variation_make_window() -> Vec<u8> {
    ex(opcodes::EX_SHOW_VARIATION_MAKE_WINDOW).into_bytes()
}

/// Opens the window for removing an augmentation (0xFE 0x51). It has no content.
pub fn ex_show_variation_cancel_window() -> Vec<u8> {
    ex(opcodes::EX_SHOW_VARIATION_CANCEL_WINDOW).into_bytes()
}

/// Accepts the weapon that was put into the window (0xFE 0x52): object id, item id and a 1.
pub fn ex_put_item_result_for_variation_make(item_obj_id: i32, item_id: i32) -> Vec<u8> {
    let mut w = ex(opcodes::EX_PUT_ITEM_RESULT_FOR_VARIATION_MAKE);
    w.write_i32(item_obj_id);
    w.write_i32(item_id);
    w.write_i32(1);
    w.into_bytes()
}

/// Accepts the life stone (0xFE 0x53) and tells which gemstones and how many are needed.
/// The last number is always 1.
pub fn ex_put_intensive_result_for_variation_make(
    refiner_obj_id: i32,
    lifestone_item_id: i32,
    gemstone_item_id: i32,
    gemstone_count: i32,
) -> Vec<u8> {
    let mut w = ex(opcodes::EX_PUT_INTENSIVE_RESULT_FOR_VARIATION_MAKE);
    w.write_i32(refiner_obj_id);
    w.write_i32(lifestone_item_id);
    w.write_i32(gemstone_item_id);
    w.write_i32(gemstone_count);
    w.write_i32(1);
    w.into_bytes()
}

/// Accepts the gemstones (0xFE 0x54): object id, 0, count, 0 and 1.
pub fn ex_put_commission_result_for_variation_make(
    gemstone_obj_id: i32,
    gemstone_count: i32,
) -> Vec<u8> {
    let mut w = ex(opcodes::EX_PUT_COMMISSION_RESULT_FOR_VARIATION_MAKE);
    w.write_i32(gemstone_obj_id);
    w.write_i32(0);
    w.write_i32(gemstone_count);
    w.write_i32(0);
    w.write_i32(1);
    w.into_bytes()
}

/// The result of augmenting (0xFE 0x55): the lower and the upper half of the augmentation
/// id, and 1 if it worked or 0 if it failed.
pub fn ex_variation_result(stat12: i32, stat34: i32, success: bool) -> Vec<u8> {
    let mut w = ex(opcodes::EX_VARIATION_RESULT);
    w.write_i32(stat12);
    w.write_i32(stat34);
    w.write_i32(i32::from(success));
    w.into_bytes()
}

/// Accepts the weapon whose augmentation should be removed, and tells the price in adena
/// (0xFE 0x56). The three other numbers are always the same.
pub fn ex_put_item_result_for_variation_cancel(item_obj_id: i32, price: i32) -> Vec<u8> {
    let mut w = ex(opcodes::EX_PUT_ITEM_RESULT_FOR_VARIATION_CANCEL);
    w.write_i32(0x40A9_7712);
    w.write_i32(item_obj_id);
    w.write_i32(0x27);
    w.write_i32(0x2006);
    w.write_i64(i64::from(price));
    w.write_i32(1);
    w.into_bytes()
}

/// The result of removing an augmentation (0xFE 0x57). The first 1 closes the window. The
/// second number is 1 if it worked and 0 if not.
pub fn ex_variation_cancel_result(success: bool) -> Vec<u8> {
    let mut w = ex(opcodes::EX_VARIATION_CANCEL_RESULT);
    w.write_i32(1);
    w.write_i32(i32::from(success));
    w.into_bytes()
}
