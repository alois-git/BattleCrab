//! Henna / dye symbol packets (G16). Ports of CT_0 `serverpackets/HennaInfo`,
//! `HennaEquipList`, `HennaRemoveList`, `HennaItemDrawInfo`,
//! `HennaItemRemoveInfo`. The runtime flow lives in `game_loop/character/henna.rs`.
//!
//! Interlude carries only six stats (STR/CON/DEX/INT/MEN/WIT), and every count
//! and fee is an int.

use commons::network::PacketWriter;

use super::opcodes;

/// One dye line for the equip/remove windows: `(dye_id, dye_item_id, count,
/// fee, allowed)` — `count`/`fee` are the wear or cancel figures per window.
pub type HennaLine = (i32, i32, i64, i64, bool);

/// The player's six worn-henna stat sums, in the packet's INT/STR/CON/MEN/DEX/WIT
/// wire order.
#[derive(Debug, Clone, Copy, Default)]
pub struct HennaStatWire {
    pub int_: i16,
    pub str_: i16,
    pub con: i16,
    pub men: i16,
    pub dex: i16,
    pub wit: i16,
}

/// Interlude adena, counts and fees are ints.
fn int(v: i64) -> i32 {
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// Port of CT_0 `serverpackets/HennaInfo` — the worn-dye panel: per-stat totals
/// (bytes), the class's slot count (`HennaList.getMaxSlots`), and the worn dye
/// ids, each followed by CT_0's constant `1`.
pub fn henna_info(sums: HennaStatWire, max_slots: i32, dye_ids: &[i32]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::HENNA_INFO);
    for v in [sums.int_, sums.str_, sums.con, sums.men, sums.dex, sums.wit] {
        w.write_u8(v as u8);
    }
    w.write_i32(max_slots);
    w.write_i32(dye_ids.len() as i32);
    for &dye_id in dye_ids {
        w.write_i32(dye_id);
        w.write_i32(1);
    }
    w.into_bytes()
}

fn write_henna_lines(w: &mut PacketWriter, lines: &[HennaLine]) {
    for &(dye_id, item_id, count, fee, allowed) in lines {
        w.write_i32(dye_id);
        w.write_i32(item_id);
        w.write_i32(int(count));
        w.write_i32(int(fee));
        w.write_i32(i32::from(allowed));
    }
}

/// Port of CT_0 `serverpackets/HennaEquipList` — the draw window: dyes the
/// player's class may wear and currently holds the item for.
///
/// CT_0 writes the size of the *unfiltered* class list but only the rows the
/// player holds a dye for; the count here is the rows actually written, so the
/// client never reads past the packet.
pub fn henna_equip_list(adena: i64, lines: &[HennaLine]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::HENNA_EQUIP_LIST);
    w.write_i32(int(adena));
    w.write_i32(3); // available equip slots
    w.write_i32(lines.len() as i32);
    write_henna_lines(&mut w, lines);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/HennaRemoveList` — the remove window: the worn
/// dyes, after the empty-slot count and `|empty - 3|`.
pub fn henna_remove_list(adena: i64, empty_slots: i32, lines: &[HennaLine]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::HENNA_REMOVE_LIST);
    w.write_i32(int(adena));
    w.write_i32(empty_slots);
    w.write_i32((empty_slots - 3).abs());
    write_henna_lines(&mut w, lines);
    w.into_bytes()
}

/// Six `(current: i32, preview)` stat pairs, INT/STR/CON/MEN/DEX/WIT order,
/// for the item-info previews (the preview goes on the wire as a byte).
pub type StatPreview = [(i32, i16); 6];

fn write_preview(w: &mut PacketWriter, line: HennaLine, adena: i64, stats: &StatPreview) {
    write_henna_lines(w, &[line]);
    w.write_i32(int(adena));
    for &(current, preview) in stats {
        w.write_i32(current);
        w.write_u8(preview as u8);
    }
}

/// Port of CT_0 `serverpackets/HennaItemDrawInfo` — the "draw this dye"
/// preview: costs + the current vs. after-adding stat columns.
pub fn henna_item_draw_info(
    dye_id: i32,
    item_id: i32,
    count: i64,
    fee: i64,
    allowed: bool,
    adena: i64,
    stats: &StatPreview,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::HENNA_ITEM_INFO);
    write_preview(&mut w, (dye_id, item_id, count, fee, allowed), adena, stats);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/HennaItemRemoveInfo` — the "remove this dye"
/// preview.
pub fn henna_item_remove_info(
    dye_id: i32,
    item_id: i32,
    count: i64,
    fee: i64,
    allowed: bool,
    adena: i64,
    stats: &StatPreview,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::HENNA_ITEM_REMOVE_INFO);
    write_preview(&mut w, (dye_id, item_id, count, fee, allowed), adena, stats);
    w.into_bytes()
}
