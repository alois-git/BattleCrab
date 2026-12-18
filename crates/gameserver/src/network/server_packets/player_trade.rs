//! Player-to-player trade packets, CT_0 (Interlude) layouts: the incoming
//! request (`SendTradeRequest`), the trade window (`TradeStart`), added-item
//! echoes (`TradeOwnAdd`/`TradeOtherAdd`) plus the own-inventory refresh
//! (`TradeUpdate`), the partner's confirm (`TradeOtherDone`) and completion
//! (`TradeDone`). Every count is an `int`; the rows are trade-specific, not
//! the shared item block.

use commons::network::PacketWriter;

use super::opcodes;
use crate::data::item_data::template::ItemTemplate;
use crate::model::inventory::ItemInstance;

fn int(v: i64) -> i32 {
    v.clamp(0, i64::from(i32::MAX)) as i32
}

/// CT_0 `SendTradeRequest`: a trade ask shown to the target, naming the sender.
pub fn send_trade_request(sender_object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SEND_TRADE_REQUEST);
    w.write_i32(sender_object_id);
    w.into_bytes()
}

/// CT_0 `TradeStart`: open the trade window against `partner`, listing this
/// player's tradeable items (type1, object id, item id, count, type2, `0`,
/// body part, enchant, `0`, customType2).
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

/// CT_0 `TradeOwnAdd` / `TradeOtherAdd`: one item added to the trade, echoed to
/// the adder (`own`) or the partner. `item.count` is the amount offered.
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

/// CT_0 `TradeUpdate`: after an own add, re-describe every offered line by
/// what is left in the inventory (`held - offered`). A fully-offered line is
/// written as count 1, non-stackable (Java's `aveCount == 0` branch); the
/// leading short is the update type (3 = modify stack, 2 = remove).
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

/// CT_0 `TradeOtherDone` (`TRADE_PRESS_OTHER_OK`): the partner confirmed.
/// Empty body. (CT_0 never sends `TRADE_PRESS_OWN_OK`.)
pub fn trade_other_done() -> Vec<u8> {
    vec![opcodes::TRADE_PRESS_OTHER_OK]
}

/// CT_0 `TradeDone`: `1` = the trade window closes after completion, `0` = it
/// was cancelled.
pub fn trade_done(success: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::TRADE_DONE);
    w.write_i32(success as i32);
    w.into_bytes()
}
