//! Command channel / MPCC packets — CT_0 `ExOpenMPCC`, `ExCloseMPCC`,
//! `ExAskJoinMPCC`, `ExMPCCShowPartyMemberInfo` and
//! `ExMultiPartyCommandChannelInfo` (the `/channelinfo` window).

use super::ex;
use super::opcodes;

/// `ExOpenMPCC` — open the command channel window. No body.
pub fn ex_open_mpcc() -> Vec<u8> {
    ex(opcodes::EX_OPEN_MPCC).into_bytes()
}

/// `ExCloseMPCC` — close the command channel window. No body.
pub fn ex_close_mpcc() -> Vec<u8> {
    ex(opcodes::EX_CLOSE_MPCC).into_bytes()
}

/// `ExAskJoinMPCC` — the yes/no invite dialog on the target party's leader
/// (the channel leader's name only).
pub fn ex_ask_join_mpcc(requestor_name: &str) -> Vec<u8> {
    let mut w = ex(opcodes::EX_ASK_JOIN_MPCC);
    w.write_string(requestor_name);
    w.into_bytes()
}

/// One row of `ExMPCCShowPartyMemberInfo` — `(name, object id, class id)`,
/// party order (leader first).
pub struct PartyMemberInfoView {
    pub name: String,
    pub object_id: i32,
    pub class_id: i32,
}

/// `ExMPCCShowPartyMemberInfo` — a party's roster, queried by the CC window.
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

/// `ExMultiPartyCommandChannelInfo` — the `/channelinfo` window: the channel
/// leader, its total member count, and one row per party (leader name, leader
/// object id, member count). The loot int is Java's hard-coded 0.
pub fn ex_multi_party_command_channel_info(
    leader_name: &str,
    member_count: i32,
    parties: &[(String, i32, i32)],
) -> Vec<u8> {
    let mut w = ex(opcodes::EX_MULTI_PARTY_COMMAND_CHANNEL_INFO);
    w.write_string(leader_name);
    w.write_i32(0); // channel loot (Java writes 0)
    w.write_i32(member_count);
    w.write_i32(parties.len() as i32);
    for (name, leader_oid, count) in parties {
        w.write_string(name);
        w.write_i32(*leader_oid);
        w.write_i32(*count);
    }
    w.into_bytes()
}
