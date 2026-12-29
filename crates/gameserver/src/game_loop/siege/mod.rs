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
//! What is still deferred is marked at its own site.

mod battlefield;
mod capture;
mod countdown;
mod doors;
mod mercenaries;
// Unlike the tick drivers in `game_loop/mod.rs`, this re-export is load-bearing:
// `game_loop::tests` is a **sibling** of `siege`, not a descendant, so it cannot
// name `siege::mercenaries` while that module is private. Deleting this line
// does not compile.
pub(crate) use countdown::handle_time_left;
pub(crate) use mercenaries::cancel_posting as cancel_mercenary_posting;
#[cfg(test)]
pub(crate) use mercenaries::clear_castle as clear_castle_mercenaries;
pub(crate) use mercenaries::handle_confirm as handle_mercenary_confirm;
pub(crate) use mercenaries::is_posted_ticket;
pub(crate) use mercenaries::restore_postings as restore_mercenary_postings;
pub(crate) use mercenaries::use_ticket as use_mercenary_ticket;
mod packets;
mod registration;
mod resume;
pub(crate) use registration::SIEGE_CLAN_MIN_LEVEL;
pub(crate) use resume::{
    handle_scheduled_siege_save, keep_interrupted_sieges, resume_interrupted_sieges,
};
mod schedule;
mod traps;
pub(crate) mod treasury;

use crate::db::DbCommand;
use crate::game_loop::combat::pvp;
use crate::game_loop::time::MILLIS_PER_MINUTE;
use crate::model::Player;
use crate::model::siege::{SiegeClanType, SiegeSide, SiegeSpawn};
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;
pub(crate) use battlefield::{
    active_siege_castle_at, active_siege_field_at, active_siege_guard_field, attackable_siege_flag,
    attackable_siege_guard, attackable_siege_tower, headquarters_field, headquarters_of_clan,
    is_harmless_to_headquarters, is_siege_defender, killed_siege_flag, killed_siege_tower,
    place_siege_flag, warn_of_attack_on_headquarters,
};
use battlefield::{is_defending_clan, spawn_siege_npcs};
#[cfg(test)]
pub(crate) use capture::BLOOD_ALLIANCE_REWARD;
#[cfg(test)]
pub(crate) use capture::spawn_towers_for_test;
use capture::{
    BanishedAttackers, banish_non_defenders, increase_blood_alliance,
    record_castle_taken_for_nobles,
};
pub(crate) use capture::{
    capture, leave_castle_without_owner, move_off_battlefield_at_login, on_clan_destroyed,
    point_near_flag, random_village_point, set_show_npc_crest,
};
use doors::{
    FULL_HP_PERCENT, close_castle_doors, despawn_siege_npcs, repair_castle_doors,
    return_castle_doors_to_normal,
};
pub(crate) use doors::{
    announce_engraving_started, attackable_door, can_damage_door, damage_door, engrave,
    oust_all_players,
};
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
    remove_registration, sieges_overlap,
};
#[cfg(test)]
pub(crate) use schedule::run_auto_task;
pub(crate) use schedule::siege_start_millis;
use schedule::{arm_siege_timer, prepare_next_siege};
pub(crate) use schedule::{
    handle_scheduled_siege_end, handle_scheduled_siege_start, next_siege_millis,
    schedule_all_at_boot,
};
pub(crate) use traps::is_trap_on;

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
        let points = world.cfg.feature.castle_defended_points;
        super::clans::add_clan_reputation(world, owner, points);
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

