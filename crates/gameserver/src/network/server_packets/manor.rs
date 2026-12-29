//! Manor / crop packets plus the compass-zone, PC-cafe point and world-map UI
//! packets.

use commons::network::PacketWriter;

use super::opcodes;

/// The kinds of zones that the compass can show.
pub mod compass_zone {
    pub const PEACE: i32 = 0x0C;
    pub const SEVEN_SIGNS: i32 = 0x0D;
    pub const GENERAL: i32 = 0x0F;
}

/// What the compass shows (0xFE 0x32), such as a peace zone. Sent when it changes.
pub fn ex_set_compass_zone_code(code: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SET_COMPASS_ZONE_CODE);
    w.write_i32(code);
    w.into_bytes()
}

/// The names of all castles, sorted by id (0xFE 0x1B). Sent even if `AllowManor` is off.
pub fn ex_send_manor_list(castles: &[(i32, String)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SEND_MANOR_LIST);
    w.write_i32(castles.len() as i32);
    for (id, name) in castles {
        w.write_i32(*id);
        w.write_string(&name.to_lowercase());
    }
    w.into_bytes()
}

/// One seed in the window where the owner of a castle chooses what to sell. `current` and
/// `next` are the amount and price for this period and the next, or `None` if not set.
pub struct SeedSettingEntry {
    pub seed_id: i32,
    pub level: i32,
    pub reward1_item_id: i32,
    pub reward2_item_id: i32,
    /// How many seeds the owner can sell at most.
    pub seed_limit: i32,
    /// What one seed costs the castle.
    pub seed_reference_price: i32,
    pub seed_min_price: i32,
    pub seed_max_price: i32,
    pub current: Option<(i32, i32)>,
    pub next: Option<(i32, i32)>,
}

/// The window where the owner of a castle chooses the seeds to sell (0xFE 0x1F).
pub fn ex_show_seed_setting(manor_id: i32, seeds: &[SeedSettingEntry]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SHOW_SEED_SETTING);
    w.write_i32(manor_id);
    w.write_i32(seeds.len() as i32);
    for s in seeds {
        w.write_i32(s.seed_id);
        w.write_i32(s.level);
        w.write_u8(1);
        w.write_i32(s.reward1_item_id);
        w.write_u8(1);
        w.write_i32(s.reward2_item_id);
        w.write_i32(s.seed_limit);
        w.write_i32(s.seed_reference_price);
        w.write_i32(s.seed_min_price);
        w.write_i32(s.seed_max_price);
        let (cur_sales, cur_price) = s.current.unwrap_or((0, 0));
        w.write_i32(cur_sales);
        w.write_i32(cur_price);
        let (next_sales, next_price) = s.next.unwrap_or((0, 0));
        w.write_i32(next_sales);
        w.write_i32(next_price);
    }
    w.into_bytes()
}

/// One crop in [`ex_show_crop_setting`]. `current` and `next` are `(start_amount, price,
/// reward)`.
pub struct CropSettingEntry {
    pub crop_id: i32,
    pub level: i32,
    pub reward1_item_id: i32,
    pub reward2_item_id: i32,
    /// How many crops the owner can buy at most.
    pub crop_limit: i32,
    pub crop_min_price: i32,
    pub crop_max_price: i32,
    pub current: Option<(i32, i32, u8)>,
    pub next: Option<(i32, i32, u8)>,
}

/// The window where the owner of a castle chooses the crops to buy (0xFE 0x20).
pub fn ex_show_crop_setting(manor_id: i32, crops: &[CropSettingEntry]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SHOW_CROP_SETTING);
    w.write_i32(manor_id);
    w.write_i32(crops.len() as i32);
    for c in crops {
        w.write_i32(c.crop_id);
        w.write_i32(c.level);
        w.write_u8(1);
        w.write_i32(c.reward1_item_id);
        w.write_u8(1);
        w.write_i32(c.reward2_item_id);
        w.write_i32(c.crop_limit);
        w.write_i32(0);
        w.write_i32(c.crop_min_price);
        w.write_i32(c.crop_max_price);
        let (cur_buy, cur_price, cur_reward) = c.current.unwrap_or((0, 0, 0));
        w.write_i32(cur_buy);
        w.write_i32(cur_price);
        w.write_u8(cur_reward);
        let (next_buy, next_price, next_reward) = c.next.unwrap_or((0, 0, 0));
        w.write_i32(next_buy);
        w.write_i32(next_price);
        w.write_u8(next_reward);
    }
    w.into_bytes()
}

/// One crop in the overview of all crops.
pub struct ManorDefaultEntry {
    pub crop_id: i32,
    pub level: i32,
    pub seed_reference_price: i32,
    pub crop_reference_price: i32,
    /// The two items that the crop can be exchanged for.
    pub reward1_item_id: i32,
    pub reward2_item_id: i32,
}

