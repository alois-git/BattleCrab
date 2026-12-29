//! Fishing packets (CT_0 layouts): `ExFishingStart` (the bob appearing) and
//! `ExFishingEnd` (the line reeled in).

use commons::network::PacketWriter;

use super::opcodes;

/// Port of CT_0 `serverpackets/ExFishingStart` — the bob lands at `bait`.
/// Broadcast so onlookers see it. `fish_type` is the hooked fish's group and
/// `night_lure` whether a night lure is in use. The ranking button opens the
/// Fishing Championship.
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

/// Port of CT_0 `serverpackets/ExFishingStartCombat` — the fish bit: the
/// mini-game's time, the fish HP, its mode (0 resting, 1 fighting), the lure
/// type (0 beginner, 1 normal, 2 night) and the deceptive mode.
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

/// Port of CT_0 `serverpackets/ExFishingHpRegen` — one update of the
/// mini-game: the time left, the fish HP, its mode, how the last move went
/// (0 none, 1 success, 2 failure), the animation, the mastery penalty and the
/// HP bar colour (the deceptive mode).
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