/// While Dusk holds the Seal of Strife, only the owner and its alliance defend a castle.
fn cancel_defenders_by_seal_of_strife(world: &mut World, castle_id: i32) {
    use crate::game_loop::seven_signs::castles::strife_owner;
    use crate::model::seven_signs::Cabal;

    if !world.seven_signs.is_seal_validation() || strife_owner(world) != Cabal::Dusk {
        return;
    }
    let ally_of_clan = |world: &World, clan_id| world.clans.get(&clan_id).map_or(0, |c| c.ally_id);
    let owners_ally = ally_of_clan(world, owner_clan_id(world, castle_id));
    let canceled: Vec<i32> = world
        .sieges
        .get(&castle_id)
        .into_iter()
        .flat_map(|siege| &siege.clans)
        .filter(|c| c.kind == SiegeClanType::Defender)
        .map(|c| c.clan_id)
        .filter(|clan_id| owners_ally == 0 || ally_of_clan(world, *clan_id) != owners_ally)
        .collect();
    let message = server_packets::system_message_with(
        sm_ids::THE_INFLUENCE_OF_THE_SEAL_OF_STRIFE_HAS_CAUSED_ALL_DEFENSIVE_REGISTRATIONS_TO_BE_CANCELED_EXCEPT_FOR_AN_ALLIANCE_WITH_A_CASTLE_OWNING_CLAN,
        &[],
    );
    for clan_id in canceled {
        remove_registration(world, castle_id, clan_id);
        super::clans::broadcast_to_clan(world, clan_id, &message);
    }
}

/// The new lord cannot attack another castle any more.
fn leave_other_sieges(world: &mut World, won_castle_id: i32, clan_id: i32) {
    let attacked_castle_ids: Vec<i32> = world
        .sieges
        .values()
        .filter(|siege| siege.castle_id != won_castle_id && siege.is_attacker(clan_id))
        .map(|siege| siege.castle_id)
        .collect();
    for castle_id in attacked_castle_ids {
        remove_registration(world, castle_id, clan_id);
    }
}

fn begin_battle(world: &mut World, castle_id: i32) {
    cancel_defenders_by_seal_of_strife(world, castle_id);
    // The castle owner at start — `endSiege` compares against it (Java
    // `_firstOwnerClanId = _castle.getOwnerId()`).
    let first_owner = owner_clan_id(world, castle_id);
    let Some(siege) = world.sieges.get_mut(&castle_id) else {
        return;
    };
    siege.in_progress = true;
    siege.last_capture_tick = None;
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
    announce(
        world,
        castle_id,
        SiegeSide::Attackers,
        sm_ids::THE_TEMPORARY_ALLIANCE_OF_THE_CASTLE_ATTACKER_TEAM_IS_IN_EFFECT_IT_WILL_BE_DISSOLVED_WHEN_THE_CASTLE_LORD_IS_REPLACED,
        &[],
    );

    // Auto-end after the siege length (Java `ScheduleEndSiegeTask`).
    arm_battle_end(world, castle_id, SIEGE_LENGTH_MS);

    banish_non_defenders(world, castle_id, BanishedAttackers::ToVillage);

    repair_castle_doors(world, castle_id, FULL_HP_PERCENT);
    close_castle_doors(world, castle_id);
    mercenaries::use_up_tickets(world, castle_id);
    let spawns = battlefield_spawns(world, castle_id);
    spawn_siege_npcs(world, castle_id, &spawns);
    traps::turn_on_traps(world, castle_id);

    // `updatePlayerSiegeStateFlags(false)` — every online member of a
    // registered clan learns which side they are on.
    update_player_siege_state_flags(world, castle_id, false);

    // `Castle.getZone().setActive` is modelled by the in-progress flag the
    // siege-zone PvP check reads.
    crate::game_loop::quests::notify_castle_siege_start(world, castle_id);

    resume::save_running_siege(world, castle_id);
    mercenaries::forget_used_tickets(world, castle_id);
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
    countdown::arm_next_announcement(world, castle_id);
}

/// The towers, the garrison and the owner's mercenaries.
fn battlefield_spawns(world: &World, castle_id: i32) -> Vec<SiegeSpawn> {
    tower_spawns(world, castle_id)
        .into_iter()
        .chain(garrison_of(world, castle_id).iter().copied())
        .chain(
            world
                .sieges
                .get(&castle_id)
                .into_iter()
                .flat_map(|s| s.mercenaries.iter().copied()),
        )
        .collect()
}

fn garrison_of(world: &World, castle_id: i32) -> &[SiegeSpawn] {
    let Some(garrison) = world.data.garrisons.get(&castle_id) else {
        return &[];
    };
    if owner_clan_id_opt(world, castle_id).is_some() {
        &garrison.with_owner
    } else {
        &garrison.without_owner
    }
}

