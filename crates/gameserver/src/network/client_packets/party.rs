//! Party, party-matching-room and command-channel (MPCC) packets.

use commons::network::PacketReader;

/// Opens the list of party rooms (0x6F): an unused flag, the region, and the level filter.
/// 0 only shows rooms for the player's level, and any other value shows all.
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

/// Creates a party room (0x70) or, if `room_id` is above 0, changes one.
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

/// Joins a party room by its id (0x71). Three more numbers follow, which are not used.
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

/// Asks for the players who are looking for a party (0xD0 0x16). With `mode` 0 the answer
/// is an empty list.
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

/// Invites the party of a player to the command channel (0xD0 0x0D).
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

/// Answers an invitation to a command channel (0xD0 0x0E). 1 accepts it.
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

/// Removes the party of a player from the command channel (0xD0 0x0F).
pub struct RequestExOustFromMpcc {
    pub name: String,
}

impl RequestExOustFromMpcc {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        read_named(body_after_opcode, |name| Self { name })
    }
}

/// Asks for the members of a party in the command channel (0xD0 0x26), by the object id of
/// its leader.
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

/// Invites a player to the party (0x29), with the loot rule if the party is new.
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

/// The answer to an invitation: 1 for yes, and -1 if the player refuses all invitations.
pub fn read_answer(body_after_opcode: &[u8]) -> Option<i32> {
    PacketReader::new(body_after_opcode).read_i32()
}
