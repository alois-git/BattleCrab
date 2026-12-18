//! The two movement packets: the client's move request (`MoveToLocation`)
//! and its periodic position validation.

use commons::network::PacketReader;

/// Port of `clientpackets/MoveToLocation` (`cddddddd`): target x/y/z, origin
/// x/y/z, movement mode (0 = cursor keys, 1 = mouse). `origin_x/y/z` is only
/// used for the same-origin/target "stop" check; the server's own position is
/// the authoritative start point.
pub struct MoveToLocation {
    pub target_x: i32,
    pub target_y: i32,
    pub target_z: i32,
    pub origin_x: i32,
    pub origin_y: i32,
    pub origin_z: i32,
    pub movement_mode: i32,
}

impl MoveToLocation {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let target_x = r.read_i32()?;
        let target_y = r.read_i32()?;
        let target_z = r.read_i32()?;
        let origin_x = r.read_i32()?;
        let origin_y = r.read_i32()?;
        let origin_z = r.read_i32()?;
        let movement_mode = r.read_i32()?;
        Some(Self {
            target_x,
            target_y,
            target_z,
            origin_x,
            origin_y,
            origin_z,
            movement_mode,
        })
    }
}

/// Port of `clientpackets/ValidatePosition` (`cddddd`) — the client's
/// periodic position report. The trailing vehicle id is read and discarded,
/// as Java does.
pub struct ValidatePosition {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub heading: i32,
}

impl ValidatePosition {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let x = r.read_i32()?;
        let y = r.read_i32()?;
        let z = r.read_i32()?;
        let heading = r.read_i32()?;
        let _vehicle_id = r.read_i32()?;
        Some(Self { x, y, z, heading })
    }
}