/// Once the castle has been captured, its flame towers do not come back.
fn tower_spawns(world: &World, castle_id: i32) -> Vec<SiegeSpawn> {
    let captured = world.castle(castle_id).is_some_and(|c| c.first_mid_victory);
    let flame_towers = world.data.flame_towers.get(&castle_id);
    let is_flame_tower = |spawn: &SiegeSpawn| {
        flame_towers
            .into_iter()
            .flatten()
            .any(|tower| tower.spawn == *spawn)
    };
    world
        .data
        .siege_towers
        .get(&castle_id)
        .into_iter()
        .flatten()
        .copied()
        .filter(|spawn| !(captured && is_flame_tower(spawn)))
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

/// What the siege costs or earns the clans in reputation, once it is over.
fn update_clans_reputation(world: &mut World, castle_id: i32, former_owner: i32) {
    let feature = &world.cfg.feature;
    let captured_points = feature.take_castle_points;
    let defended_points = feature.castle_defended_points;
    let lost_points = feature.loose_castle_points;
    let owner = owner_clan_id(world, castle_id);
    if owner != 0 && owner == former_owner {
        reward_siege_winner(world, owner, defended_points);
        return;
    }
    if has_siege_reputation(world, former_owner) {
        super::clans::add_clan_reputation(world, former_owner, -lost_points);
        send_points_to_clan(
            world,
            former_owner,
            sm_ids::SINCE_YOUR_CLAN_WAS_DEFEATED_IN_A_SIEGE_S1_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_CLAN_S_REPUTATION_SCORE_AND_GIVEN_TO_THE_OPPOSING_CLAN,
            lost_points,
        );
    }
    reward_siege_winner(world, owner, captured_points);
}

fn reward_siege_winner(world: &mut World, clan_id: i32, points: i32) {
    if !has_siege_reputation(world, clan_id) {
        return;
    }
    super::clans::add_clan_reputation(world, clan_id, points);
    send_points_to_clan(
        world,
        clan_id,
        sm_ids::SINCE_YOUR_CLAN_EMERGED_VICTORIOUS_FROM_THE_SIEGE_S1_POINTS_HAVE_BEEN_ADDED_TO_YOUR_CLAN_S_REPUTATION_SCORE,
        points,
    );
}

fn has_siege_reputation(world: &World, clan_id: i32) -> bool {
    const MIN_CLAN_LEVEL: i32 = 5;
    world
        .clans
        .get(&clan_id)
        .is_some_and(|clan| clan.level >= MIN_CLAN_LEVEL)
}

fn send_points_to_clan(world: &World, clan_id: i32, message_id: i16, points: i32) {
    let message = server_packets::system_message_with(message_id, &[SmParam::Int(points)]);
    super::clans::broadcast_to_clan(world, clan_id, &message);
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
    traps::turn_off_all_traps(world, castle_id);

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
    let was_captured = world
        .castle_mut(castle_id)
        .is_some_and(|c| std::mem::take(&mut c.first_mid_victory));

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
            if owner_id == first_owner {
                increase_blood_alliance(world, owner_id);
            } else {
                leave_other_sieges(world, castle_id, owner_id);
            }
            if was_captured {
                record_castle_taken_for_nobles(world, castle_id);
            }
        }
        None => {
            broadcast_sm(
                world,
                sm_ids::THE_SIEGE_OF_S1_HAS_ENDED_IN_A_DRAW,
                castle_id,
            );
        }
    }

    update_clans_reputation(world, castle_id, first_owner);
    banish_non_defenders(world, castle_id, BanishedAttackers::ToVillage);
    treasury::remove_upgrades(world, castle_id);
    repair_castle_doors(world, castle_id, FULL_HP_PERCENT);
    return_castle_doors_to_normal(world, castle_id);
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

/// Tells the online members of one side, or of both.
fn announce(world: &World, castle_id: i32, side: SiegeSide, message_id: i16, params: &[SmParam]) {
    let Some(siege) = world.sieges.get(&castle_id) else {
        return;
    };
    for clan in siege.clans.iter().filter(|c| side.includes(c.kind)) {
        for member in super::clans::online_members(world, clan.clan_id) {
            super::helpers::send_sm_to_player(world, member, message_id, params);
        }
    }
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
