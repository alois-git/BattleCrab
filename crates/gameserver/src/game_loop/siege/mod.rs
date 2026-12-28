//! Castle siege lifecycle — Java `Siege.startSiege`/`endSiege`, the timed-event
//! skeleton: announce the start to everyone, set the in-progress flag, and
//! schedule the auto-end after the siege length; the auto-end announces the
//! finish and clears the flag.
//!
//! The battlefield landed with G24 and lives here too: control/flame towers and
//! siege guards (`spawn_siege_npcs`), the siege zone and its PvP
//! (`zones::refresh_siege_zone_for_all`), siege flags, and the winner's
//! ownership change (`capture`).
//!
//! What is still deferred is narrow and marked at its own site: castle crests,
//! `Castle.removeUpgrade()` (castle *functions* — the chamberlain's door/trap
//! tiers — are not modelled at all, so there is nothing to strip), the
//! and two registration refusal messages.

mod battlefield;
mod capture;
mod doors;
mod mercenaries;
// Unlike the tick drivers in `game_loop/mod.rs`, this re-export is load-bearing:
// `game_loop::tests` is a **sibling** of `siege`, not a descendant, so it cannot
// name `siege::mercenaries` while that module is private. Deleting this line
// does not compile.
#[cfg(test)]
pub(crate) use mercenaries::clear_castle as clear_castle_mercenaries;
pub(crate) use mercenaries::handle_confirm as handle_mercenary_confirm;
pub(crate) use mercenaries::use_ticket as use_mercenary_ticket;
mod packets;
mod registration;
mod resume;
pub(crate) use registration::SIEGE_CLAN_MIN_LEVEL;
pub(crate) use resume::{
    handle_scheduled_siege_save, keep_interrupted_sieges, resume_interrupted_sieges,
};
mod schedule;
pub(crate) mod treasury;

use crate::db::DbCommand;
use crate::game_loop::combat::pvp;
use crate::game_loop::time::MILLIS_PER_MINUTE;
use crate::model::Player;
use crate::model::siege::SiegeSpawn;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;
use battlefield::{is_defending_clan, spawn_siege_npcs};
pub(crate) use battlefield::{
    active_siege_castle_at, active_siege_field_at, active_siege_guard_field, attackable_siege_flag,
    attackable_siege_guard, attackable_siege_tower, headquarters_of_clan, is_siege_defender, killed_control_tower,
    killed_siege_flag, place_siege_flag,
};
#[cfg(test)]
pub(crate) use capture::BLOOD_ALLIANCE_REWARD;
#[cfg(test)]
pub(crate) use capture::spawn_towers_for_test;
pub(crate) use capture::{
    capture, move_off_battlefield_at_login, point_near_flag, random_village_point,
    set_show_npc_crest,
};
use capture::{
    increase_blood_alliance, record_castle_taken_for_nobles, reset_castle_ticket_count,
    teleport_all_to_town,
};
pub(crate) use doors::{attackable_door, can_damage_door, damage_door, engrave, oust_all_players};
use doors::{despawn_siege_npcs, spawn_castle_doors, teleport_non_owners};
pub(crate) use packets::{
    attacker_entry, handle_request_confirm_siege_waiting_list, handle_request_join_siege,
    handle_request_set_castle_siege_time, handle_request_siege_attacker_list,
    handle_request_siege_defender_list, list_register_clan, send_siege_info,
};
#[cfg(test)]
pub(crate) use registration::check_can_register;
#[cfg(test)]
pub(crate) use registration::is_registration_over;
pub(crate) use registration::{
    RegisterOutcome, approve_defender, cancel_registration, is_registration_open, register,
    remove_registration,
};
pub(crate) use schedule::effective_siege_millis;
#[cfg(test)]
pub(crate) use schedule::run_auto_task;
use schedule::{arm_siege_timer, prepare_next_siege, selectable_siege_times};
pub(crate) use schedule::{
    handle_scheduled_siege_end, handle_scheduled_siege_start, next_siege_millis,
    schedule_all_at_boot,
};

/// `SiegeManager.getSiegeLength()` — `SiegeLength = 120` (minutes) in Siege.ini.
const SIEGE_LENGTH_MIN: i32 = 120;
const SIEGE_LENGTH_MS: i64 = SIEGE_LENGTH_MIN as i64 * MILLIS_PER_MINUTE;

/// `Siege.startSiege`: the battle begins, or is cancelled when no clan
/// registered to attack.
pub(crate) fn start_siege(world: &mut World, castle_id: i32) {
    let Some(siege) = world.sieges.get(&castle_id).filter(|s| !s.in_progress) else {
        return;
    };
    if siege.has_attackers() {
        begin_battle(world, castle_id);
    } else {
        cancel_siege_without_attackers(world, castle_id);
    }
}

