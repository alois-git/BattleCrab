//! Packets for boats and their passengers.

use commons::network::PacketWriter;

use super::opcodes;

/// Where the boat is and which way it faces (0x59). Sent when it appears and when it
/// arrives.
pub fn vehicle_info(object_id: i32, x: i32, y: i32, z: i32, heading: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::VEHICLE_INFO);
    w.write_i32(object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(heading);
    w.into_bytes()
}

/// A boat starts (1) or stops (0) its engine (0xBA, as in the original C4 server).
pub fn vehicle_started(object_id: i32, state: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::VEHICLE_START);
    w.write_i32(object_id);
    w.write_i32(state);
    w.into_bytes()
}

/// The boat moves to `(x, y, z)` (0x5A).
pub fn vehicle_departure(
    object_id: i32,
    move_speed: i32,
    rotation_speed: i32,
    x: i32,
    y: i32,
    z: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::VEHICLE_DEPARTURE);
    w.write_i32(object_id);
    w.write_i32(move_speed);
    w.write_i32(rotation_speed);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}

/// A player boards a boat (0x5C). The position is relative to the boat.
pub fn get_on_vehicle(
    player_object_id: i32,
    boat_object_id: i32,
    x: i32,
    y: i32,
    z: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::GET_ON_VEHICLE);
    w.write_i32(player_object_id);
    w.write_i32(boat_object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}

/// A player leaves a boat (0x5D). The position is in the world.
pub fn get_off_vehicle(
    player_object_id: i32,
    boat_object_id: i32,
    x: i32,
    y: i32,
    z: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::GET_OFF_VEHICLE);
    w.write_i32(player_object_id);
    w.write_i32(boat_object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}

/// A player walks on a boat (0x71). Both positions are relative to the boat.
pub fn move_to_location_in_vehicle(
    player_object_id: i32,
    boat_object_id: i32,
    dest: (i32, i32, i32),
    origin: (i32, i32, i32),
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MOVE_TO_LOCATION_IN_VEHICLE);
    w.write_i32(player_object_id);
    w.write_i32(boat_object_id);
    w.write_i32(dest.0);
    w.write_i32(dest.1);
    w.write_i32(dest.2);
    w.write_i32(origin.0);
    w.write_i32(origin.1);
    w.write_i32(origin.2);
    w.into_bytes()
}

/// A player stops on a boat (0x72). The position is relative to the boat.
pub fn stop_move_in_vehicle(
    player_object_id: i32,
    boat_object_id: i32,
    x: i32,
    y: i32,
    z: i32,
    heading: i32,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::STOP_MOVE_IN_VEHICLE);
    w.write_i32(player_object_id);
    w.write_i32(boat_object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(heading);
    w.into_bytes()
}

/// Plays the horn of a ferry at a station (0x98). The sound comes from the boat.
pub fn play_ship_sound(sound_file: &str, boat_object_id: i32, x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLAY_SOUND);
    w.write_i32(0);
    w.write_string(sound_file);
    w.write_i32(1);
    w.write_i32(boat_object_id);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(0);
    w.into_bytes()
}