/// The overview of all crops, one line each (0xFE 0x1E). `hide_buttons` hides the buttons
/// for buying and selling, which only the Manor Manager shows. The caller looks up the
/// reference prices.
pub fn ex_show_manor_default_info(crops: &[ManorDefaultEntry], hide_buttons: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SHOW_MANOR_DEFAULT_INFO);
    w.write_u8(u8::from(hide_buttons)); // hide "Seed Purchase" / "Crop Sales"
    w.write_i32(crops.len() as i32);
    for crop in crops {
        w.write_i32(crop.crop_id);
        w.write_i32(crop.level);
        w.write_i32(crop.seed_reference_price);
        w.write_i32(crop.crop_reference_price);
        w.write_u8(1); // reward 1 type
        w.write_i32(crop.reward1_item_id);
        w.write_u8(1); // reward 2 type
        w.write_i32(crop.reward2_item_id);
    }
    w.into_bytes()
}

/// One seed that a castle sells. For an unknown seed the level and both rewards are 0.
pub struct SeedInfoEntry {
    pub seed_id: i32,
    /// How many are left to sell.
    pub amount: i32,
    /// How many there were at the start.
    pub start_amount: i32,
    pub price: i32,
    pub seed_level: i32,
    pub reward1_item_id: i32,
    pub reward2_item_id: i32,
}

/// The seeds that a castle sells (0xFE 0x1C). `None` means that nothing is set for the next
/// period yet, and sends an empty list.
pub fn ex_show_seed_info(
    manor_id: i32,
    hide_buttons: bool,
    seeds: Option<&[SeedInfoEntry]>,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SHOW_SEED_INFO);
    w.write_u8(u8::from(hide_buttons)); // hide "Seed Purchase" button
    w.write_i32(manor_id);
    w.write_i32(0); // unknown
    let Some(seeds) = seeds else {
        w.write_i32(0);
        return w.into_bytes();
    };
    w.write_i32(seeds.len() as i32);
    for seed in seeds {
        w.write_i32(seed.seed_id);
        w.write_i32(seed.amount); // left to buy
        w.write_i32(seed.start_amount); // started amount
        w.write_i32(seed.price); // sell price
        w.write_i32(seed.seed_level);
        w.write_u8(1); // reward 1 present
        w.write_i32(seed.reward1_item_id);
        w.write_u8(1); // reward 2 present
        w.write_i32(seed.reward2_item_id);
    }
    w.into_bytes()
}

/// One crop that a castle buys. For an unknown crop the level and both rewards are 0.
pub struct CropInfoEntry {
    pub crop_id: i32,
    /// How many the castle still buys.
    pub amount: i32,
    /// How many it wanted at the start.
    pub start_amount: i32,
    pub price: i32,
    /// The kind of reward: 0, 1 or 2.
    pub reward: u8,
    /// 0 if the seed is unknown.
    pub seed_level: i32,
    /// The two items that the crop can be exchanged for, or 0 if unknown.
    pub reward1_item_id: i32,
    pub reward2_item_id: i32,
}

/// The crops that a castle buys (0xFE 0x1D). `None` means that nothing is set for the next
/// period yet, and sends an empty list.
pub fn ex_show_crop_info(
    manor_id: i32,
    hide_buttons: bool,
    crops: Option<&[CropInfoEntry]>,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SHOW_CROP_INFO);
    w.write_u8(u8::from(hide_buttons)); // hide "Crop Sales" button
    w.write_i32(manor_id);
    w.write_i32(0);
    let Some(crops) = crops else {
        w.write_i32(0);
        return w.into_bytes();
    };
    w.write_i32(crops.len() as i32);
    for crop in crops {
        w.write_i32(crop.crop_id);
        w.write_i32(crop.amount); // buy residual
        w.write_i32(crop.start_amount); // buy
        w.write_i32(crop.price); // buy price
        w.write_u8(crop.reward);
        w.write_i32(crop.seed_level);
        w.write_u8(1); // reward 1 present
        w.write_i32(crop.reward1_item_id);
        w.write_u8(1); // reward 2 present
        w.write_i32(crop.reward2_item_id);
    }
    w.into_bytes()
}

/// One sale line of [`buy_list_seed`]: a seed the castle's current production
/// still has in stock at a non-zero price.
pub struct SeedBuyEntry {
    pub seed_id: i32,
    /// How many are left.
    pub amount: i32,
    pub price: i32,
}

/// The window for buying seeds from a Manor Manager (0xE8): the player's adena, the castle
/// and the seeds.
pub fn buy_list_seed(money: i32, manor_id: i32, seeds: &[SeedBuyEntry]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::BUY_LIST_SEED);
    w.write_i32(money);
    w.write_i32(manor_id);
    w.write_i16(seeds.len() as i16);
    for s in seeds {
        w.write_i16(4); // item->type1
        w.write_i32(0); // objectId
        w.write_i32(s.seed_id);
        w.write_i32(s.amount);
        w.write_i16(4); // item->type2
        w.write_i16(0); // unknown
        w.write_i32(s.price);
    }
    w.into_bytes()
}

