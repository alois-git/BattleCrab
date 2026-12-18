//! Party packets — CT_0 Interlude layouts.

use commons::network::PacketWriter;

use super::opcodes;

/// The per-member fields the party-window packets write, gathered from the
/// member's components by `game_loop/party`.
#[derive(Debug, Clone)]
pub struct PartyMemberView {
    pub object_id: i32,
    pub name: String,
    pub cp: i32,
    pub max_cp: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub mp: i32,
    pub max_mp: i32,
    pub level: i32,
    pub class_id: i32,
    pub race: i32,
}

/// `AskJoinParty` — the invite dialog: requestor name + the party
/// distribution (loot) type id.
pub fn ask_join_party(requestor_name: &str, loot_rule_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ASK_JOIN_PARTY);
    w.write_string(requestor_name);
    w.write_i32(loot_rule_id);
    w.into_bytes()
}

/// `JoinParty` — the invitee's answer echoed to the requestor.
pub fn join_party(response: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::JOIN_PARTY);
    w.write_i32(response);
    w.into_bytes()
}

/// Object id, name, CP/HP/MP pairs, level and class — the member block all
/// three party-window packets share.
fn write_party_member(w: &mut PacketWriter, m: &PartyMemberView) {
    w.write_i32(m.object_id);
    w.write_string(&m.name);
    w.write_i32(m.cp);
    w.write_i32(m.max_cp);
    w.write_i32(m.hp);
    w.write_i32(m.max_hp);
    w.write_i32(m.mp);
    w.write_i32(m.max_mp);
    w.write_i32(m.level);
    w.write_i32(m.class_id);
}

/// `PartySmallWindowAll` — the receiver's full party window (every member
/// **except the receiver**, in party order).
pub fn party_small_window_all(
    leader_object_id: i32,
    loot_rule_id: i32,
    others: &[PartyMemberView],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PARTY_SMALL_WINDOW_ALL);
    w.write_i32(leader_object_id);
    w.write_i32(loot_rule_id);
    w.write_i32(others.len() as i32);
    for m in others {
        write_party_member(&mut w, m);
        w.write_i32(0);
        w.write_i32(m.race);
    }
    w.into_bytes()
}

/// `PartySmallWindowAdd` — one new member for the existing members' windows.
pub fn party_small_window_add(
    leader_object_id: i32,
    loot_rule_id: i32,
    member: &PartyMemberView,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PARTY_SMALL_WINDOW_ADD);
    w.write_i32(leader_object_id);
    w.write_i32(loot_rule_id);
    write_party_member(&mut w, member);
    w.write_i32(0);
    w.write_i32(0);
    w.into_bytes()
}

/// `PartySmallWindowDelete`.
pub fn party_small_window_delete(object_id: i32, name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PARTY_SMALL_WINDOW_DELETE);
    w.write_i32(object_id);
    w.write_string(name);
    w.into_bytes()
}

/// `PartySmallWindowDeleteAll`.
pub fn party_small_window_delete_all() -> Vec<u8> {
    vec![opcodes::PARTY_SMALL_WINDOW_DELETE_ALL]
}

/// `PartySmallWindowUpdate` — the full member block (CT_0 has no
/// per-field mask) for the other members' windows.
pub fn party_small_window_update(m: &PartyMemberView) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PARTY_SMALL_WINDOW_UPDATE);
    write_party_member(&mut w, m);
    w.into_bytes()
}

/// `PartyMemberPosition` — the 12 s member-location refresh.
pub fn party_member_position(locations: &[(i32, i32, i32, i32)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PARTY_MEMBER_POSITION);
    w.write_i32(locations.len() as i32);
    for &(object_id, x, y, z) in locations {
        w.write_i32(object_id);
        w.write_i32(x);
        w.write_i32(y);
        w.write_i32(z);
    }
    w.into_bytes()
}

/// `PartySpelled` — a party member's (or their summon's) buff icons for the
/// party window. `kind` is 0 for a player, 1 for a pet, 2 for a servitor;
/// each effect is `(display skill id, display level, remaining seconds)`.
pub fn party_spelled(kind: i32, object_id: i32, effects: &[(i32, i32, i32)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PARTY_SPELLED);
    w.write_i32(kind);
    w.write_i32(object_id);
    w.write_i32(effects.len() as i32);
    for &(skill_id, level, time) in effects {
        w.write_i32(skill_id);
        w.write_i16(level as i16);
        w.write_i32(time);
    }
    w.into_bytes()
}
