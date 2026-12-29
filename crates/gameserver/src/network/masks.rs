//! Bit masks that tell the client which parts of a packet follow. The order of the bits is
//! reversed: part 0 is the highest bit (0x80) of the first byte.

/// The bit for each part within its byte.
pub const DEFAULT_FLAG_ARRAY: [u8; 8] = [0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02, 0x01];

/// Sets the bit of a part.
pub fn add_mask(masks: &mut [u8], mask: usize) {
    masks[mask >> 3] |= DEFAULT_FLAG_ARRAY[mask & 7];
}

/// Whether the bit of a part is set.
pub fn contains_mask(masks: &[u8], mask: usize) -> bool {
    masks[mask >> 3] & DEFAULT_FLAG_ARRAY[mask & 7] != 0
}

/// A mask of `N` bytes with the given parts set.
pub fn build_mask<const N: usize>(components: impl IntoIterator<Item = usize>) -> [u8; N] {
    let mut masks = [0u8; N];
    for mask in components {
        add_mask(&mut masks, mask);
    }
    masks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversed_bit_order() {
        assert_eq!(build_mask::<3>([0]), [0x80, 0, 0]);
        assert_eq!(build_mask::<3>([7]), [0x01, 0, 0]);
        assert_eq!(build_mask::<3>([8]), [0, 0x80, 0]);
        // All 23 blocks of `UserInfo`.
        assert_eq!(build_mask::<3>(0..23), [0xFF, 0xFF, 0xFE]);
        // All 33 slots. The last one is the highest bit of the fifth byte.
        assert_eq!(build_mask::<5>(0..33), [0xFF, 0xFF, 0xFF, 0xFF, 0x80]);
    }

    #[test]
    fn contains_matches_add() {
        let mut masks = [0u8; 5];
        add_mask(&mut masks, 14);
        add_mask(&mut masks, 32);
        assert!(contains_mask(&masks, 14));
        assert!(contains_mask(&masks, 32));
        assert!(!contains_mask(&masks, 15));
    }
}
