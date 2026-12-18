//! The ex_show_* packet entry builders for seeds and crops.

/// `ExShowSeedSetting`'s list — every seed the castle can farm, with its
/// catalogue limits/prices and the owner's current/next-period settings.
use crate::network::server_packets;
use crate::world::World;
pub(super) fn seed_setting_entries(
    world: &World,
    castle_id: i32,
) -> Vec<server_packets::SeedSettingEntry> {
    let rate = world.cfg.rates.rate_drop_manor;
    world
        .data
        .manor
        .seeds_for_castle(castle_id)
        .iter()
        .map(|seed| {
            let price = reference_price(world, seed.seed_id);
            server_packets::SeedSettingEntry {
                seed_id: seed.seed_id,
                level: seed.level,
                reward1_item_id: seed.reward1,
                reward2_item_id: seed.reward2,
                seed_limit: seed.limit_seeds * rate,
                seed_reference_price: price,
                seed_min_price: (price as f64 * 0.6) as i32,
                seed_max_price: price * 10,
                current: world
                    .manor
                    .seed_product(castle_id, seed.seed_id, false)
                    .map(|sp| (int(sp.start_amount), int(sp.price))),
                next: world
                    .manor
                    .seed_product(castle_id, seed.seed_id, true)
                    .map(|sp| (int(sp.start_amount), int(sp.price))),
            }
        })
        .collect()
}

/// `ExShowCropSetting`'s list — every crop the castle can buy, with its
/// catalogue limits/prices and the owner's current/next-period settings.
pub(super) fn crop_setting_entries(
    world: &World,
    castle_id: i32,
) -> Vec<server_packets::CropSettingEntry> {
    let rate = world.cfg.rates.rate_drop_manor;
    world
        .data
        .manor
        .seeds_for_castle(castle_id)
        .iter()
        .map(|seed| {
            let price = reference_price(world, seed.crop_id);
            server_packets::CropSettingEntry {
                crop_id: seed.crop_id,
                level: seed.level,
                reward1_item_id: seed.reward1,
                reward2_item_id: seed.reward2,
                crop_limit: seed.limit_crops * rate,
                crop_min_price: (price as f64 * 0.6) as i32,
                crop_max_price: price * 10,
                current: world
                    .manor
                    .crop_procure_for(castle_id, seed.crop_id, false)
                    .map(|cp| (int(cp.start_amount), int(cp.price), cp.reward_type as u8)),
                next: world
                    .manor
                    .crop_procure_for(castle_id, seed.crop_id, true)
                    .map(|cp| (int(cp.start_amount), int(cp.price), cp.reward_type as u8)),
            }
        })
        .collect()
}

/// `ExShowSeedInfo`'s list — the castle's live [`SeedProduction`] for the
/// period, each line's level/rewards resolved from the seed catalogue (Java's
/// `getSeed(seedId)`; unknown ⇒ level 0, rewards 0).
///
/// [`SeedProduction`]: SeedProduction
pub(super) fn seed_info_entries(
    world: &World,
    castle_id: i32,
    next_period: bool,
) -> Vec<server_packets::SeedInfoEntry> {
    world
        .manor
        .seed_production(castle_id, next_period)
        .iter()
        .map(|sp| {
            let seed = world.data.manor.seed_by_id(sp.seed_id);
            server_packets::SeedInfoEntry {
                seed_id: sp.seed_id,
                amount: int(sp.amount),
                start_amount: int(sp.start_amount),
                price: int(sp.price),
                seed_level: seed.map_or(0, |s| s.level),
                reward1_item_id: seed.map_or(0, |s| s.reward1),
                reward2_item_id: seed.map_or(0, |s| s.reward2),
            }
        })
        .collect()
}

