//! Target selection packets.

use commons::network::PacketWriter;

use super::opcodes;

/// The player has a new target (0xA6). `color` is the difference between the two levels if
/// the target can be attacked freely, and 0 otherwise. It gives the target's name its
/// color.
pub fn my_target_selected(target_object_id: i32, color: i16) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MY_TARGET_SELECTED);
    w.write_i32(target_object_id);
    w.write_i16(color);
    w.write_i32(0);
    w.into_bytes()
}

/// A creature has a new target (0x29). Only for others, because the player gets
/// `MyTargetSelected`.
pub fn target_selected(object_id: i32, target_object_id: i32, x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TARGET_SELECTED);
    w.write_i32(object_id);
    w.write_i32(target_object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(0);
    w.into_bytes()
}

/// A creature has no target anymore (0x2A). The player who cleared the target must get it
/// too.
pub fn target_unselected(object_id: i32, x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TARGET_UNSELECTED);
    w.write_i32(object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(0);
    w.into_bytes()
}
