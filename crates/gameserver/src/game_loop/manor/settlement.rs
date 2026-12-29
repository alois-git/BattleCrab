//! What the castle gets and pays when a period ends.

use super::castle_owner_clan_id;
use super::persist::notify_leader;
use super::reference_price;
/// The castles that have a manor and an owner. Nothing happens for the others.
use crate::model::manor::CropProcure;
use crate::network::server_packets::sm_ids;
use crate::world::World;
pub(super) fn owned_manor_castles(world: &World) -> Vec<i32> {
    world
        .data
        .manor
        .manor_castle_ids()
        .into_iter()
        .filter(|&id| castle_owner_clan_id(world, id).is_some())
        .collect()
}

/// Settles the period that ends. This must run before the next period starts.
///
/// - The owner's clan gets 90 % of the crops that players sold, as mature crops in the
///   warehouse. If that rounds to 0, it usually gets one.
/// - The adena for crops that nobody sold goes back to the castle.
pub(super) fn settle_closing_period(world: &mut World, castle_id: i32) {
    let Some(clan_id) = castle_owner_clan_id(world, castle_id) else {
        return;
    };
    let closing: Vec<CropProcure> = world.manor.crop_procure(castle_id, false).to_vec();
    for crop in closing {
        if crop.start_amount <= 0 {
            continue;
        }
        if crop.start_amount != crop.amount {
            let sold = crop.start_amount - crop.amount;
            let mut count = (sold as f64 * 0.9) as i64;
            if count < 1 && world.roll(99) < 90 {
                count = 1;
            }
            if count > 0
                && let Some(mature_id) = world
                    .data
                    .manor
                    .seed_by_crop(crop.crop_id)
                    .map(|s| s.mature_id)
            {
                add_to_clan_warehouse(world, clan_id, mature_id, count);
            }
        }
        // Reserved-but-unused money goes back to the vault, untaxed.
        if crop.amount > 0 {
            crate::game_loop::siege::treasury::add_to_treasury_no_tax(
                world,
                castle_id,
                crop.amount * crop.price,
            );
        }
    }
}

/// If the castle cannot pay for the period that just started, the plan of the next one is
/// deleted. Nothing is paid here.
pub(super) fn gate_next_period_on_treasury(world: &mut World, castle_id: i32) {
    if crate::game_loop::siege::treasury::treasury(world, castle_id)
        < manor_cost(world, castle_id, false)
    {
        world.manor.set_seed_production(castle_id, true, Vec::new());
        world.manor.set_crop_procure(castle_id, true, Vec::new());
    }
}

/// The lord pays for the next plan. Without enough money, or without room in the
/// clan warehouse for the crops, the plan is cancelled and the leader is told.
pub(super) fn charge_next_period(world: &mut World, castle_id: i32) {
    let Some(clan_id) = castle_owner_clan_id(world, castle_id) else {
        return;
    };
    // Slots the next period's crops would need: one per crop line that is set up
    // and has no mature stack in the warehouse already.
    let slots = world
        .manor
        .crop_procure(castle_id, true)
        .iter()
        .filter(|c| c.start_amount > 0)
        .filter_map(|c| {
            world
                .data
                .manor
                .seed_by_crop(c.crop_id)
                .map(|s| s.mature_id)
        })
        .filter(|&mature_id| {
            world
                .clans
                .get(&clan_id)
                .is_none_or(|clan| clan.warehouse.0.count_of(mature_id) == 0)
        })
        .count() as i32;
    let fits = world.clans.get(&clan_id).is_some_and(|clan| {
        (clan.warehouse.size() as i32 + slots) <= world.cfg.character.warehouse_slots_clan
    });
    let cost = manor_cost(world, castle_id, true);
    if !fits || crate::game_loop::siege::treasury::treasury(world, castle_id) < cost {
        world.manor.set_seed_production(castle_id, true, Vec::new());
        world.manor.set_crop_procure(castle_id, true, Vec::new());
        notify_leader(
            world,
            castle_id,
            sm_ids::THE_AMOUNT_IS_NOT_SUFFICIENT_AND_SO_THE_MANOR_IS_NOT_IN_OPERATION,
        );
    } else {
        crate::game_loop::siege::treasury::add_to_treasury_no_tax(world, castle_id, -cost);
    }
}

/// What a period costs the castle: the normal price of all seeds, and the money for all
/// crops it wants to buy.
pub(crate) fn manor_cost(world: &World, castle_id: i32, next_period: bool) -> i64 {
    let seeds: i64 = world
        .manor
        .seed_production(castle_id, next_period)
        .iter()
        .map(|sp| match world.data.manor.seed_by_id(sp.seed_id) {
            None => 1,
            Some(_) => i64::from(reference_price(world, sp.seed_id)) * sp.start_amount,
        })
        .sum();
    let crops: i64 = world
        .manor
        .crop_procure(castle_id, next_period)
        .iter()
        .map(|cp| cp.price * cp.start_amount)
        .sum();
    seeds + crops
}

/// Puts items into the clan warehouse and saves them.
fn add_to_clan_warehouse(world: &mut World, clan_id: i32, item_id: i32, count: i64) {
    let stackable = world
        .data
        .item_data
        .get(item_id)
        .is_some_and(|t| t.is_stackable);
    let has_stack = world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.warehouse.0.count_of(item_id) > 0);
    // A new stack/instance needs an object id; a merge doesn't use one.
    let object_id = if stackable && has_stack {
        0
    } else {
        match world.alloc_object_id() {
            Some(id) => id,
            None => return,
        }
    };
    let World { clans, data, .. } = world;
    if let Some(clan) = clans.get_mut(&clan_id) {
        clan.warehouse
            .0
            .add_item(&data.item_data, object_id, item_id, count);
    }
    crate::game_loop::commerce::warehouse::persist_clan_warehouse(world, clan_id);
}