fn cancel_siege_without_attackers(world: &mut World, castle_id: i32) {
    let owner = owner_clan_id_opt(world, castle_id);
    let announcement = if owner.is_some() {
        sm_ids::S1_S_SIEGE_WAS_CANCELED_BECAUSE_THERE_WERE_NO_CLANS_THAT_PARTICIPATED
    } else {
        sm_ids::THE_SIEGE_OF_S1_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_INTEREST
    };
    broadcast_sm(world, announcement, castle_id);
    if let Some(owner) = owner {
        increase_blood_alliance(world, owner);
    }
    clear_siege_rosters(world, castle_id);
    prepare_next_siege(world, castle_id);
}

/// `Siege.clearSiegeClan`: every clan has to register again for the next siege.
fn clear_siege_rosters(world: &mut World, castle_id: i32) {
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.clans.clear();
    }
    let _ = world.db.send(DbCommand::ClearSiegeClans { castle_id });
}

fn begin_battle(world: &mut World, castle_id: i32) {
    // The castle owner at start — `endSiege` compares against it (Java
    // `_firstOwnerClanId = _castle.getOwnerId()`).
    let first_owner = owner_clan_id(world, castle_id);
    let Some(siege) = world.sieges.get_mut(&castle_id) else {
        return;
    };
    siege.in_progress = true;
    siege.first_owner_clan_id = first_owner;
    if first_owner != 0 {
        siege.enlist_owner(first_owner);
    }

    // Java `updatePlayerSiegeStateFlags(false)` + `updateZoneStatusForCharacters
    // Inside`: now that the siege is active, participants standing in the zone
    // gain the in-siege crown (UserInfo 0x80) + attackable icon. Runs before the
    // teleport below, matching Java's order.
    super::space::zones::refresh_siege_zone_for_all(world);

    // "The <castle> siege has started." + the siege sound, to everyone.
    broadcast_sm(world, sm_ids::THE_SIEGE_OF_S1_HAS_STARTED, castle_id);
    world.broadcast_to_all_online(&server_packets::play_sound("systemmsg_eu.17"));

    // Auto-end after the siege length (Java `ScheduleEndSiegeTask`).
    arm_battle_end(world, castle_id, SIEGE_LENGTH_MS);

    // `teleportPlayer(NotOwner, TOWN)` — Java clears the battlefield of
    // everyone but the owning clan at the bell, attackers included; they walk
    // back in and an attacker leader plants a headquarters
    // (`build_headquarters`) to respawn there instead of in town.
    teleport_non_owners(world, castle_id);

    // `_castle.spawnDoor()` — close the castle gates at full HP for the battle.
    spawn_castle_doors(world, castle_id, false);
    let spawns = battlefield_spawns(world, castle_id);
    spawn_siege_npcs(world, castle_id, &spawns);

    // `updatePlayerSiegeStateFlags(false)` — every online member of a
    // registered clan learns which side they are on.
    update_player_siege_state_flags(world, castle_id, false);

    // `Castle.getZone().setActive` is modelled by the in-progress flag the
    // siege-zone PvP check reads.
    crate::game_loop::quests::notify_castle_siege_start(world, castle_id);

    resume::save_running_siege(world, castle_id);
    resume::arm_periodic_save(world, castle_id);
}

fn arm_battle_end(world: &mut World, castle_id: i32, time_left_ms: i64) {
    let ends_at_tick = world.tick + crate::scheduler::ms_to_ticks(time_left_ms);
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.battle_ends_at_tick = ends_at_tick;
    }
    arm_siege_timer(world, castle_id, time_left_ms, |timer_seq| {
        ScheduledTask::SiegeEnd {
            castle_id,
            timer_seq,
        }
    });
}

/// `spawnControlTower()` / `spawnFlameTower()` + `spawnSiegeGuard()`, and the
/// mercenaries the owner posted with tickets between sieges.
fn battlefield_spawns(world: &World, castle_id: i32) -> Vec<SiegeSpawn> {
    let towers = world.data.siege_towers.get(&castle_id);
    let guards = world.siege_guards.get(&castle_id);
    towers
        .into_iter()
        .chain(guards)
        .flatten()
        .copied()
        .chain(mercenaries::hired_spawns(world, castle_id))
        .collect()
}

