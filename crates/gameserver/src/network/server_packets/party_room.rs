//! Party matching room packets — CT_0 `ListPartyWating`, `PartyMatchDetail`,
//! `ExPartyRoomMember`, `ExManagePartyRoomMember`, `ExClosePartyRoom`,
//! `ExAskJoinPartyRoom` and `ExListPartyMatchingWaitingRoom`.

use commons::network::PacketWriter;

use super::ex;
use super::opcodes;

/// One member row of a room. `member_type` is CT_0's per-member marker:
/// 1 = room owner, 2 = in the owner's party, 0 = anyone else.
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

/// `ListPartyWating` — the room browser. The leading int is 1 when any room
/// is listed, else 0.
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

/// `PartyMatchDetail` — the room's own settings panel.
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

/// `ExPartyRoomMember` — the full member list. `mode` is the caller's
/// marker (CT_0: 1 on creation, 0 on joining, 2 when re-opening the window);
/// `location` is the room's location, written for every member. Each row ends
/// with CT_0's instance-data int, always 0.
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

/// `ExManagePartyRoomMember` — one member row changed: `mode` 0 = joined,
/// 1 = changed (leader swap, party join), 2 = left.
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

/// `ExClosePartyRoom` — close the room window. No body.
pub fn ex_close_party_room() -> Vec<u8> {
    ex(opcodes::EX_CLOSE_PARTY_ROOM).into_bytes()
}

/// `ExAskJoinPartyRoom` — the invite confirmation dialog.
pub fn ex_ask_join_party_room(inviter_name: &str) -> Vec<u8> {
    let mut w = ex(opcodes::EX_ASK_JOIN_PARTY_ROOM);
    w.write_string(inviter_name);
    w.into_bytes()
}

/// `ExListPartyMatchingWaitingRoom` — the looking-for-party list. `None`
/// (CT_0's `mode == 0`) writes the empty `0, 0` form; otherwise page 1 and
/// every row.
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
