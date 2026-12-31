//! Packets for command channels, including the window of `/channelinfo`.

use super::ex;
use super::opcodes;

/// Opens the window of the command channel (0xFE 0x25). It has no content.
pub fn ex_open_mpcc() -> Vec<u8> {
    ex(opcodes::EX_OPEN_MPCC).into_bytes()
}

/// Closes the window of the command channel (0xFE 0x26). It has no content.
pub fn ex_close_mpcc() -> Vec<u8> {
    ex(opcodes::EX_CLOSE_MPCC).into_bytes()
}

/// Asks a party leader to join a command channel (0xFE 0x27).
pub fn ex_ask_join_mpcc(requestor_name: &str) -> Vec<u8> {
    let mut w = ex(opcodes::EX_ASK_JOIN_MPCC);
    w.write_string(requestor_name);
    w.into_bytes()
}

/// One member of a party. The leader comes first.
pub struct PartyMemberInfoView {
    pub name: String,
    pub object_id: i32,
    pub class_id: i32,
}

/// The members of a party in the command channel (0xFE 0x4A).
pub fn ex_mpcc_show_party_member_info(members: &[PartyMemberInfoView]) -> Vec<u8> {
    let mut w = ex(opcodes::EX_MPCC_SHOW_PARTY_MEMBER_INFO);
    w.write_i32(members.len() as i32);
    for m in members {
        w.write_string(&m.name);
        w.write_i32(m.object_id);
        w.write_i32(m.class_id);
    }
    w.into_bytes()
}

/// A party has joined or left the command channel (0xFE 0x5A).
pub fn ex_mpcc_party_info_update(
    leader_name: &str,
    leader_oid: i32,
    member_count: i32,
    has_joined: bool,
) -> Vec<u8> {
    let mut w = ex(opcodes::EX_MPCC_PARTY_INFO_UPDATE);
    w.write_string(leader_name);
    w.write_i32(leader_oid);
    w.write_i32(member_count);
    w.write_i32(i32::from(has_joined));
    w.into_bytes()
}

/// The window of `/channelinfo` (0xFE 0x30): the leader, the number of members, and for
/// each party the leader and the number of members. The loot rule is always 0.
pub fn ex_multi_party_command_channel_info(
    leader_name: &str,
    member_count: i32,
    parties: &[(String, i32, i32)],
) -> Vec<u8> {
    let mut w = ex(opcodes::EX_MULTI_PARTY_COMMAND_CHANNEL_INFO);
    w.write_string(leader_name);
    w.write_i32(0); // channel loot
    w.write_i32(member_count);
    w.write_i32(parties.len() as i32);
    for (name, leader_oid, count) in parties {
        w.write_string(name);
        w.write_i32(*leader_oid);
        w.write_i32(*count);
    }
    w.into_bytes()
}
