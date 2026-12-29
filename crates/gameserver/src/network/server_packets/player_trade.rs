//! Packets for a trade between two players. All counts are 32-bit numbers. An item is
//! written differently here than in the lists of items.

use commons::network::PacketWriter;

use super::opcodes;
use crate::data::item_data::template::ItemTemplate;
use crate::model::inventory::ItemInstance;

fn int(v: i64) -> i32 {
    v.clamp(0, i64::from(i32::MAX)) as i32
}

/// Asks a player to trade (0x5E).
pub fn send_trade_request(sender_object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SEND_TRADE_REQUEST);
    w.write_i32(sender_object_id);
    w.into_bytes()
}

/// Opens the trade window (0x1E) with the items that this player can trade.
pub fn trade_start(partner_object_id: i32, items: &[(ItemInstance, &ItemTemplate)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TRADE_START);
    w.write_i32(partner_object_id);
    w.write_i16(items.len() as i16);
    for (item, template) in items {
        w.write_i16(template.type1 as i16);
        w.write_i32(item.object_id);
        w.write_i32(item.item_id);
        w.write_i32(int(item.count));
        w.write_i16(template.type2 as i16);
        w.write_i16(0);
        w.write_i32(template.body_part);
        w.write_i16(item.enchant_level as i16);
        w.write_i16(0);
        w.write_i16(item.custom_type2 as i16);
    }
    w.into_bytes()
}

/// An item was added to the trade: sent to the player who added it (0x20) or to the partner
/// (0x21). `item.count` is the offered amount.
pub fn trade_add(own: bool, item: &ItemInstance, template: &ItemTemplate) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(if own {
        opcodes::TRADE_OWN_ADD
    } else {
        opcodes::TRADE_OTHER_ADD
    });
    w.write_i16(1); // items added
    w.write_i16(template.type1 as i16);
    w.write_i32(item.object_id);
    w.write_i32(item.item_id);
    w.write_i32(int(item.count));
    w.write_i16(template.type2 as i16);
    w.write_i16(item.custom_type1 as i16);
    w.write_i32(template.body_part);
    w.write_i16(item.enchant_level as i16);
    w.write_i16(0);
    w.write_i16(item.custom_type2 as i16);
    w.into_bytes()
}

/// One offered line for [`trade_update`]: the offered instance (`count` =
/// amount offered), its template, and how many the owner holds in total.
pub struct TradeUpdateLine<'a> {
    pub item: ItemInstance,
    pub template: &'a ItemTemplate,
    pub held: i64,
}

/// What the player still has of each offered item (0x74). An item that is offered
/// completely is sent with a count of 1. Each line starts with 3 for a changed stack or 2
/// for a removed one.
pub fn trade_update(lines: &[TradeUpdateLine]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TRADE_UPDATE);
    w.write_i16(lines.len() as i16);
    for line in lines {
        let mut ave_count = line.held - line.item.count;
        let mut stackable = line.template.is_stackable;
        if ave_count == 0 {
            ave_count = 1;
            stackable = false;
        }
        w.write_i16(if stackable { 3 } else { 2 });
        w.write_i16(line.template.type1 as i16);
        w.write_i32(line.item.object_id);
        w.write_i32(line.item.item_id);
        w.write_i32(int(ave_count));
        w.write_i16(line.template.type2 as i16);
        w.write_i16(0);
        w.write_i32(line.template.body_part);
        w.write_i16(line.item.enchant_level as i16);
        w.write_i16(0);
        w.write_i16(0);
    }
    w.into_bytes()
}

/// The partner confirmed the trade (0x7C). It has no content.
pub fn trade_other_done() -> Vec<u8> {
    vec![opcodes::TRADE_PRESS_OTHER_OK]
}

/// The trade is over (0x22): 1 if it was completed and 0 if it was cancelled.
pub fn trade_done(success: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TRADE_DONE);
    w.write_i32(success as i32);
    w.into_bytes()
}