/// Port of `Siege.updatePlayerSiegeStateFlags(clear)`: stamp (or wipe) the
/// per-member siege side on every **online** member of every registered clan,
/// then re-push their appearance so nearby clients recolour them.
///
/// The side is a *clan* property projected onto its members, and it is
/// deliberately **not** "is standing in the siege zone": a registered attacker
/// carries state 1 wherever they are, which is what makes two attacker clans
/// unable to fight each other anywhere on the map for the duration.
pub(crate) fn update_player_siege_state_flags(world: &mut World, castle_id: i32, clear: bool) {
    let Some(siege) = world.sieges.get(&castle_id) else {
        return;
    };
    // (clan_id, side) for every clan with a side — owner/defender = 2,
    // attacker = 1. Pending defenders have no side, as in Java.
    let sides: Vec<(i32, u8)> = siege
        .clans
        .iter()
        .map(|c| (c.clan_id, siege.side_of(c.clan_id)))
        .filter(|&(_, side)| side != 0)
        .collect();
    let mut touched = Vec::new();
    for (clan_id, side) in sides {
        for member in super::clans::online_members(world, clan_id) {
            if let Some(p) = world.objects.get_component_mut::<Player>(&member) {
                p.siege_state = if clear { 0 } else { side };
                p.siege_side = if clear { 0 } else { castle_id };
            }
            touched.push(member);
        }
    }
    // `member.updateUserInfo()` + the `RelationChanged` sweep: the port's
    // `broadcast_user_info` carries both (UserInfo to self, CharInfo to the
    // neighbours), and the relation refresh rides the same path.
    for member in touched {
        super::character::player_info::broadcast_user_info(world, member);
        pvp::broadcast_siege_relation(world, member);
    }
}

/// CT_0 `EnterWorld`: a member of a clan registered for a siege that is under
/// way takes that clan's side.
pub(crate) fn on_enter_world(world: &mut World, player_oid: i32) {
    let clan_id = super::clans::clan_of_or_zero(world, player_oid);
    let Some((castle_id, side)) = world
        .sieges
        .values()
        .filter(|s| s.in_progress)
        .map(|s| (s.castle_id, s.side_of(clan_id)))
        .find(|&(_, side)| side != 0)
    else {
        return;
    };
    if let Some(player) = world.objects.get_component_mut::<Player>(&player_oid) {
        player.siege_state = side;
        player.siege_side = castle_id;
    }
}

/// `Siege.endSiege` — announce the finish, declare the winner (or a draw), and
/// clear the battlefield.
/// `Castle.updateClansReputation` — the siege's reputation settlement, run
/// once as the siege closes.
///
/// Three outcomes, and the middle one is the easy one to get wrong: the captor
/// gains `TakeCastlePoints` **capped by what the former owner actually had**
/// (Java's `min(TAKE_CASTLE_POINTS, maxreward)`, where `maxreward` is the
/// former owner's score *before* it is docked), so taking a castle off a
/// bankrupt clan pays nothing. A castle with no former owner pays the full
/// amount uncapped, and a successful defence pays `CastleDefendedPoints`.
fn update_clans_reputation(world: &mut World, former_owner: i32, new_owner: Option<i32>) {
    let f = &world.cfg.feature;
    let (take, defended, loose) = (
        f.take_castle_points,
        f.castle_defended_points,
        f.loose_castle_points,
    );
    if former_owner == 0 {
        // `_formerOwner == null` — an unowned castle taken: the captor gets the
        // full amount with no cap.
        if let Some(new) = new_owner {
            crate::game_loop::clans::add_clan_reputation(world, new, take);
        }
        return;
    }
    match new_owner {
        Some(new) if new != former_owner => {
            let max_reward = world
                .clans
                .get(&former_owner)
                .map_or(0, |c| c.reputation_score)
                .max(0);
            crate::game_loop::clans::add_clan_reputation(world, former_owner, -loose);
            crate::game_loop::clans::add_clan_reputation(world, new, take.min(max_reward));
        }
        // Held it, or nobody took it: Java's `else` branch is "the owner is the
        // former owner", which covers the draw too.
        _ => {
            crate::game_loop::clans::add_clan_reputation(world, former_owner, defended);
        }
    }
}

