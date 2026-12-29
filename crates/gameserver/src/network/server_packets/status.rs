//! Status-bar and relation packets.

use commons::network::PacketWriter;

use super::opcodes;

/// What a `StatusUpdate` can contain.
pub mod status_update_type {
    /// The state of the purple name: 0, 1 or 2.
    pub const PVP_FLAG: u8 = 0x1A;
    pub const CUR_HP: u8 = 0x09;
    pub const MAX_HP: u8 = 0x0A;
    pub const CUR_MP: u8 = 0x0B;
    pub const MAX_MP: u8 = 0x0C;
    pub const CUR_CP: u8 = 0x21;
    pub const MAX_CP: u8 = 0x22;
    pub const LEVEL: u8 = 0x01;
    pub const CUR_LOAD: u8 = 0x0E;
    pub const MAX_LOAD: u8 = 0x0F;
    pub const KARMA: u8 = 0x1B;
}

/// New values for a creature (0x0E), such as its HP. `updates` has the kind of each value
/// and the value itself.
pub fn status_update(object_id: i32, updates: &[(u8, i32)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::STATUS_UPDATE);
    // The object id, the number of values, and then each kind and value as 32-bit numbers.
    w.write_i32(object_id);
    w.write_i32(updates.len() as i32);
    for &(kind, value) in updates {
        w.write_i32(kind as i32);
        w.write_i32(value);
    }
    w.into_bytes()
}

/// Tells a player how another one now relates to them (0xCE): flagged, with karma,
/// attackable. `relation` is a bit mask for party, clan and war. `pvp_flag` is 0, 1 or 2.
pub fn relation_changed(
    object_id: i32,
    relation: i32,
    auto_attackable: bool,
    karma: i32,
    pvp_flag: u8,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::RELATION_CHANGED);
    w.write_i32(object_id);
    w.write_i32(relation);
    w.write_i32(auto_attackable as i32);
    w.write_i32(karma);
    w.write_i32(pvp_flag as i32);
    w.into_bytes()
}
