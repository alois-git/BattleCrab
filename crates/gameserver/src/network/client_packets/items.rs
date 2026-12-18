//! Inventory packets: using, dropping and destroying an item, augmentation
//! and multisell.

use commons::network::PacketReader;

/// Port of `clientpackets/UseItem` (`cdc`): the target item's object id, plus
/// a ctrl-pressed flag (used for split-stack prompts — not needed while gear
/// is the only thing `UseItem` acts on).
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

/// CT_0 `RequestDestroyItem` (`dd`): the inventory item object id and the
/// count to destroy.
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

/// Read `count` `(object id, count)` int pairs — the item-list body CT_0's
/// item-moving requests carry (`SendWareHouseDepositList`,
/// `SendWareHouseWithDrawList`, `RequestPackageSend`; 8 bytes a line).
///
/// A malformed line rejects the **whole** packet rather than being skipped, as
/// Java does: taking the valid prefix of a tampered list is how a client talks
/// the server into a partial warehouse transfer. Java also rejects a body whose
/// length is not exactly `count * 8`, which callers check first. The
/// preallocation is clamped so a four-byte header cannot become a large
/// allocation.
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

/// CT_0 `RequestRefine` / `RequestConfirmGemStone` body (`dddd`): the weapon
/// being augmented, the life stone, the gemstone offered as the fee, and how
/// many (an int on Interlude). The two handlers share only the body.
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

/// CT_0 `clientpackets/MultiSellChoose` (`ddd`): the list id, the clicked
/// row's `PreparedEntry` id, and how many to exchange. The amount is widened
/// to `i64` for the handler's count math.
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

/// CT_0 `RequestDropItem` (`ddddd`): item object id, count, and the requested
/// drop location.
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
