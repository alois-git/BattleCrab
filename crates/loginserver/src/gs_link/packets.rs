//! The packets from the login server to the game server.

use commons::network::PacketWriter;

pub use commons::crypt::gs_link::{GS_STATIC_BLOWFISH_KEY, gs_decrypt, gs_encrypt};

/// `InitLS` (0x00): the protocol revision and the RSA modulus.
pub fn init_ls(protocol_rev: i32, modulus_java_bytes: &[u8]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x00);
    w.write_i32(protocol_rev);
    w.write_i32(modulus_java_bytes.len() as i32);
    w.write_bytes(modulus_java_bytes);
    w.into_bytes()
}

/// The game server was refused, and why (0x01).
pub fn login_server_fail(reason: u8) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x01);
    w.write_u8(reason);
    w.into_bytes()
}

/// The game server is accepted: its id and name (0x02).
pub fn auth_response(server_id: i32, server_name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x02);
    w.write_u8(server_id as u8);
    w.write_string(server_name);
    w.into_bytes()
}

/// Whether the keys of a player are right (0x03).
pub fn player_auth_response(account: &str, ok: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x03);
    w.write_string(account);
    w.write_u8(if ok { 1 } else { 0 });
    w.into_bytes()
}

/// Tells the game server to disconnect an account (0x04).
pub fn kick_player(account: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x04);
    w.write_string(account);
    w.into_bytes()
}

/// Asks how many characters an account has (0x05).
pub fn request_characters(account: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x05);
    w.write_string(account);
    w.into_bytes()
}

/// The result of a password change, as a message for the player (0x06).
pub fn change_password_response(character_name: &str, message: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x06);
    w.write_string(character_name);
    w.write_string(message);
    w.into_bytes()
}
