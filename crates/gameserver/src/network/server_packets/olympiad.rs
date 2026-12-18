//! Grand Olympiad packets (CT_0 layouts): `ExOlympiadMode` (the fighter /
//! spectator HUD), `ExOlympiadUserInfo` (the opponent's HP/CP bars),
//! `ExOlympiadMatchEnd` and `ExHeroList`.
//!
//! CT_0 has no match-list packet: the spectator's arena picker is an
//! `NpcHtmlMessage` (`olympiad_observe2.htm`, see `game_loop::olympiad`).

use commons::network::PacketWriter;

use super::opcodes;

/// CT_0 `OlympiadMode`: `NONE`, `BLUE`, `RED`, `SPECTATOR` (the ordinal goes on
/// the wire).
pub mod olympiad_mode {
    pub const NONE: u8 = 0;
    pub const BLUE: u8 = 1;
    pub const RED: u8 = 2;
    pub const SPECTATOR: u8 = 3;
}

/// Port of CT_0 `ExOlympiadMode` — the client swaps its HUD/camera for the
/// given [`olympiad_mode`].
pub fn ex_olympiad_mode(mode: u8) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_OLYMPIAD_MODE);
    w.write_u8(mode);
    w.into_bytes()
}

/// Port of CT_0 `ExOlympiadUserInfo` — one fighter's name/class and HP/CP
/// bars; `side` is 1 or 2 (a fighter always sees the opponent as side 1).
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

/// Port of CT_0 `ExOlympiadMatchEnd` — no body.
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

/// Port of CT_0 `ExHeroList`: the roll of currently-crowned heroes shown by
/// the Monument of Heroes / Olympiad Manager.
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
