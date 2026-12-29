//! The packets for fishing.

use commons::network::PacketWriter;

use super::opcodes;

/// The bait lands in the water at `bait` (0xFE 0x13). Others nearby see it too. `fish_type`
/// is the group of the fish. One button opens the Fishing Championship.
pub fn ex_fishing_start(
    player_object_id: i32,
    fish_type: i32,
    bait: (i32, i32, i32),
    night_lure: bool,
    has_ranking_button: bool,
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
    w.write_u8(u8::from(has_ranking_button));
    w.into_bytes()
}

/// The fishing line comes back in (0xFE 0x14). `win` is true if the fish was caught.
pub fn ex_fishing_end(player_object_id: i32, win: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_FISHING_END);
    w.write_i32(player_object_id);
    w.write_u8(u8::from(win));
    w.into_bytes()
}

/// A fish bites (0xFE 0x15): the time and the fish's HP, whether it rests (0) or fights
/// (1), the lure (0 beginner, 1 normal, 2 night), and whether the fish tricks the player.
pub fn ex_fishing_start_combat(
    player_object_id: i32,
    time: i32,
    hp: i32,
    mode: u8,
    lure_type: u8,
    deceptive_mode: u8,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_FISHING_START_COMBAT);
    w.write_i32(player_object_id);
    w.write_i32(time);
    w.write_i32(hp);
    w.write_u8(mode);
    w.write_u8(lure_type);
    w.write_u8(deceptive_mode);
    w.into_bytes()
}

/// The state of the fight with a fish (0xFE 0x16): time, HP, whether it rests or fights,
/// and the result of the last action (0 none, 1 worked, 2 failed). Then the animation, the
/// penalty for low skill, and the color of the HP bar.
#[allow(clippy::too_many_arguments)]
pub fn ex_fishing_hp_regen(
    player_object_id: i32,
    time: i32,
    fish_hp: i32,
    hp_mode: u8,
    good_use: u8,
    anim: u8,
    penalty: i32,
    hp_bar_color: u8,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_FISHING_HP_REGEN);
    w.write_i32(player_object_id);
    w.write_i32(time);
    w.write_i32(fish_hp);
    w.write_u8(hp_mode);
    w.write_u8(good_use);
    w.write_u8(anim);
    w.write_i32(penalty);
    w.write_u8(hp_bar_color);
    w.into_bytes()
}
