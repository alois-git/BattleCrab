//! Packets for the Olympiad and the heroes. There is none for the list of matches, which is
//! a normal dialog (`olympiad_observe2.htm`).

use commons::network::PacketWriter;

use super::opcodes;

pub mod olympiad_mode {
    pub const NONE: u8 = 0;
    pub const BLUE: u8 = 1;
    pub const RED: u8 = 2;
    pub const SPECTATOR: u8 = 3;
}

/// Changes the display for a fighter or a spectator (0xFE 0x2B).
pub fn ex_olympiad_mode(mode: u8) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_OLYMPIAD_MODE);
    w.write_u8(mode);
    w.into_bytes()
}

/// The name, class, HP and CP of a fighter (0xFE 0x29). `side` is 1 or 2. A fighter always
/// sees the opponent as 1.
pub fn ex_olympiad_user_info(
    side: u8,
    object_id: i32,
    name: &str,
    class_id: i32,
    hp: (i32, i32),
    cp: (i32, i32),
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_OLYMPIAD_USER_INFO);
    w.write_u8(side);
    w.write_i32(object_id);
    w.write_string(name);
    w.write_i32(class_id);
    w.write_i32(hp.0);
    w.write_i32(hp.1);
    w.write_i32(cp.0);
    w.write_i32(cp.1);
    w.into_bytes()
}

/// The match is over (0xFE 0x2C). It has no content.
pub fn ex_olympiad_match_end() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_OLYMPIAD_MATCH_END);
    w.into_bytes()
}

/// One hero row for [`ex_hero_list`].
pub struct HeroListRow {
    pub name: String,
    pub class_id: i32,
    pub clan_name: String,
    pub clan_crest: i32,
    pub ally_name: String,
    pub ally_crest: i32,
    pub count: i32,
}

/// The current heroes (0xFE 0x23).
pub fn ex_hero_list(heroes: &[HeroListRow]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_HERO_LIST);
    w.write_i32(heroes.len() as i32);
    for h in heroes {
        w.write_string(&h.name);
        w.write_i32(h.class_id);
        w.write_string(&h.clan_name);
        w.write_i32(h.clan_crest);
        w.write_string(&h.ally_name);
        w.write_i32(h.ally_crest);
        w.write_i32(h.count);
    }
    w.into_bytes()
}
