//! Who owns a clan hall, and what happens to the hall when that changes.

use crate::db::DbCommand;
use crate::game_loop::clans::{self, clan_of_or_zero, hall_auction, hall_function, hall_rent};
use crate::game_loop::hall_siege;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::time::MILLIS_PER_MINUTE;
use crate::model::clan_hall::ClanHall;
use crate::model::components::space::Position;
use crate::scheduler::ScheduledTask;
use crate::world::World;

const MILLIS_PER_TICK: i64 = 100;

pub(crate) fn hall_of_clan(world: &World, clan_id: i32) -> Option<&ClanHall> {
    if clan_id == 0 {
        return None;
    }
    world.clan_halls.values().find(|h| h.owner_id == clan_id)
}

pub(crate) fn owns_a_hall(world: &World, clan_id: i32) -> bool {
    hall_of_clan(world, clan_id).is_some()
}

/// The hall whose manager or doorman has this template id.
pub(crate) fn hall_by_npc_id(world: &World, npc_id: i32) -> Option<i32> {
    let hall = world.clan_halls.values().find(|h| h.npcs.contains(&npc_id));
    hall.map(|h| h.id)
}

fn is_auctionable(world: &World, hall_id: i32) -> bool {
    let hall = world.clan_halls.get(&hall_id);
    hall.is_some_and(|h| h.is_auctionable())
}

/// Gives a hall to a clan. An auctioned one starts empty, closed and with a week
/// of rent paid, and the bids on it are settled.
pub(crate) fn give_hall(world: &mut World, hall_id: i32, clan_id: i32) {
    if !is_auctionable(world, hall_id) {
        hall_siege::free_hall(world, hall_id);
        return hall_siege::set_owner(world, hall_id, clan_id);
    }
    hall_auction::withdraw_bid_of_new_owner(world, hall_id, clan_id);
    hall_auction::settle_bids(world, hall_id, Some(clan_id));
    hall_auction::remove_auction(world, hall_id);
    let previous_owner = change_owner(world, hall_id, clan_id);
    hall_rent::start_first_week(world, hall_id);
    refresh_clan_window(world, previous_owner);
    refresh_clan_window(world, clan_id);
    banish_others(world, hall_id);
}

/// Takes a hall from its owner. An auctioned one is up for auction again.
pub(crate) fn free_hall(world: &mut World, hall_id: i32) {
    if !is_auctionable(world, hall_id) {
        return hall_siege::free_hall(world, hall_id);
    }
    hall_auction::settle_bids(world, hall_id, None);
    let previous_owner = change_owner(world, hall_id, 0);
    hall_rent::stop(world, hall_id);
    refresh_clan_window(world, previous_owner);
    hall_auction::start_new_week(world, hall_id);
}

/// Returns the previous owner, 0 if there was none.
fn change_owner(world: &mut World, hall_id: i32, clan_id: i32) -> i32 {
    let Some(hall) = world.clan_halls.get_mut(&hall_id) else {
        return 0;
    };
    let previous_owner = std::mem::replace(&mut hall.owner_id, clan_id);
    hall_function::remove_all_functions(world, hall_id);
    open_close_hall_doors(world, hall_id, false);
    previous_owner
}

pub(crate) fn refresh_clan_window(world: &World, clan_id: i32) {
    let Some(packet) = clans::pledge_show_info_update_of(world, clan_id) else {
        return;
    };
    for member in clans::online_members(world, clan_id) {
        send_to_player(world, member, packet.clone());
    }
}

/// Sends everybody who is in the hall and not in the owner's clan outside.
pub(crate) fn banish_others(world: &mut World, hall_id: i32) {
    let Some(hall) = world.clan_halls.get(&hall_id) else {
        return;
    };
    let (owner_id, (x, y, z)) = (hall.owner_id, hall.banish);
    let outsiders: Vec<i32> = world
        .in_game_player_oids()
        .filter(|&player| {
            clan_of_or_zero(world, player) != owner_id && is_in_hall(world, hall_id, player)
        })
        .collect();
    for player in outsiders {
        crate::game_loop::death::teleport_player(world, player, x, y, z);
    }
}

fn is_in_hall(world: &World, hall_id: i32, player: i32) -> bool {
    let position = world.objects.get_component::<Position>(&player);
    position.is_some_and(|p| world.data.zone_data.clan_hall_at(p.x, p.y, p.z) == Some(hall_id))
}

pub(crate) fn open_close_hall_doors(world: &mut World, hall_id: i32, open: bool) {
    let hall = world.clan_halls.get(&hall_id);
    let doors = hall.map(|h| h.doors.clone()).unwrap_or_default();
    for door_id in doors {
        crate::game_loop::npc::doors::set_door_by_id(world, door_id, open);
    }
}

/// `ClanTable.destroyClan`: the hall goes back to auction, and a bid is lost
/// with the warehouse it came from.
pub(crate) fn on_clan_destroyed(world: &mut World, clan_id: i32) {
    if let Some(hall_id) = hall_auction::hall_bid_on(world, clan_id) {
        hall_auction::remove_bid(world, hall_id, clan_id);
    }
    let auctioned_hall = hall_of_clan(world, clan_id).filter(|h| h.is_auctionable());
    if let Some(hall_id) = auctioned_hall.map(|h| h.id) {
        free_hall(world, hall_id);
    }
}

/// Schedules a timer of a hall and returns its tick.
///
/// A timer that is already due waits a minute: right after a server start the
/// clans and their warehouses are not loaded yet.
pub(super) fn schedule_hall_timer(world: &mut World, due_ms: i64, task: ScheduledTask) -> u64 {
    let delay_ms = (due_ms - commons::util::now_millis()).max(MILLIS_PER_MINUTE);
    let tick = world.tick + (delay_ms / MILLIS_PER_TICK) as u64;
    world.scheduler.schedule(tick, task);
    tick
}

pub(super) fn save_hall(world: &World, hall_id: i32) {
    let Some(hall) = world.clan_halls.get(&hall_id) else {
        return;
    };
    let _ = world.db.send(DbCommand::SaveClanHall {
        id: hall_id,
        owner_id: hall.owner_id,
        paid_until: hall.paid_until,
        rent_is_paid: hall.rent_is_paid,
    });
}
