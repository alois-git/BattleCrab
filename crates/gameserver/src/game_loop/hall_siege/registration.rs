//! Registering for a clan-hall siege: CT_0 `CHSiegeManager.registerClan` /
//! `unRegisterClan` / `isClanBusy`, the hall branches of `RequestJoinSiege`
//! and `RequestSiegeAttackerList`, and the hall's `SiegeInfo` window.

use crate::game_loop::helpers::{send_sm_to_player, send_to_client};
use crate::game_loop::time::{MILLIS_PER_DAY, wall_clock};
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

use super::{hall_name, owner_of};

/// CT_0 `CHSiegeManager.getNearbyClanHall(x, y, maxDist)`: the first siegable
/// hall, by id, whose residence zone lies closer than `max_dist`.
pub(crate) fn nearby_hall(world: &World, x: i32, y: i32, max_dist: f64) -> Option<i32> {
    world
        .data
        .zone_data
        .clan_halls_near(
            crate::data::zone_data::ZoneKind::SiegableHall,
            x,
            y,
            max_dist,
        )
        .into_iter()
        .filter(|id| world.hall_sieges.contains_key(id))
        .min()
}

/// The weekday (Monday = 0) of a date on the server's wall clock, as the castle
/// siege schedule counts it.
pub(crate) fn weekday_of(utc_millis: i64) -> i64 {
    (wall_clock(utc_millis).div_euclid(MILLIS_PER_DAY) + 3).rem_euclid(7)
}

/// CT_0 `isClanBusy`: the clan attacks another hall, or takes part in a castle
/// siege on the same weekday as this hall's.
pub(super) fn is_clan_busy(world: &World, clan_id: i32, hall_id: i32) -> bool {
    if world
        .hall_sieges
        .values()
        .any(|s| s.hall_id != hall_id && s.is_attacker(clan_id))
    {
        return true;
    }
    let Some(day) = world
        .hall_sieges
        .get(&hall_id)
        .map(|s| weekday_of(s.next_siege_ms))
    else {
        return false;
    };
    let now = commons::util::now_millis();
    world.sieges.iter().any(|(&castle_id, siege)| {
        weekday_of(crate::game_loop::siege::effective_siege_millis(
            world, castle_id, now,
        )) == day
            && siege.is_registered(clan_id)
    })
}

/// CT_0 `CHSiegeManager.registerClan`.
fn register(world: &mut World, player: i32, clan_id: i32, hall_id: i32) {
    let cfg = world.cfg.conquerable_hall_siege.clone();
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    let clan_level = clan.level;
    let clan_castle = clan.castle_id;
    let Some(siege) = world.hall_sieges.get(&hall_id) else {
        return;
    };
    let refusal = if clan_level < cfg.min_clan_level {
        let text = format!(
            "Only clans of level {} or higher may register for a castle siege",
            cfg.min_clan_level
        );
        crate::game_loop::helpers::send_message_to_player(world, player, &text);
        return;
    } else if siege.is_waiting_battle() {
        send_sm_to_player(
            world,
            player,
            sm_ids::THE_DEADLINE_TO_REGISTER_FOR_THE_SIEGE_OF_S1_HAS_PASSED,
            &[SmParam::Text(hall_name(world, hall_id))],
        );
        return;
    } else if siege.is_in_siege() {
        sm_ids::THIS_IS_NOT_THE_TIME_FOR_SIEGE_REGISTRATION_AND_SO_REGISTRATION_AND_CANCELLATION_CANNOT_BE_DONE
    } else if owner_of(world, hall_id) == clan_id {
        sm_ids::THE_CLAN_THAT_OWNS_THE_CASTLE_IS_AUTOMATICALLY_REGISTERED_ON_THE_DEFENDING_SIDE
    } else if clan_castle != 0
        || crate::game_loop::clans::clan_extras(world, clan_id).hideout_id != 0
    {
        sm_ids::A_CLAN_THAT_OWNS_A_CASTLE_CANNOT_PARTICIPATE_IN_ANOTHER_SIEGE
    } else if siege.is_attacker(clan_id) {
        sm_ids::YOU_HAVE_ALREADY_REQUESTED_A_SIEGE_BATTLE
    } else if is_clan_busy(world, clan_id, hall_id) {
        sm_ids::YOUR_APPLICATION_HAS_BEEN_DENIED_BECAUSE_YOU_HAVE_ALREADY_SUBMITTED_A_REQUEST_FOR_ANOTHER_SIEGE_BATTLE
    } else if siege.attackers.len() >= cfg.max_attackers {
        sm_ids::NO_MORE_REGISTRATIONS_MAY_BE_ACCEPTED_FOR_THE_ATTACKER_SIDE
    } else {
        add_attacker(world, hall_id, clan_id);
        return;
    };
    send_sm_to_player(world, player, refusal, &[]);
}

