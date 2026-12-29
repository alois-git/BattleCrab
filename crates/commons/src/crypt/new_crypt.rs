//! The checksum and Blowfish encryption of the login packets. The 32-bit words are
//! little-endian, unlike in standard Blowfish.

use std::slice;

use blowfish::Blowfish;
use blowfish::cipher::KeyInit;
use cipher::{Block, BlockCipherDecrypt, BlockCipherEncrypt};

type BlowfishLe = Blowfish<byteorder::LE>;

pub struct NewCrypt {
    cipher: BlowfishLe,
}

impl NewCrypt {
    pub fn new(key: &[u8]) -> Self {
        Self {
            cipher: BlowfishLe::new_from_slice(key).expect("invalid blowfish key length"),
        }
    }

    /// Encrypts `data` in place, in blocks of 8 bytes.
    ///
    /// # Safety
    ///
    /// The cast to a slice of `Block<BlowfishLe>` is sound because:
    /// 1. `Block<BlowfishLe>` has the same memory layout and alignment as `[u8; 8]`.
    /// 2. `data.as_mut_ptr()` is a valid, mutable and aligned byte pointer.
    /// 3. The slice has `data.len() / 8` blocks, so it never reaches past the end of
    ///    `data`.
    pub fn crypt(&self, data: &mut [u8]) {
        assert_eq!(
            data.len() % 8,
            0,
            "Data length must be a multiple of 8 bytes"
        );
        let num_blocks = data.len() / 8;
        // SAFETY: `Block<BlowfishLe>` is repr(transparent) over [u8; 8].
        // We only cast whole 8-byte blocks up to `num_blocks`.
        let blocks = unsafe {
            slice::from_raw_parts_mut(data.as_mut_ptr() as *mut Block<BlowfishLe>, num_blocks)
        };
        self.cipher.encrypt_blocks(blocks);
    }

    /// Decrypts `data` in place, in blocks of 8 bytes.
    ///
    /// # Safety
    ///
    /// The cast is sound for the same reasons as in [`crypt`].
    pub fn decrypt(&self, data: &mut [u8]) {
        assert_eq!(
            data.len() % 8,
            0,
            "Data length must be a multiple of 8 bytes"
        );
        let num_blocks = data.len() / 8;
        // SAFETY: `Block<BlowfishLe>` is repr(transparent) over [u8; 8].
        // We only cast whole 8-byte blocks up to `num_blocks`.
        let blocks = unsafe {
            slice::from_raw_parts_mut(data.as_mut_ptr() as *mut Block<BlowfishLe>, num_blocks)
        };
        self.cipher.decrypt_blocks(blocks);
    }

    /// Whether the last word is the XOR of all the words before it.
    pub fn verify_checksum(data: &[u8]) -> bool {
        let size = data.len();
        if (size & 3) != 0 || size <= 4 {
            return false;
        }
        let mut checksum: i32 = 0;
        let count = size - 4;
        let mut i = 0;
        while i < count {
            checksum ^= read_i32_le(data, i);
            i += 4;
        }
        read_i32_le(data, i) == checksum
    }

    /// Writes the XOR of all other words into the last word.
    pub fn append_checksum(data: &mut [u8]) {
        let size = data.len();
        let mut checksum: i32 = 0;
        let count = size - 4;
        let mut i = 0;
        while i < count {
            checksum ^= read_i32_le(data, i);
            i += 4;
        }
        write_i32_le(data, i, checksum);
    }

    /// Hides the first packet of the server (`Init`) with a random key. The last 8 bytes
    /// hold what the key has become at the end.
    pub fn enc_xor_pass(data: &mut [u8], key: i32) {
        let stop = data.len() as isize - 8;
        let mut pos: isize = 4;
        let mut ecx = key;
        while pos < stop {
            let edx = read_i32_le(data, pos as usize);
            ecx = ecx.wrapping_add(edx);
            write_i32_le(data, pos as usize, edx ^ ecx);
            pos += 4;
        }
        write_i32_le(data, pos as usize, ecx);
    }
}

fn read_i32_le(data: &[u8], index: usize) -> i32 {
    i32::from_le_bytes(data[index..index + 4].try_into().unwrap())
}

fn write_i32_le(data: &mut [u8], index: usize, value: i32) {
    data[index..index + 4].copy_from_slice(&value.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_roundtrip() {
        let mut data = vec![0u8; 16];
        data[..12].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        NewCrypt::append_checksum(&mut data);
        assert!(NewCrypt::verify_checksum(&data));
    }

    #[test]
    fn blowfish_roundtrip() {
        let crypt = NewCrypt::new(b"_;5.]94-31==-%xT!^[$\0");
        let plain: Vec<u8> = (0u8..32).collect();
        let mut data = plain.clone();
        crypt.crypt(&mut data);
        assert_ne!(data, plain);
        crypt.decrypt(&mut data);
        assert_eq!(data, plain);
    }
}
