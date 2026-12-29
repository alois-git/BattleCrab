//! The encryption and the state of one connection to a client. The connection task owns it.
//! The player and the account belong to the game thread.

use commons::util::rnd;

use super::ConnectionState;
use super::cipher::Encryption;

pub struct GameClient {
    pub client_id: u32,
    pub state: ConnectionState,
    pub protocol_version: i32,
    pub protocol_ok: bool,
    /// The setting `PacketEncryption`. If it is false, packets are not encrypted, but the
    /// client still gets a key.
    packet_encryption: bool,
    encryption: Option<Encryption>,
}

impl GameClient {
    pub fn new(client_id: u32, packet_encryption: bool) -> Self {
        Self {
            client_id,
            state: ConnectionState::Connected,
            protocol_version: 0,
            protocol_ok: false,
            packet_encryption,
            encryption: None,
        }
    }

    /// Chooses a random key and returns all 16 bytes of it. The caller sends the first 8 in
    /// `KeyPacket`. The key is only used if packet encryption is on.
    pub fn enable_crypt(&mut self) -> [u8; 16] {
        let mut random8 = [0u8; 8];
        rnd::fill_bytes(&mut random8);
        let key = Encryption::key_from_random(&random8);
        if self.packet_encryption {
            let mut enc = Encryption::new();
            enc.set_key(&key);
            self.encryption = Some(enc);
        }
        key
    }

    /// Encrypts in place. The very first packet stays as it is (see [`Encryption`]).
    pub fn encrypt(&mut self, data: &mut [u8]) {
        if self.packet_encryption
            && let Some(e) = &mut self.encryption
        {
            e.encrypt(data);
        }
    }

    /// Decrypts in place. Without a key it does nothing.
    pub fn decrypt(&mut self, data: &mut [u8]) {
        if self.packet_encryption
            && let Some(e) = &mut self.encryption
        {
            e.decrypt(data);
        }
    }
}
