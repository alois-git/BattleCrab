//! Party, party-matching-room and command-channel (MPCC) packets.

use commons::network::PacketReader;

/// Port of `clientpackets/RequestPartyMatchConfig` (`ddd`): the auto flag
/// (unused by CT_0), the location (community-board region) filter, and the
/// level limit (`0` = only rooms whose band holds my level, anything else =
/// all).
pub struct RequestPartyMatchConfig {
    pub auto: i32,
    pub location: i32,
    pub level_limit: i32,
}

impl RequestPartyMatchConfig {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            auto: r.read_i32()?,
            location: r.read_i32()?,
            level_limit: r.read_i32()?,
        })
    }
}

/// Port of `clientpackets/RequestPartyMatchList` (`dddddS`): create a room
/// (`room_id <= 0`) or edit an existing one.
pub struct RequestPartyMatchList {
    pub room_id: i32,
    pub max_members: i32,
    pub min_level: i32,
    pub max_level: i32,
    pub loot_type: i32,
    pub title: String,
}

impl RequestPartyMatchList {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            room_id: r.read_i32()?,
            max_members: r.read_i32()?,
            min_level: r.read_i32()?,
            max_level: r.read_i32()?,
            loot_type: r.read_i32()?,
            title: r.read_string()?,
        })
    }
}

/// Port of `clientpackets/RequestPartyMatchDetail` (`dddd`): join a room by
/// id. The three trailing ints are unknowns CT_0 reads and ignores (all 0 when
/// a room is clicked, `-1, 1, 1` on auto-join).
pub struct RequestPartyMatchDetail {
    pub room_id: i32,
}

impl RequestPartyMatchDetail {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let room_id = r.read_i32()?;
        let _ = r.read_i32_array::<3>()?;
        Some(Self { room_id })
    }
}

/// Port of `clientpackets/RequestListPartyMatchingWaitingRoom` (`dddd`): the
/// looking-for-party browse filter. `mode == 0` asks for the empty list.
pub struct RequestListPartyMatchingWaitingRoom {
    pub page: i32,
    pub min_level: i32,
    pub max_level: i32,
    pub mode: i32,
}

impl RequestListPartyMatchingWaitingRoom {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            page: r.read_i32()?,
            min_level: r.read_i32()?,
            max_level: r.read_i32()?,
            mode: r.read_i32()?,
        })
    }
}

/// Port of `clientpackets/RequestExAskJoinMPCC` (`S`): invite a player's party
/// into a command channel by the clicked player's name.
pub struct RequestExAskJoinMpcc {
    pub name: String,
}

impl RequestExAskJoinMpcc {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        read_named(body_after_opcode, |name| Self { name })
    }
}

pub(crate) fn read_named<T>(body: &[u8], ctor: impl FnOnce(String) -> T) -> Option<T> {
    PacketReader::new(body).read_string().map(ctor)
}

/// Port of `clientpackets/RequestExAcceptJoinMPCC` (`d`): 1 = accept.
pub struct RequestExAcceptJoinMpcc {
    pub response: i32,
}

impl RequestExAcceptJoinMpcc {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            response: r.read_i32()?,
        })
    }
}

/// Port of `clientpackets/RequestExOustFromMPCC` (`S`): dismiss the named
/// player's whole party from the channel.
pub struct RequestExOustFromMpcc {
    pub name: String,
}

impl RequestExOustFromMpcc {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        read_named(body_after_opcode, |name| Self { name })
    }
}

/// Port of `clientpackets/RequestExMPCCShowPartyMembersInfo` (`d`): the CC
/// window queries a party's roster by its leader's object id.
pub struct RequestExMpccShowPartyMembersInfo {
    pub party_leader_object_id: i32,
}

impl RequestExMpccShowPartyMembersInfo {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            party_leader_object_id: r.read_i32()?,
        })
    }
}

/// Port of `clientpackets/RequestJoinParty`: invitee name + the loot rule a
/// brand-new party would use.
pub struct RequestJoinParty {
    pub name: String,
    pub loot_rule_id: i32,
}

impl RequestJoinParty {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let name = r.read_string()?;
        let loot_rule_id = r.read_i32()?;
        Some(Self { name, loot_rule_id })
    }
}

/// `RequestAnswerJoinParty` — one int (1 = yes, -1 = auto-refuse mode).
pub fn read_answer(body_after_opcode: &[u8]) -> Option<i32> {
    PacketReader::new(body_after_opcode).read_i32()
}