/// One crop that the player has. `procure` is the amount, price and reward if this castle
/// buys it. With `None` the castle is sent as -1 and the rest as 0.
pub struct SellCropEntry {
    pub object_id: i32,
    pub crop_id: i32,
    pub seed_level: i32,
    pub reward1_item_id: i32,
    pub reward2_item_id: i32,
    pub procure: Option<(i32, i32, u8)>,
    /// The player's stack size.
    pub count: i32,
}

/// The window for selling crops to a Manor Manager (0xFE 0x21): all crops the player has,
/// with the offer of this castle.
pub fn ex_show_sell_crop_list(manor_id: i32, crops: &[SellCropEntry]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SHOW_SELL_CROP_LIST);
    w.write_i32(manor_id);
    w.write_i32(crops.len() as i32);
    for c in crops {
        w.write_i32(c.object_id);
        w.write_i32(c.crop_id);
        w.write_i32(c.seed_level);
        w.write_u8(1);
        w.write_i32(c.reward1_item_id);
        w.write_u8(1);
        w.write_i32(c.reward2_item_id);
        match c.procure {
            Some((amount, price, reward)) => {
                w.write_i32(manor_id);
                w.write_i32(amount); // buy residual
                w.write_i32(price); // buy price
                w.write_u8(reward);
            }
            None => {
                w.write_i32(-1); // 0xFFFFFFFF: this manor doesn't buy it
                w.write_i32(0);
                w.write_i32(0);
                w.write_u8(0);
            }
        }
        w.write_i32(c.count); // my crops
    }
    w.into_bytes()
}

/// The castles that still buy a crop in this period, with amount, price and reward (0xFE
/// 0x22).
pub fn ex_show_procure_crop_detail(crop_id: i32, castles: &[(i32, i32, i32, u8)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_SHOW_PROCURE_CROP_DETAIL);
    w.write_i32(crop_id);
    w.write_i32(castles.len() as i32);
    for &(castle_id, amount, price, reward) in castles {
        w.write_i32(castle_id); // manor
        w.write_i32(amount); // buy residual
        w.write_i32(price); // buy price
        w.write_u8(reward); // reward type
    }
    w.into_bytes()
}

/// The player's PC cafe points (0xFE 0x31). `add_point` is below 0 when points are spent.
/// The last value is `time * 3` seconds.
pub fn ex_pccafe_point_info(points: i32, add_point: i32, time: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_PC_CAFE_POINT_INFO);
    w.write_i32(points); // num points
    w.write_i32(add_point); // points inc display
    w.write_u8(1); // period type (1 = acquisition)
    w.write_i32(42); // remain time
    w.write_u8(if add_point < 0 { 3 } else { 0 }); // point type (3 = using points)
    w.write_i32(time * 3); // seconds * 3
    w.into_bytes()
}

/// Opens the map of the world (0x9D). `seven_signs_period` is the current period of the
/// Seven Signs.
pub fn show_mini_map(map_id: i32, seven_signs_period: u8) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SHOW_MINI_MAP);
    w.write_i32(map_id);
    w.write_u8(seven_signs_period);
    w.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::{CropInfoEntry, ex_show_crop_info};
    use crate::network::server_packets::opcodes;
    use commons::network::PacketWriter;

    #[test]
    fn ex_show_crop_info_layout_matches_java() {
        // One crop, with the buttons hidden.
        let crops = [CropInfoEntry {
            crop_id: 5000,
            amount: 10,
            start_amount: 40,
            price: 999,
            reward: 2,
            seed_level: 3,
            reward1_item_id: 6000,
            reward2_item_id: 6001,
        }];
        let bytes = ex_show_crop_info(1, true, Some(&crops));

        let mut exp = PacketWriter::new();
        exp.write_u8(opcodes::EX);
        exp.write_i16(opcodes::EX_SHOW_CROP_INFO);
        exp.write_u8(1); // hide buttons
        exp.write_i32(1); // manor id
        exp.write_i32(0);
        exp.write_i32(1); // crop count
        exp.write_i32(5000);
        exp.write_i32(10);
        exp.write_i32(40);
        exp.write_i32(999);
        exp.write_u8(2); // reward type
        exp.write_i32(3); // seed level
        exp.write_u8(1);
        exp.write_i32(6000);
        exp.write_u8(1);
        exp.write_i32(6001);
        assert_eq!(bytes, exp.into_bytes());

        // Without crops the count is 0.
        let none = ex_show_crop_info(7, false, None);
        let mut exp_none = PacketWriter::new();
        exp_none.write_u8(opcodes::EX);
        exp_none.write_i16(opcodes::EX_SHOW_CROP_INFO);
        exp_none.write_u8(0);
        exp_none.write_i32(7);
        exp_none.write_i32(0);
        exp_none.write_i32(0);
        assert_eq!(none, exp_none.into_bytes());
    }
}
