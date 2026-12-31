//! The packets for the friends list. Interlude has no packet for the block list, which is
//! shown as system messages.

use commons::network::PacketWriter;

use super::opcodes;

/// One friend entry + live online flag, assembled by `game_loop/social/friends.rs`.
pub struct FriendEntry {
    pub char_id: i32,
    pub name: String,
    pub online: bool,
}

/// The friends of the player (0xFA), sent when entering the world.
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

/// A friend was added, changed or removed (0xFB).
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

/// Asks a player whether they want to be friends (0x7D).
pub fn friend_add_request(requestor_name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ASK_JOIN_FRIEND);
    w.write_string(requestor_name);
    w.write_i32(0);
    w.into_bytes()
}

/// Tells the client how a friend invitation ended (0x77). The client shows the message.
pub fn friend_add_request_result(has_accepted: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::FRIEND_ADD_REQUEST_RESULT);
    w.write_i32(i32::from(has_accepted));
    w.into_bytes()
}

/// A friend logged in or out (0xFC).
pub fn friend_status(online: bool, name: &str, object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::FRIEND_STATUS);
    w.write_i32(online as i32);
    w.write_string(name);
    w.write_i32(object_id);
    w.into_bytes()
}

/// A message from a friend (0xFD).
pub fn l2_friend_say(sender: &str, receiver: &str, message: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::FRIEND_RECV_MSG);
    w.write_i32(0);
    w.write_string(receiver);
    w.write_string(sender);
    w.write_string(message);
    w.into_bytes()
}
