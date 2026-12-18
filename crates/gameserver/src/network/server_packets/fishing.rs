//! Fishing packets (CT_0 layouts): `ExFishingStart` (the bob appearing) and
//! `ExFishingEnd` (the line reeled in).

use commons::network::PacketWriter;

use super::opcodes;

/// Port of CT_0 `serverpackets/ExFishingStart` — the bob lands at `bait`.
/// Broadcast so onlookers see it. `fish_type` is the hooked fish's group and
/// `night_lure` whether a night lure is in use.
pub fn ex_fishing_start(
    player_object_id: i32,
    fish_type: i32,
    bait: (i32, i32, i32),
    night_lure: bool,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_FISHING_START);
    w.write_i32(player_object_id);
    w.write_i32(fish_type);
    w.write_i32(bait.0);
    w.write_i32(bait.1);
    w.write_i32(bait.2);
    w.write_u8(u8::from(night_lure));
    w.write_u8(0); // show fish rank result button
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/ExFishingEnd` — the line reeled in; `win` is
/// whether the fish was caught.
pub fn ex_fishing_end(player_object_id: i32, win: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_FISHING_END);
    w.write_i32(player_object_id);
    w.write_u8(u8::from(win));
    w.into_bytes()
}
