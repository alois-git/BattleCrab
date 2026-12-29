//! The packets the login server sends to the client. Each function returns the opcode and
//! the payload. The connection task encrypts them.

use commons::network::PacketWriter;

use crate::enums::{AccountKickedReason, LoginFailReason, PlayFailReason};
use crate::session::SessionKey;

pub const PROTOCOL_REVISION: i32 = 0x0000c621;

/// `Init` (0x00): the session id, the scrambled RSA modulus, the GameGuard constants and
/// the Blowfish key.
pub fn init(session_id: i32, scrambled_modulus: &[u8; 0x80], blowfish_key: &[u8; 16]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x00);
    w.write_i32(session_id);
    w.write_i32(PROTOCOL_REVISION);
    w.write_bytes(scrambled_modulus);
    // GG related.
    w.write_i32(0x29DD954Eu32 as i32);
    w.write_i32(0x77C39CFCu32 as i32);
    w.write_i32(0x97ADB620u32 as i32);
    w.write_i32(0x07BDE0F7u32 as i32);
    w.write_bytes(blowfish_key);
    w.write_u8(0); // Null termination.
    w.into_bytes()
}

/// `GGAuth` (0x0B): the GameGuard answer.
pub fn gg_auth(response: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x0b);
    w.write_i32(response);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(0);
    w.into_bytes()
}

pub fn login_fail(reason: LoginFailReason) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x01);
    w.write_u8(reason as u8);
    w.into_bytes()
}

/// `LoginOk` (0x03) with the first half of the session key.
pub fn login_ok(key: &SessionKey) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x03);
    w.write_i32(key.login_ok1);
    w.write_i32(key.login_ok2);
    w.write_i32(0x00);
    w.write_i32(0x00);
    w.write_i32(0x000003ea);
    w.write_i32(0x00);
    w.write_i32(0x00);
    w.write_i32(0x00);
    w.write_bytes(&[0u8; 16]);
    w.into_bytes()
}

pub fn account_kicked(reason: AccountKickedReason) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x02);
    w.write_i32(reason as i32);
    w.into_bytes()
}

/// `ServerList` (0x04). After the servers comes a zero, then the number of servers with
/// characters. Each of those has its character count and the seconds until each pending
/// deletion.
pub fn server_list(
    servers: &[crate::controller::ServerListEntry],
    last_server: i32,
    chars: &crate::controller::AccountChars,
    now_ms: i64,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x04);
    w.write_u8(servers.len() as u8);
    w.write_u8(last_server as u8);
    for s in servers {
        w.write_u8(s.server_id);
        w.write_bytes(&s.ip);
        w.write_i32(s.port);
        w.write_u8(s.age_limit); // Age Limit 0, 15, 18.
        w.write_u8(if s.pvp { 0x01 } else { 0x00 });
        w.write_i16(s.current_players as i16);
        w.write_i16(s.max_players as i16);
        w.write_u8(if s.up { 0x01 } else { 0x00 });
        w.write_i32(s.server_type);
        w.write_u8(if s.brackets { 0x01 } else { 0x00 });
    }
    w.write_i16(0x00); // Unknown.
    match &chars.counts {
        Some(counts) => {
            // The order means nothing to the client. Sorting makes the packet the same
            // every time.
            let mut ids: Vec<_> = counts.keys().copied().collect();
            ids.sort_unstable();
            w.write_u8(counts.len() as u8);
            for id in ids {
                w.write_u8(id as u8);
                w.write_u8(counts[&id] as u8);
                match chars.to_delete.get(&id) {
                    None => w.write_u8(0),
                    Some(times) => {
                        w.write_u8(times.len() as u8);
                        for &t in times {
                            w.write_i32(((t - now_ms) / 1000) as i32);
                        }
                    }
                }
            }
        }
        None => w.write_u8(0),
    }
    w.into_bytes()
}

/// `PlayOk` (0x07) with the second half of the session key.
pub fn play_ok(key: &SessionKey) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x07);
    w.write_i32(key.play_ok1);
    w.write_i32(key.play_ok2);
    w.into_bytes()
}

pub fn play_fail(reason: PlayFailReason) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(0x06);
    w.write_u8(reason as u8);
    w.into_bytes()
}