/// `ExShowCropInfo`'s list — the castle's live [`CropProcure`] for the period,
/// each line's level/rewards resolved via the crop's seed (Java's
/// `getSeedByCrop(cropId)`; unknown ⇒ level 0, rewards 0).
///
/// [`CropProcure`]: CropProcure
pub(super) fn crop_info_entries(
    world: &World,
    castle_id: i32,
    next_period: bool,
) -> Vec<server_packets::CropInfoEntry> {
    world
        .manor
        .crop_procure(castle_id, next_period)
        .iter()
        .map(|cp| {
            let seed = world.data.manor.seed_by_crop(cp.crop_id);
            server_packets::CropInfoEntry {
                crop_id: cp.crop_id,
                amount: int(cp.amount),
                start_amount: int(cp.start_amount),
                price: int(cp.price),
                reward: cp.reward_type as u8,
                seed_level: seed.map_or(0, |s| s.level),
                reward1_item_id: seed.map_or(0, |s| s.reward1),
                reward2_item_id: seed.map_or(0, |s| s.reward2),
            }
        })
        .collect()
}

/// `ExShowManorDefaultInfo`'s crop list — one line per distinct crop
/// ([`ManorData::all_crops`]) with the seed/crop reference prices resolved from
/// item data (Java `Seed` resolves these from `ItemData` at load; missing item
/// ⇒ price 1, matching Java's `(item != null) ? … : 1`).
pub(super) fn default_entries(world: &World) -> Vec<server_packets::ManorDefaultEntry> {
    world
        .data
        .manor
        .all_crops()
        .into_iter()
        .map(|seed| server_packets::ManorDefaultEntry {
            crop_id: seed.crop_id,
            level: seed.level,
            seed_reference_price: reference_price(world, seed.seed_id),
            crop_reference_price: reference_price(world, seed.crop_id),
            reward1_item_id: seed.reward1,
            reward2_item_id: seed.reward2,
        })
        .collect()
}

pub(super) fn reference_price(world: &World, item_id: i32) -> i32 {
    world
        .data
        .item_data
        .get(item_id)
        .map_or(1, |t| t.price as i32)
}

/// An amount/price narrowed to the `int` the CT_0 manor packets write.
pub(super) fn int(value: i64) -> i32 {
    value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// `BuyListSeed`'s rows — the castle's current seed production that still has
/// stock at a non-zero price.
pub(super) fn seed_buy_entries(world: &World, castle_id: i32) -> Vec<server_packets::SeedBuyEntry> {
    world
        .manor
        .seed_production(castle_id, false)
        .iter()
        .filter(|sp| sp.amount > 0 && sp.price > 0)
        .map(|sp| server_packets::SeedBuyEntry {
            seed_id: sp.seed_id,
            amount: int(sp.amount),
            price: int(sp.price),
        })
        .collect()
}

/// `ExShowSellCropList`'s rows — one per crop id the catalogue knows that the
/// player carries (Java `inventory.getItemByItemId(cropId)`), with the manor's
/// current procurement when it still buys that crop.
pub(super) fn sell_crop_entries(
    world: &World,
    player_oid: i32,
    castle_id: i32,
) -> Vec<server_packets::SellCropEntry> {
    let Some(inv) = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&player_oid)
    else {
        return Vec::new();
    };
    world
        .data
        .manor
        .all_crops()
        .into_iter()
        .filter_map(|seed| {
            let item = inv.items().iter().find(|i| i.item_id == seed.crop_id)?;
            let procure = world
                .manor
                .crop_procure_for(castle_id, seed.crop_id, false)
                .filter(|cp| cp.amount > 0)
                .map(|cp| (int(cp.amount), int(cp.price), cp.reward_type as u8));
            Some(server_packets::SellCropEntry {
                object_id: item.object_id,
                crop_id: seed.crop_id,
                seed_level: seed.level,
                reward1_item_id: seed.reward1,
                reward2_item_id: seed.reward2,
                procure,
                count: int(item.count),
            })
        })
        .collect()
}

/// `ExShowProcureCropDetail`'s rows — every castle whose current procurement
/// of `crop_id` still has room: `(castle_id, amount, price, reward)`.
pub(super) fn procure_crop_detail_entries(world: &World, crop_id: i32) -> Vec<(i32, i32, i32, u8)> {
    let mut castle_ids: Vec<i32> = world.castles.iter().map(|c| c.id).collect();
    castle_ids.sort_unstable();
    castle_ids
        .into_iter()
        .filter_map(|castle_id| {
            let cp = world.manor.crop_procure_for(castle_id, crop_id, false)?;
            (cp.amount > 0).then(|| {
                (
                    castle_id,
                    int(cp.amount),
                    int(cp.price),
                    cp.reward_type as u8,
                )
            })
        })
        .collect()
}
