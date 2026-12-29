//! The functions an owner rents for its clan hall: recovery, teleports, support
//! magic, item creation and decoration.
//!
//! The first fee comes from the inventory of the player who orders the function,
//! all later ones from the clan warehouse. A function that cannot be paid stops.

use super::hall_auction::take_clan_adena;
use super::hall_ownership::schedule_hall_timer;
use crate::data::clan_hall_deco_data::HallFunctionPrice;
use crate::data::item_data::ADENA_ID;
use crate::db::DbCommand;
use crate::game_loop::character::inventory;
use crate::game_loop::time::MILLIS_PER_DAY;
use crate::model::clan_hall::{ActiveFunction, HallFunction};
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// 0 when the hall does not have the function.
pub(crate) fn function_level(world: &World, hall_id: i32, function: HallFunction) -> i32 {
    active_function(world, hall_id, function).map_or(0, |f| f.level)
}

pub(crate) fn active_function(
    world: &World,
    hall_id: i32,
    function: HallFunction,
) -> Option<ActiveFunction> {
    world
        .clan_hall_functions
        .get(&hall_id)?
        .get(&function)
        .copied()
}

/// How much a recovery function of the hall adds, in percent.
pub(crate) fn recovery_percent(world: &World, hall_id: i32, function: HallFunction) -> i32 {
    function.percent(function_level(world, hall_id, function))
}

pub(crate) fn price_of(
    world: &World,
    function: HallFunction,
    level: i32,
) -> Option<HallFunctionPrice> {
    world.data.clan_hall_deco.price(function, level).copied()
}

/// Orders a function, or changes its level. Returns `false` if the player does not
/// have the adena. A new level starts a new period at its own price.
pub(crate) fn buy_function(
    world: &mut World,
    client_id: u32,
    player: i32,
    hall_id: i32,
    (function, level): (HallFunction, i32),
) -> bool {
    let Some(price) = price_of(world, function, level) else {
        return false;
    };
    if !inventory::take_exactly(world, client_id, player, ADENA_ID, price.adena) {
        return false;
    }
    let expiration = commons::util::now_millis() + price.days * MILLIS_PER_DAY;
    set_function(world, hall_id, function, level, expiration);
    broadcast_decoration(world, hall_id);
    true
}

pub(crate) fn set_function(
    world: &mut World,
    hall_id: i32,
    function: HallFunction,
    level: i32,
    expiration: i64,
) {
    let _ = world.db.send(DbCommand::SaveResidenceFunction {
        residence_id: hall_id,
        func_id: function.id(),
        level,
        expiration,
    });
    restore_function(world, hall_id, function, level, expiration);
}

/// Activates a function that is already saved.
pub(crate) fn restore_function(
    world: &mut World,
    hall_id: i32,
    function: HallFunction,
    level: i32,
    expiration: i64,
) {
    let fee_task = ScheduledTask::ClanHallFunctionFee { hall_id, function };
    let fee_tick = schedule_hall_timer(world, expiration, fee_task);
    let active = ActiveFunction {
        level,
        expiration,
        fee_tick,
    };
    world
        .clan_hall_functions
        .entry(hall_id)
        .or_default()
        .insert(function, active);
}

/// Returns whether the hall had the function.
pub(crate) fn remove_function(world: &mut World, hall_id: i32, function: HallFunction) -> bool {
    let functions = world.clan_hall_functions.get_mut(&hall_id);
    let was_active = functions.is_some_and(|f| f.remove(&function).is_some());
    if was_active {
        let _ = world.db.send(DbCommand::RemoveResidenceFunction {
            residence_id: hall_id,
            func_id: function.id(),
        });
        broadcast_decoration(world, hall_id);
    }
    was_active
}

pub(crate) fn remove_all_functions(world: &mut World, hall_id: i32) {
    for function in HallFunction::ALL {
        remove_function(world, hall_id, function);
    }
}

pub(crate) fn handle_fee_timer(world: &mut World, hall_id: i32, function: HallFunction) {
    let active = active_function(world, hall_id, function);
    if active.is_some_and(|f| world.tick >= f.fee_tick) {
        collect_fee(world, hall_id, function);
    }
}

pub(crate) fn collect_fee(world: &mut World, hall_id: i32, function: HallFunction) {
    let level = function_level(world, hall_id, function);
    let owner_id = world.clan_halls.get(&hall_id).map_or(0, |h| h.owner_id);
    let price = price_of(world, function, level);
    let paid = price.filter(|price| take_clan_adena(world, owner_id, price.adena));
    if let Some(price) = paid {
        let expiration = commons::util::now_millis() + price.days * MILLIS_PER_DAY;
        set_function(world, hall_id, function, level, expiration);
    } else {
        remove_function(world, hall_id, function);
    }
}

/// `ClanHallDecoration`: which furniture the client draws in the hall.
pub(crate) fn decoration_packet(world: &World, hall_id: i32) -> Vec<u8> {
    let depth = |function| {
        let level = function_level(world, hall_id, function);
        price_of(world, function, level).map_or(0, |price| price.decoration_depth)
    };
    server_packets::clan_hall_decoration(hall_id, depth)
}

fn broadcast_decoration(world: &World, hall_id: i32) {
    let packet = decoration_packet(world, hall_id);
    let npcs = world
        .clan_halls
        .get(&hall_id)
        .map(|h| h.npcs.as_slice())
        .unwrap_or_default();
    let managers = npcs.iter().filter(|&&npc_id| is_manager(world, npc_id));
    for npc in managers.flat_map(|&npc_id| world.npcs_with_id(npc_id)) {
        crate::game_loop::net::broadcast::broadcast_including_self(world, *npc, &packet);
    }
}

pub(crate) fn is_manager(world: &World, npc_id: i32) -> bool {
    let template = world.data.npc_data.get(npc_id);
    template.is_some_and(|t| t.type_name == "ClanHallManager")
}