pub(crate) fn end_siege(world: &mut World, castle_id: i32) {
    let first_owner = match world.sieges.get_mut(&castle_id) {
        Some(siege) if siege.in_progress => {
            siege.in_progress = false;
            siege.first_owner_clan_id
        }
        _ => return, // unknown castle or not in progress
    };
    resume::forget_running_siege(world, castle_id);

    // Java `updatePlayerSiegeStateFlags(true)`: the siege is over, so clear the
    // side off every registered clan's members (and the in-siege crown/icon
    // from everyone on the now-inactive field). Runs **before** the ownership
    // bookkeeping below, while the roster still names the clans that fought.
    update_player_siege_state_flags(world, castle_id, true);
    // `endSiege` then walks both rosters calling `checkItemRestriction()` on
    // every online member: the siege that let a `<cond SiegeZone>` item be
    // worn has just stopped being one.
    for member in registered_online_members(world, castle_id) {
        crate::game_loop::items::check_item_restriction(world, member);
    }
    super::space::zones::refresh_siege_zone_for_all(world);
    // `_castle.setFirstMidVictory(false)`.
    if let Some(c) = world.castle_mut(castle_id) {
        c.first_mid_victory = false;
    }

    broadcast_sm(world, sm_ids::THE_SIEGE_OF_S1_HAS_FINISHED, castle_id);
    world.broadcast_to_all_online(&server_packets::play_sound("systemmsg_eu.18"));

    // The winner is whoever owns the castle at the end (an attacker only owns it
    // if they captured it mid-siege via `capture`).
    match world
        .clans
        .values()
        .find(|c| c.castle_id == castle_id)
        .map(|c| (c.id, c.name.clone()))
    {
        Some((owner_id, owner_name)) => {
            // "Clan <owner> is victorious over <castle>'s castle siege!"
            let pkt = server_packets::system_message_with(
                sm_ids::CLAN_S1_IS_VICTORIOUS_OVER_S2_S_CASTLE_SIEGE,
                &[SmParam::Text(owner_name), SmParam::CastleName(castle_id)],
            );
            world.broadcast_to_all_online(&pkt);
            // Java: owner unchanged (`clan.getId() == _firstOwnerClanId`) → the
            // defenders held → blood-alliance reward; owner changed → an attacker
            // captured it → the castle's mercenary ticket count is cleared.
            if owner_id == first_owner {
                increase_blood_alliance(world, owner_id);
            } else {
                reset_castle_ticket_count(world, castle_id);
                record_castle_taken_for_nobles(world, owner_id, castle_id);
            }
            update_clans_reputation(world, first_owner, Some(owner_id));
        }
        None => {
            broadcast_sm(
                world,
                sm_ids::THE_SIEGE_OF_S1_HAS_ENDED_IN_A_DRAW,
                castle_id,
            );
            update_clans_reputation(world, first_owner, None);
        }
    }

    // `teleportPlayer(NotOwner, TOWN)` — clear the battlefield at the end too.
    teleport_non_owners(world, castle_id);
    // `_castle.spawnDoor()` — restore the gates to full HP + closed.
    spawn_castle_doors(world, castle_id, false);
    // Despawn the guards, the towers and the headquarters.
    despawn_siege_npcs(world, castle_id);
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.flags.clear();
    }
    clear_siege_rosters(world, castle_id);
    prepare_next_siege(world, castle_id);
    crate::game_loop::quests::notify_castle_siege_finish(world, castle_id);
}

/// The clan id owning `castle_id` (0 = NPC/none).
fn owner_clan_id(world: &World, castle_id: i32) -> i32 {
    owner_clan_id_opt(world, castle_id).unwrap_or(0)
}

/// Whether the player leads the clan that owns the castle.
pub(crate) fn is_castle_lord(world: &World, player: i32, castle_id: i32) -> bool {
    let led_clan = crate::game_loop::clans::led_clan_id(world, player);
    led_clan.is_some() && led_clan == owner_clan_id_opt(world, castle_id)
}

pub(crate) fn owner_clan_id_opt(world: &World, castle_id: i32) -> Option<i32> {
    world
        .clans
        .values()
        .find(|c| c.castle_id == castle_id)
        .map(|c| c.id)
}

/// Broadcast `SystemMessage(id, castleName = castle_id)` to every online player.
fn broadcast_sm(world: &World, message_id: i16, castle_id: i32) {
    let pkt = server_packets::system_message_with(message_id, &[SmParam::CastleName(castle_id)]);
    world.broadcast_to_all_online(&pkt);
}

/// Every online member of every clan registered on `castle_id`'s siege — the
/// attacker and defender loops `Siege.endSiege` runs back to back.
fn registered_online_members(world: &World, castle_id: i32) -> Vec<i32> {
    let Some(siege) = world.sieges.get(&castle_id) else {
        return Vec::new();
    };
    let clan_ids: Vec<i32> = siege.clans.iter().map(|c| c.clan_id).collect();
    clan_ids
        .into_iter()
        .flat_map(|clan_id| super::clans::online_members(world, clan_id))
        .collect()
}
