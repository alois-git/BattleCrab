//! Packets for party rooms.

use commons::network::PacketWriter;

use super::ex;
use super::opcodes;

/// One member of a party room. `member_type` is 1 for the leader, 2 for a member of the
/// leader's party and 0 for all others.
pub struct RoomMemberView {
    pub object_id: i32,
    pub name: String,
    pub class_id: i32,
    pub level: i32,
    pub member_type: i32,
}

/// One room row of the room-list packet.
pub struct RoomListView {
    pub id: i32,
    pub title: String,
    /// The room's location (the owner's community-board region).
    pub location: i32,
    pub min_level: i32,
    pub max_level: i32,
    pub max_members: i32,
    pub member_count: i32,
    pub owner_name: String,
}

/// One row of the looking-for-party list.
pub struct WaitingPlayerView {
    pub name: String,
    pub class_id: i32,
    pub level: i32,
}

/// The list of party rooms (0x96). The first int is 1 if there are any.
pub fn list_party_waiting(rooms: &[RoomListView]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PARTY_MATCH_LIST);
    w.write_i32(i32::from(!rooms.is_empty()));
    w.write_i32(rooms.len() as i32);
    for room in rooms {
        w.write_i32(room.id);
        w.write_string(&room.title);
        w.write_i32(room.location);
        w.write_i32(room.min_level);
        w.write_i32(room.max_level);
        w.write_i32(room.max_members);
        w.write_i32(room.member_count);
        w.write_string(&room.owner_name);
    }
    w.into_bytes()
}

/// The settings of the party room (0x97).
#[allow(clippy::too_many_arguments)]
pub fn party_match_detail(
    room_id: i32,
    max_members: i32,
    min_level: i32,
    max_level: i32,
    loot_type: i32,
    location: i32,
    title: &str,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PARTY_MATCH_DETAIL);
    w.write_i32(room_id);
    w.write_i32(max_members);
    w.write_i32(min_level);
    w.write_i32(max_level);
    w.write_i32(loot_type);
    w.write_i32(location);
    w.write_string(title);
    w.into_bytes()
}

/// All members of a party room (0xFE 0x0E). `mode` is 1 for a new room, 0 for joining and 2
/// for opening the window again. `location` is that of the room and is sent for every
/// member. Each member ends with a 0.
pub fn ex_party_room_member(mode: i32, location: i32, members: &[RoomMemberView]) -> Vec<u8> {
    let mut w = ex(opcodes::EX_PARTY_ROOM_MEMBER);
    w.write_i32(mode);
    w.write_i32(members.len() as i32);
    for m in members {
        w.write_i32(m.object_id);
        w.write_string(&m.name);
        w.write_i32(m.class_id);
        w.write_i32(m.level);
        w.write_i32(location);
        w.write_i32(m.member_type);
        w.write_i32(0);
    }
    w.into_bytes()
}

/// A member of the party room changed (0xFE 0x10). `mode` is 0 for a new member, 1 for a
/// change and 2 for a member who left.
pub fn ex_manage_party_room_member(mode: i32, location: i32, m: &RoomMemberView) -> Vec<u8> {
    let mut w = ex(opcodes::EX_MANAGE_PARTY_ROOM_MEMBER);
    w.write_i32(mode);
    w.write_i32(m.object_id);
    w.write_string(&m.name);
    w.write_i32(m.class_id);
    w.write_i32(m.level);
    w.write_i32(location);
    w.write_i32(m.member_type);
    w.into_bytes()
}

/// Closes the window of the party room (0xFE 0x0F). It has no content.
pub fn ex_close_party_room() -> Vec<u8> {
    ex(opcodes::EX_CLOSE_PARTY_ROOM).into_bytes()
}

/// Asks a player to join a party room (0xFE 0x34).
pub fn ex_ask_join_party_room(inviter_name: &str) -> Vec<u8> {
    let mut w = ex(opcodes::EX_ASK_JOIN_PARTY_ROOM);
    w.write_string(inviter_name);
    w.into_bytes()
}

/// The players who are looking for a party (0xFE 0x35). `None` sends an empty list.
pub fn ex_list_party_matching_waiting_room(players: Option<&[WaitingPlayerView]>) -> Vec<u8> {
    let mut w = ex(opcodes::EX_LIST_PARTY_MATCHING_WAITING_ROOM);
    let Some(players) = players else {
        w.write_i32(0);
        w.write_i32(0);
        return w.into_bytes();
    };
    w.write_i32(1);
    w.write_i32(players.len() as i32);
    for p in players {
        w.write_string(&p.name);
        w.write_i32(p.class_id);
        w.write_i32(p.level);
    }
    w.into_bytes()
}
