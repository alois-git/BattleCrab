//! Inventory packets: using, dropping and destroying an item, augmentation
//! and multisell.

use commons::network::PacketReader;

/// Uses an item (0x14), with whether Ctrl is pressed.
pub struct UseItem {
    pub object_id: i32,
    pub ctrl_pressed: bool,
}

impl UseItem {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let object_id = r.read_i32()?;
        let ctrl_pressed = r.read_i32()? != 0;
        Some(Self {
            object_id,
            ctrl_pressed,
        })
    }
}

/// Destroys an item (0x59).
pub struct RequestDestroyItem {
    pub object_id: i32,
    pub count: i64,
}

impl RequestDestroyItem {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let object_id = r.read_i32()?;
        let count = i64::from(r.read_i32()?);
        Some(Self { object_id, count })
    }
}

/// Reads pairs of object id and count, as sent for the warehouse and the freight.
///
/// One invalid pair refuses the whole packet, or a changed client could have only a part of
/// its items moved. The caller first checks that the packet has the right size. The
/// reserved memory is limited, so that a huge count cannot use up the memory.
pub(crate) fn read_item_lines(r: &mut PacketReader, count: i32) -> Option<Vec<(i32, i64)>> {
    let mut items = Vec::with_capacity(count.clamp(0, 512) as usize);
    for _ in 0..count {
        let object_id = r.read_i32()?;
        let cnt = i64::from(r.read_i32()?);
        if object_id < 1 || cnt < 0 {
            return None;
        }
        items.push((object_id, cnt));
    }
    Some(items)
}

/// Augments a weapon (0xD0 0x2C) or checks the gemstones for it (0xD0 0x2B): the weapon,
/// the life stone, the gemstones and their count.
pub struct RefineRequest {
    /// The item being augmented.
    pub target_obj: i32,
    /// The life stone.
    pub mineral_obj: i32,
    /// The gemstone offered against the fee.
    pub fee_obj: i32,
    pub fee_count: i64,
}

impl RefineRequest {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        Some(Self {
            target_obj: r.read_i32()?,
            mineral_obj: r.read_i32()?,
            fee_obj: r.read_i32()?,
            fee_count: i64::from(r.read_i32()?),
        })
    }
}

/// Exchanges items in an exchange list (0xA7): the list, the id of the row and how often.
pub struct MultiSellChoose {
    pub list_id: i32,
    pub entry_id: i32,
    pub amount: i64,
}

impl MultiSellChoose {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let list_id = r.read_i32()?;
        let entry_id = r.read_i32()?;
        let amount = i64::from(r.read_i32()?);
        Some(Self {
            list_id,
            entry_id,
            amount,
        })
    }
}

/// Drops an item (0x12): object id, count and the point where it should lie.
pub struct RequestDropItem {
    pub object_id: i32,
    pub count: i64,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl RequestDropItem {
    pub fn read(body_after_opcode: &[u8]) -> Option<Self> {
        let mut r = PacketReader::new(body_after_opcode);
        let object_id = r.read_i32()?;
        let count = i64::from(r.read_i32()?);
        let x = r.read_i32()?;
        let y = r.read_i32()?;
        let z = r.read_i32()?;
        Some(Self {
            object_id,
            count,
            x,
            y,
            z,
        })
    }
}
