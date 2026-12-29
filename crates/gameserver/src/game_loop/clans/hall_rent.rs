//! The weekly rent of an auctioned clan hall. It is taken from the warehouse of
//! the owner's clan. An owner who cannot pay has one more day, then loses the hall.

use super::hall_ownership::{free_hall, save_hall, schedule_hall_timer};
use crate::game_loop::clans;
use crate::game_loop::clans::hall_auction::take_clan_adena;
use crate::game_loop::time::MILLIS_PER_DAY;
use crate::network::server_packets::{SmParam, sm_ids, system_message_with};
use crate::scheduler::ScheduledTask;
use crate::world::World;

pub(crate) const MILLIS_PER_WEEK: i64 = 7 * MILLIS_PER_DAY;

pub(super) fn start_first_week(world: &mut World, hall_id: i32) {
    rent_paid_until(
        world,
        hall_id,
        commons::util::now_millis() + MILLIS_PER_WEEK,
        true,
    );
}

pub(super) fn stop(world: &mut World, hall_id: i32) {
    if let Some(hall) = world.clan_halls.get_mut(&hall_id) {
        hall.paid_until = 0;
        hall.rent_is_paid = true;
        hall.rent_tick = 0;
    }
    save_hall(world, hall_id);
}

fn rent_paid_until(world: &mut World, hall_id: i32, paid_until: i64, is_paid: bool) {
    if let Some(hall) = world.clan_halls.get_mut(&hall_id) {
        hall.paid_until = paid_until;
        hall.rent_is_paid = is_paid;
    }
    save_hall(world, hall_id);
    schedule_next_rent(world, hall_id);
}

pub(crate) fn schedule_next_rent(world: &mut World, hall_id: i32) {
    let Some(due_ms) = world.clan_halls.get(&hall_id).map(|h| h.paid_until) else {
        return;
    };
    let tick = schedule_hall_timer(world, due_ms, ScheduledTask::ClanHallRent { hall_id });
    if let Some(hall) = world.clan_halls.get_mut(&hall_id) {
        hall.rent_tick = tick;
    }
}

pub(crate) fn handle_rent_timer(world: &mut World, hall_id: i32) {
    let Some(hall) = world.clan_halls.get(&hall_id) else {
        return;
    };
    let is_replaced_timer = world.tick < hall.rent_tick;
    if hall.owner_id != 0 && !is_replaced_timer {
        collect_rent(world, hall_id);
    }
}

pub(crate) fn collect_rent(world: &mut World, hall_id: i32) {
    let Some(hall) = world.clan_halls.get(&hall_id) else {
        return;
    };
    let (owner_id, rent, due_ms, had_paid) = (
        hall.owner_id,
        hall.lease,
        hall.paid_until,
        hall.rent_is_paid,
    );
    let now = commons::util::now_millis();
    if take_clan_adena(world, owner_id, rent) {
        // Weeks in which the server was off are not charged.
        let next_due_ms = Some(due_ms + MILLIS_PER_WEEK).filter(|&due| due > now);
        rent_paid_until(
            world,
            hall_id,
            next_due_ms.unwrap_or(now + MILLIS_PER_WEEK),
            true,
        );
    } else if had_paid {
        rent_paid_until(world, hall_id, now + MILLIS_PER_DAY, false);
        let warning = system_message_with(
            sm_ids::PAYMENT_FOR_YOUR_CLAN_HALL_HAS_NOT_BEEN_MADE_PLEASE_MAKE_PAYMENT_TO_YOUR_CLAN_WAREHOUSE_BY_S1_TOMORROW,
            &[SmParam::Int(rent as i32)],
        );
        clans::broadcast_to_clan(world, owner_id, &warning);
    } else {
        free_hall(world, hall_id);
        let eviction = system_message_with(
            sm_ids::THE_CLAN_HALL_FEE_IS_ONE_WEEK_OVERDUE_THEREFORE_THE_CLAN_HALL_OWNERSHIP_HAS_BEEN_REVOKED,
            &[],
        );
        clans::broadcast_to_clan(world, owner_id, &eviction);
    }
}
