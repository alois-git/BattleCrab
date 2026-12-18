//! Port of `loginserver/network/LoginEncryption.java`.
//!
//! Every packet is Blowfish-encrypted with the client's key, except the very
//! first server packet (`Init`), which uses an XOR pass plus a well-known
//! static key — after which the cipher switches to the per-client key.

use commons::crypt::NewCrypt;
use commons::util::rnd;

const STATIC_BLOWFISH_KEY: [u8; 16] = [
    0x6b, 0x60, 0xcb, 0x5b, 0x82, 0xce, 0x90, 0xb1, 0xcc, 0x2b, 0x6c, 0x55, 0x6c, 0x6c, 0x6c, 0x6c,
];

pub struct LoginEncryption {
    crypt: NewCrypt,
    static_mode: bool,
}

impl LoginEncryption {
    pub fn new(key: &[u8]) -> Self {
        Self {
            crypt: NewCrypt::new(key),
            static_mode: true,
        }
    }

    /// Decrypts in place and validates the checksum. `false` = corrupt packet
    /// (Java closes the connection).
    pub fn decrypt(&self, data: &mut [u8]) -> bool {
        if !data.len().is_multiple_of(8) {
            return false;
        }
        self.crypt.decrypt(data);
        NewCrypt::verify_checksum(data)
    }

    /// `encryptedSize` from Java: reserve for checksum (or the XOR key int),
    /// pad to the 8-byte block, plus one extra block.
    fn encrypted_size(&self, data_size: usize) -> usize {
        let mut size = data_size + if self.static_mode { 8 } else { 4 };
        size += 8 - (size % 8);
        size += 8;
        size
    }

    /// Consumes the packet body and returns the encrypted payload.
    pub fn encrypt(&mut self, body: Vec<u8>) -> Vec<u8> {
        self.encrypt_with_xor_key(body, rnd::next_int())
    }

    /// [`Self::encrypt`] with the static-mode XOR key (`Rnd.nextInt()` in
    /// Java) supplied, so the first packet is reproducible in tests.
    fn encrypt_with_xor_key(&mut self, body: Vec<u8>, xor_key: i32) -> Vec<u8> {
        let mut data = body;
        data.resize(self.encrypted_size(data.len()), 0);
        if self.static_mode {
            NewCrypt::enc_xor_pass(&mut data, xor_key);
            NewCrypt::new(&STATIC_BLOWFISH_KEY).crypt(&mut data);
            self.static_mode = false;
        } else {
            NewCrypt::append_checksum(&mut data);
            self.crypt.crypt(&mut data);
        }
        data
    }
}

#[cfg(test)]
mod tests {
    use super::LoginEncryption;
    use commons::crypt::mobius_golden::{bytes, value};

    /// The whole server->client stream against Mobius CT_0's
    /// `LoginEncryption`: `Init` under the static key and XOR pass, then a
    /// session-key packet with checksum.
    #[test]
    fn server_stream_matches_mobius() {
        let mut enc = LoginEncryption::new(&bytes("LOGIN_SESSION_KEY"));
        let xor_key = i32::from_str_radix(value("LOGIN_XOR_KEY"), 16).unwrap();
        let first = enc.encrypt_with_xor_key(bytes("LOGIN_FIRST_PLAIN"), xor_key);
        assert_eq!(first, bytes("LOGIN_FIRST_CIPHER"));
        let second = enc.encrypt(bytes("LOGIN_SECOND_PLAIN"));
        assert_eq!(second, bytes("LOGIN_SECOND_CIPHER"));
    }

    #[test]
    fn client_packet_decrypts_like_mobius() {
        let enc = LoginEncryption::new(&bytes("LOGIN_SESSION_KEY"));
        let mut data = bytes("LOGIN_CLIENT_CIPHER");
        assert_eq!(value("LOGIN_CLIENT_DECRYPT_OK"), "true");
        assert!(enc.decrypt(&mut data));
        assert_eq!(data, bytes("LOGIN_CLIENT_PLAIN"));
    }
}
