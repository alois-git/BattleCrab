//! Movement and location packets, plus the `ActionFailed` terminator.

use commons::network::PacketWriter;

use super::opcodes;

/// Tells the client that its request is done (0x25), whether it worked or not. Without it
/// the client keeps waiting. It has no content.
pub fn action_failed() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ACTION_FAIL);
    w.into_bytes()
}

/// Opens the window in which the player rates the help of the GM. It has no content.
pub fn petition_vote() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PETITION_VOTE);
    w.into_bytes()
}

/// The answer to the client's ping (0xD3), with the time of the game's day in minutes.
pub fn net_ping(game_time: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::NET_PING);
    w.write_i32(game_time);
    w.into_bytes()
}

/// Tells the client where a creature really is (0x61), when the client is too far off.
pub fn validate_location(object_id: i32, x: i32, y: i32, z: i32, heading: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::VALIDATE_LOCATION);
    w.write_i32(object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(heading);
    w.into_bytes()
}

/// How a flight looks on the client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum FlightKind {
    /// Thrown through the air in a curve.
    Parabola = 0,
    /// Appears at the destination at once.
    Blink = 2,
}

/// A skill moves a creature to another place (0xC5).
pub fn fly_to_location(
    object_id: i32,
    (dest_x, dest_y, dest_z): (i32, i32, i32),
    (x, y, z): (i32, i32, i32),
    kind: FlightKind,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::FLY_TO_LOCATION);
    for value in [object_id, dest_x, dest_y, dest_z, x, y, z, kind as i32] {
        w.write_i32(value);
    }
    w.into_bytes()
}

/// A creature stops at this position (0x47).
pub fn stop_move(object_id: i32, x: i32, y: i32, z: i32, heading: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::STOP_MOVE);
    w.write_i32(object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(heading);
    w.into_bytes()
}

/// A creature starts to walk or run (0x2E).
pub fn change_move_type(object_id: i32, running: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHANGE_MOVE_TYPE);
    w.write_i32(object_id);
    w.write_i32(if running { 1 } else { 0 });
    w.write_i32(0); // c2
    w.into_bytes()
}

/// Lets the client watch the place at `(x, y, z)` with a free camera (0xDF). The last three
/// bytes are always 0, 0xC0 and 0.
pub fn observation_mode(x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::OBSERVATION_MODE);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_u8(0);
    w.write_u8(0xc0);
    w.write_u8(0);
    w.into_bytes()
}

/// Ends the free camera and brings the player back to `(x, y, z)` (0xE0).
pub fn observation_return(x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::OBSERVATION_RETURN);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}

/// A creature follows another one and stops at `distance` (0x60).
pub fn move_to_pawn(
    object_id: i32,
    target_object_id: i32,
    distance: i32,
    x: i32,
    y: i32,
    z: i32,
    tx: i32,
    ty: i32,
    tz: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MOVE_TO_PAWN);
    w.write_i32(object_id);
    w.write_i32(target_object_id);
    w.write_i32(distance);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(tx);
    w.write_i32(ty);
    w.write_i32(tz);
    w.into_bytes()
}

/// Teleports a creature (0x28), with the screen fading out.
pub fn teleport_to_location(object_id: i32, x: i32, y: i32, z: i32, heading: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TELEPORT_TO_LOCATION);
    w.write_i32(object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(0); // fade 0, instant 1
    w.write_i32(heading);
    w.into_bytes()
}

/// A player mounts or gets off (0x86). `ride_type` is 0 for none, 1 for a strider and 2 for
/// a wyvern. The NPC id is always sent plus 1,000,000, even for 0. `CharInfo` sends 0 in
/// that case.
pub fn ride(
    object_id: i32,
    mounted: bool,
    ride_type: u8,
    mount_npc_id: i32,
    x: i32,
    y: i32,
    z: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::RIDE);
    w.write_i32(object_id);
    w.write_i32(mounted as i32);
    w.write_i32(ride_type as i32);
    w.write_i32(mount_npc_id + 1_000_000);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}

/// A creature starts to move (0x01). The moving player gets it too, because the client only
/// starts walking when the server says so.
pub fn move_to_location(
    object_id: i32,
    dest_x: i32,
    dest_y: i32,
    dest_z: i32,
    x: i32,
    y: i32,
    z: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHAR_MOVE_TO_LOCATION);
    w.write_i32(object_id);
    w.write_i32(dest_x);
    w.write_i32(dest_y);
    w.write_i32(dest_z);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}

/// Draws lines and points in the world, for the `//debug` commands (0xFE 0x24). A new
/// drawing with the same `name` replaces the old one. To erase one, send a single black
/// line without a length, at a height of -16000.
pub fn ex_server_primitive(
    name: &str,
    x: i32,
    y: i32,
    z: i32,
    lines: &[(u32, (i32, i32, i32), (i32, i32, i32))],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SERVER_PRIMITIVE);
    w.write_string(name);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(65535); // display range/angle
    w.write_i32(65535);
    w.write_i32(lines.len() as i32);
    for &(rgb, (x1, y1, z1), (x2, y2, z2)) in lines {
        w.write_u8(2); // type: line
        w.write_string(""); // per-line name (unused)
        w.write_i32(((rgb >> 16) & 0xFF) as i32);
        w.write_i32(((rgb >> 8) & 0xFF) as i32);
        w.write_i32((rgb & 0xFF) as i32);
        w.write_i32(0); // name colored
        w.write_i32(x1);
        w.write_i32(y1);
        w.write_i32(z1);
        w.write_i32(x2);
        w.write_i32(y2);
        w.write_i32(z2);
    }
    w.into_bytes()
}

/// A creature starts to turn (0x62), as when Bluff (358) hits it. `side` 1 is clockwise.
pub fn start_rotation(object_id: i32, degree: i32, side: i32, speed: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::BEGIN_ROTATION);
    w.write_i32(object_id);
    w.write_i32(degree);
    w.write_i32(side);
    w.write_i32(speed);
    w.into_bytes()
}

/// A creature stops turning (0x63). The last byte is always 0.
pub fn stop_rotation(object_id: i32, degree: i32, speed: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::STOP_ROTATION);
    w.write_i32(object_id);
    w.write_i32(degree);
    w.write_i32(speed);
    w.write_u8(0);
    w.into_bytes()
}
