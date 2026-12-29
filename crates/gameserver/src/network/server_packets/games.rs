//! The packets of the Monster Race Track.

use super::opcodes;
use commons::network::PacketWriter;

/// The monster race (0xDD). The two codes give the phase: `(-1, 0)` before the race, `(0,
/// 15322)` at the start and `(13765, -1)` during it. Each monster has its object id, NPC
/// id, height and radius, by lane. The 20 speeds are only sent if `code1` is 0. Otherwise
/// they are 0.
pub fn mon_race_info(
    code1: i32,
    code2: i32,
    monsters: &[(i32, i32, f64, f64); 8],
    speeds: &[[i32; 20]; 8],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MON_RACE_INFO);
    w.write_i32(code1);
    w.write_i32(code2);
    w.write_i32(8);
    for (i, &(object_id, display_id, coll_h, coll_r)) in monsters.iter().enumerate() {
        let y = 181875 + 58 * (7 - i as i32);
        w.write_i32(object_id);
        w.write_i32(display_id + 1_000_000);
        w.write_i32(14107); // origin X
        w.write_i32(y); // origin Y
        w.write_i32(-3566); // origin Z
        w.write_i32(12080); // end X
        w.write_i32(y); // end Y
        w.write_i32(-3566); // end Z
        w.write_f64(coll_h);
        w.write_f64(coll_r);
        w.write_i32(120);
        for &step in &speeds[i] {
            w.write_u8(if code1 == 0 { step as u8 } else { 0 });
        }
        w.write_i32(0);
    }
    w.into_bytes()
}

/// The item ids of all cursed weapons (0xFE 0x45).
pub fn ex_cursed_weapon_list(item_ids: &[i32]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_CURSED_WEAPON_LIST);
    w.write_i32(item_ids.len() as i32);
    for id in item_ids {
        w.write_i32(*id);
    }
    w.into_bytes()
}

/// Where the cursed weapons are (0xFE 0x46): for each its item id, whether a player holds
/// it (1) or it lies on the ground (0), and the place. The caller does not send an empty
/// list.
pub fn ex_cursed_weapon_location(entries: &[(i32, i32, i32, i32, i32)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_CURSED_WEAPON_LOCATION);
    if entries.is_empty() {
        w.write_i32(0);
        w.write_i32(0);
        return w.into_bytes();
    }
    w.write_i32(entries.len() as i32);
    for (item_id, activated, x, y, z) in entries {
        w.write_i32(*item_id);
        w.write_i32(*activated);
        w.write_i32(*x);
        w.write_i32(*y);
        w.write_i32(*z);
    }
    w.into_bytes()
}