/// CT_0 `SiegableHall.addAttacker`, a no-op while no script runs the hall.
pub(crate) fn add_attacker(world: &mut World, hall_id: i32, clan_id: i32) {
    match world.hall_sieges.get_mut(&hall_id) {
        Some(siege) if siege.has_engine => {
            siege.attackers.insert(clan_id);
        }
        _ => return,
    }
    super::save_attackers(world, hall_id);
}

/// CT_0 `unRegisterClan`: only while registration is open.
fn unregister(world: &mut World, clan_id: i32, hall_id: i32) {
    let removed = world
        .hall_sieges
        .get_mut(&hall_id)
        .is_some_and(|s| s.is_registering() && s.has_engine && s.attackers.remove(&clan_id));
    if removed {
        super::save_attackers(world, hall_id);
    }
}

/// `RequestJoinSiege` for a siegable hall, after the clan-privilege check.
/// Unknown ids are ignored.
pub(crate) fn handle_join(
    world: &mut World,
    client_id: u32,
    player: i32,
    clan_id: i32,
    hall_id: i32,
    joining: bool,
) {
    // The other halls take registrations at their messenger, or none.
    if !super::is_fought_over_with_camps(hall_id) || !world.hall_sieges.contains_key(&hall_id) {
        return;
    }
    if joining {
        let grace = world
            .clans
            .get(&clan_id)
            .map_or(0, |c| c.dissolving_expiry_time);
        if commons::util::now_millis() < grace {
            send_sm_to_player(
                world,
                player,
                sm_ids::YOUR_CLAN_MAY_NOT_REGISTER_TO_PARTICIPATE_IN_A_SIEGE_WHILE_UNDER_A_GRACE_PERIOD_OF_THE_CLAN_S_DISSOLUTION,
                &[],
            );
            return;
        }
        register(world, player, clan_id, hall_id);
    } else {
        unregister(world, clan_id, hall_id);
    }
    send_siege_info(world, client_id, player, hall_id);
}

/// `RequestSiegeAttackerList` for a siegable hall.
pub(crate) fn handle_attacker_list(world: &World, client_id: u32, hall_id: i32) {
    let Some(siege) = world.hall_sieges.get(&hall_id) else {
        return;
    };
    let entries: Vec<_> = siege
        .attackers
        .iter()
        .filter_map(|&clan_id| crate::game_loop::siege::attacker_entry(world, clan_id))
        .collect();
    send_to_client(
        world,
        client_id,
        server_packets::siege_attacker_list(hall_id, &entries),
    );
}

/// CT_0 `SiegeInfo(hall, player)`: the owner, now and the next siege date.
/// The owner's leader may "set the time", which a hall does not offer.
pub(crate) fn send_siege_info(world: &World, client_id: u32, player: i32, hall_id: i32) {
    let Some(next_siege_ms) = world.hall_sieges.get(&hall_id).map(|s| s.next_siege_ms) else {
        return;
    };
    let owner_id = owner_of(world, hall_id);
    let owner = world.clans.get(&owner_id);
    let my_clan = crate::game_loop::clans::clan_of_or_zero(world, player);
    let is_leader = world
        .clans
        .get(&my_clan)
        .is_some_and(|c| c.leader_id == player);
    let pkt = server_packets::siege_info(
        hall_id,
        owner_id == my_clan && is_leader,
        owner_id,
        owner.map_or("", |c| c.name.as_str()),
        owner.map_or("", |c| c.leader_name()),
        owner.map_or(0, |c| c.ally_id),
        owner.map_or("", |c| c.ally_name.as_str()),
        (commons::util::now_millis() / 1000) as i32,
        (next_siege_ms / 1000) as i32,
        &[],
    );
    send_to_client(world, client_id, pkt);
}
