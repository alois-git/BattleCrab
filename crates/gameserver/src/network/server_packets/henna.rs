//! Packets for dyes. `game_loop/character/henna.rs` has the rules.

use commons::network::PacketWriter;

use super::opcodes;

/// One dye in the windows for adding and removing: `(dye_id, dye_item_id, count, fee,
/// allowed)`.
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

/// The dyes the player wears (0xE4): the total for each stat, the number of slots and the
/// dyes, each followed by a 1.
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

/// The dyes that the player's class can wear and the player has with them (0xE2). The count
/// must be that of the lines sent, or the client reads past the end of the packet.
pub fn henna_equip_list(adena: i64, lines: &[HennaLine]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::HENNA_EQUIP_LIST);
    w.write_i32(int(adena));
    w.write_i32(3); // available equip slots
    w.write_i32(lines.len() as i32);
    write_henna_lines(&mut w, lines);
    w.into_bytes()
}

/// The dyes that can be removed (0xE5). The number of empty slots comes first, followed by
/// `|empty - 3|`.
pub fn henna_remove_list(adena: i64, empty_slots: i32, lines: &[HennaLine]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::HENNA_REMOVE_LIST);
    w.write_i32(int(adena));
    w.write_i32(empty_slots);
    w.write_i32((empty_slots - 3).abs());
    write_henna_lines(&mut w, lines);
    w.into_bytes()
}

/// The current and the new value of INT, STR, CON, MEN, DEX and WIT. The new value is sent
/// as one byte.
pub type StatPreview = [(i32, i16); 6];

fn write_preview(w: &mut PacketWriter, line: HennaLine, adena: i64, stats: &StatPreview) {
    write_henna_lines(w, &[line]);
    w.write_i32(int(adena));
    for &(current, preview) in stats {
        w.write_i32(current);
        w.write_u8(preview as u8);
    }
}

/// Shows a dye before it is drawn (0xE3): its cost, and the stats now and afterwards.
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

/// Shows a dye before it is removed (0xE6).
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
