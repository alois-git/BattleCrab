//! Augmentation (variation) server packets, CT_0 layouts (`0xFE 0x50`–`0x57`):
//! the make/cancel windows, the per-slot confirm echoes, and the results.

use super::ex;
use super::opcodes;

/// CT_0 `ExShowVariationMakeWindow` — open the augment (make) UI. Empty body.
pub fn ex_show_variation_make_window() -> Vec<u8> {
    ex(opcodes::EX_SHOW_VARIATION_MAKE_WINDOW).into_bytes()
}

/// CT_0 `ExShowVariationCancelWindow` — open the augment-removal UI. Empty body.
pub fn ex_show_variation_cancel_window() -> Vec<u8> {
    ex(opcodes::EX_SHOW_VARIATION_CANCEL_WINDOW).into_bytes()
}

/// CT_0 `ExPutItemResultForVariationMake` — echo the weapon dropped into the
/// augment window's first slot: object id, item id, then a constant `1`.
pub fn ex_put_item_result_for_variation_make(item_obj_id: i32, item_id: i32) -> Vec<u8> {
    let mut w = ex(opcodes::EX_PUT_ITEM_RESULT_FOR_VARIATION_MAKE);
    w.write_i32(item_obj_id);
    w.write_i32(item_id);
    w.write_i32(1);
    w.into_bytes()
}

/// CT_0 `ExPutIntensiveResultForVariationMake` — echo the chosen life stone and
/// the gemstone fee it requires (refiner object id, life stone id, gemstone id,
/// gemstone count, then Java's constant `_unk2 = 1`).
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

/// CT_0 `ExPutCommissionResultForVariationMake` — echo the gemstone fee placed
/// in the window: gemstone object id, `0`, count, `0`, `1`.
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

/// CT_0 `ExVariationResult` — the augment outcome: the low (`stat12`) and high
/// (`stat34`) 16-bit halves of the augmentation id and `1` success / `0` fail.
pub fn ex_variation_result(stat12: i32, stat34: i32, success: bool) -> Vec<u8> {
    let mut w = ex(opcodes::EX_VARIATION_RESULT);
    w.write_i32(stat12);
    w.write_i32(stat34);
    w.write_i32(i32::from(success));
    w.into_bytes()
}

/// CT_0 `ExPutItemResultForVariationCancel` — echo the augmented item dropped
/// into the cancel window with the adena price. The three constants are
/// written verbatim by Java (`0x40A97712`, object id, `0x27`, `0x2006`).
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

/// CT_0 `ExVariationCancelResult` — `closeWindow = 1`, then `1` success / `0`
/// failure.
pub fn ex_variation_cancel_result(success: bool) -> Vec<u8> {
    let mut w = ex(opcodes::EX_VARIATION_CANCEL_RESULT);
    w.write_i32(1);
    w.write_i32(i32::from(success));
    w.into_bytes()
}
