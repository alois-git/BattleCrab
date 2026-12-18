//! Friend packets — CT_0 `FriendList`, `L2Friend`, `FriendStatusPacket`,
//! `FriendAddRequest` and `L2FriendSay`. Interlude has no block-list packet:
//! the ignore list is printed as system messages (`BlockList.sendListToOwner`).

use commons::network::PacketWriter;

use super::opcodes;

/// One friend entry + live online flag, assembled by `game_loop/social/friends.rs`.
pub struct FriendEntry {
    pub char_id: i32,
    pub name: String,
    pub online: bool,
}

/// `FriendList` (0xFA) — the enter-world friend roster.
pub fn friend_list(entries: &[FriendEntry]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::FRIEND_LIST);
    w.write_i32(entries.len() as i32);
    for e in entries {
        w.write_i32(e.char_id);
        w.write_string(&e.name);
        w.write_i32(e.online as i32);
        w.write_i32(if e.online { e.char_id } else { 0 });
    }
    w.into_bytes()
}

/// `L2Friend` actions.
pub mod l2_friend_action {
    pub const ADD: i32 = 1;
    pub const MODIFY: i32 = 2;
    pub const REMOVE: i32 = 3;
}

/// `L2Friend` (0xFB) — one roster row added / changed / removed. The
/// `L2Friend(String, action)` constructor writes `0` for both the online flag
/// and the object id.
pub fn l2_friend(action: i32, name: &str, online: bool, object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::L2_FRIEND);
    w.write_i32(action);
    w.write_i32(0); // "(Character PK) Not zero. Unknown."
    w.write_string(name);
    w.write_i32(online as i32);
    w.write_i32(object_id);
    w.into_bytes()
}

/// `FriendAddRequest` (0x7D) — the invite popup.
pub fn friend_add_request(requestor_name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ASK_JOIN_FRIEND);
    w.write_string(requestor_name);
    w.write_i32(0);
    w.into_bytes()
}

/// `FriendStatusPacket` (0xFC) — a friend logged in or out. `online` is
/// `World.getPlayer(objId) != null` at construction: true from `onPlayerEnter`,
/// false from `deleteMe` (the player has already decayed out of the world).
pub fn friend_status(online: bool, name: &str, object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::FRIEND_STATUS);
    w.write_i32(online as i32);
    w.write_string(name);
    w.write_i32(object_id);
    w.into_bytes()
}

/// `L2FriendSay` (0xFD) — a `RequestSendFriendMsg` delivery.
pub fn l2_friend_say(sender: &str, receiver: &str, message: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::FRIEND_RECV_MSG);
    w.write_i32(0);
    w.write_string(receiver);
    w.write_string(sender);
    w.write_string(message);
    w.into_bytes()
}
