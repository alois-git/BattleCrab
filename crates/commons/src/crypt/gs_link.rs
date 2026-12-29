//! Encryption of the link between the game server and the login server.
//!
//! Packets are encrypted with Blowfish after a 4-byte checksum and padding to 8 bytes. The
//! link starts with a fixed key. The game server then sends its own key, encrypted with the
//! login server's RSA key.

use num_bigint_dig::BigUint;

use super::NewCrypt;

/// Initial GS-link Blowfish key (`_;v.]05-31!|+-%xT!^[$` + NUL).
pub const GS_STATIC_BLOWFISH_KEY: &[u8] = b"_;v.]05-31!|+-%xT!^[$\x00";

/// Serialize an outbound GS-link packet: append the checksum slot, pad the body
/// to a multiple of 8, write the checksum, then Blowfish-encrypt.
pub fn gs_encrypt(crypt: &NewCrypt, mut body: Vec<u8>) -> Vec<u8> {
    body.extend_from_slice(&[0u8; 4]); // reserved for checksum
    while !body.len().is_multiple_of(8) {
        body.push(0);
    }
    NewCrypt::append_checksum(&mut body);
    crypt.crypt(&mut body);
    body
}

/// Decrypt + checksum-verify an inbound GS-link payload in place.
pub fn gs_decrypt(crypt: &NewCrypt, data: &mut [u8]) -> bool {
    if !data.len().is_multiple_of(8) {
        return false;
    }
    crypt.decrypt(data);
    NewCrypt::verify_checksum(data)
}

/// The LS public modulus as the game server receives it in `InitLS`
/// (`new BigInteger(bytes)`), for RSA-encrypting the session Blowfish key with
/// `Cipher "RSA/ECB/nopadding"` (public exponent F4 = 65537).
pub struct RsaPublicModulus {
    n: BigUint,
    block_size: usize,
}

impl RsaPublicModulus {
    /// Reads the modulus from `InitLS`. A leading 0x00 sign byte does no harm.
    pub fn from_java_bytes(bytes: &[u8]) -> Self {
        let n = BigUint::from_bytes_be(bytes);
        let block_size = n.bits().div_ceil(8);
        Self { n, block_size }
    }

    /// RSA without padding: `data^F4 mod n`, big-endian, padded with zeros on the left to
    /// the length of the modulus.
    pub fn encrypt_raw(&self, data: &[u8]) -> Vec<u8> {
        let m = BigUint::from_bytes_be(data);
        let c = m.modpow(&BigUint::from(65537u32), &self.n);
        let cb = c.to_bytes_be();
        let mut out = vec![0u8; self.block_size.max(cb.len())];
        let start = out.len() - cb.len();
        out[start..].copy_from_slice(&cb);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypt::RawRsaKeyPair;

    #[test]
    fn gs_roundtrip() {
        let crypt = NewCrypt::new(GS_STATIC_BLOWFISH_KEY);
        let body = vec![0x00, 1, 2, 3, 4];
        let mut encrypted = gs_encrypt(&crypt, body.clone());
        assert_eq!(encrypted.len() % 8, 0);
        assert!(gs_decrypt(&crypt, &mut encrypted));
        assert_eq!(&encrypted[..body.len()], &body[..]);
    }

    #[test]
    fn rsa_encrypt_matches_ls_decrypt() {
        // GS side encrypts the blowfish key with the modulus; LS side decrypts.
        let pair = RawRsaKeyPair::generate(512);
        let pubmod = RsaPublicModulus::from_java_bytes(&pair.modulus_java_bytes());
        let key = crate::util::generate_hex(40);
        let block = pubmod.encrypt_raw(&key);
        let decrypted = pair.decrypt_raw(&block);
        let first = decrypted
            .iter()
            .position(|&b| b != 0)
            .unwrap_or(decrypted.len());
        assert_eq!(&decrypted[first..], &key[..]);
    }
}
