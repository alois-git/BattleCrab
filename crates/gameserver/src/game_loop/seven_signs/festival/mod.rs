//! The Festival of Darkness (CT_0 `SevenSignsFestival`, `FestivalMonster`
//! and the festival checks of `Player`, `Party` and `Formulas`).
//!
//! During the competition a cycle starts every `AltFestivalCycleLength`.
//! Parties of one side sign up with a guide by paying seal stones, are
//! teleported into their arena, and their leader collects a blood offering
//! for every monster the party kills. After the festival the leader turns the
//! offerings in; the best score of a level range gives its side festival
//! points.

pub(crate) mod guide;
pub(crate) mod rooms;
mod spawns;

use std::collections::BTreeMap;

use models::entity;
use tracing::info;

use crate::db::DbCommand;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers;
use crate::game_loop::npc;
use crate::model::Player;
use crate::model::components::space::Position;
use crate::model::festival::{
    Arena, ArenaMonster, FESTIVAL_COUNT, FestivalRecord, FestivalStep, LEVEL_SCORES, OFFERING_ID,
    Participants, record_index,
};
use crate::model::seven_signs::Cabal;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

const ARENA_OFFSET: i32 = 230;
const DEFAULT_RESPAWN_SECONDS: u64 = 60;
const DAWN_CHAT_GUIDE: i32 = 31127;
const DUSK_CHAT_GUIDE: i32 = 31137;
const WITCH_ARRIVAL_SKILLS: [i32; 2] = [2003, 2133];
const MS_PER_MINUTE: i64 = 60_000;

const REGISTER_NOW: &str = "The main event will start in 2 minutes. Please register now.";
const STARTING: &str = "The main event is now starting.";
const CHESTS_SPAWNED: &str = "The chests have spawned! Be quick, the festival will end soon.";
const MOVING_OUT: &str = "That will do! I'll move you to the outside soon.";
const REMOVED: &str = "You have been removed from the festival arena.";
const ENDED: &str = "The festival has ended. Your party leader must now register your score before the next festival takes place.";

/// Java `FESTIVAL_SIGNUP_TIME`: the part of a cycle before a festival starts.
fn sign_up_ms(world: &World) -> i64 {
    let feature = &world.cfg.feature;
    feature.festival_cycle_length_ms - feature.festival_length_ms - MS_PER_MINUTE
}

/// Java `getMaxLevelForFestival`.
pub(crate) fn max_level(world: &World, festival_id: usize) -> i32 {
    match festival_id {
        0 => 31,
        1 => 42,
        2 => 53,
        3 => 64,
        _ => i32::from(world.data.experience.max_level) - 1,
    }
}

// --- records and saving ------------------------------------------------------

/// Java `restoreFestivalData`'s record half; the cycle and bonuses come with
/// the Seven Signs status row.
pub(crate) fn apply_loaded(world: &mut World, rows: Vec<entity::seven_signs_festival::Model>) {
    let state = &mut world.festival;
    for row in rows {
        let cabal = Cabal::from_short_name(&row.cabal);
        let festival_id = usize::try_from(row.festival_id).unwrap_or(0);
        let record = FestivalRecord {
            festival_id,
            cabal,
            cycle: row.cycle,
            date_ms: row.date,
            score: i64::from(row.score),
            members: row.members,
        };
        state
            .records
            .entry(row.cycle)
            .or_default()
            .insert(record_index(cabal, festival_id), record);
    }
    state.signs_cycle = world.seven_signs.current_cycle;
    // CT_0 builds a cycle's blank records only when a new cycle starts, so on
    // a database that has never seen one, no score could be recorded and no
    // bonus paid until then. The blank records are made here instead.
    if !state.records.contains_key(&state.signs_cycle) {
        let blank = blank_records(state.signs_cycle);
        state.records.insert(state.signs_cycle, blank);
    }
}

fn blank_records(cycle: i32) -> BTreeMap<usize, FestivalRecord> {
    (0..FESTIVAL_COUNT * 2)
        .map(|index| {
            let (cabal, festival_id) = if index >= FESTIVAL_COUNT {
                (Cabal::Dawn, index - FESTIVAL_COUNT)
            } else {
                (Cabal::Dusk, index)
            };
            let record = FestivalRecord {
                festival_id,
                cabal,
                cycle,
                ..FestivalRecord::default()
            };
            (index, record)
        })
        .collect()
}

/// Java `saveFestivalData`: every record of every cycle, then the status row
/// when `update_status`.
pub(crate) fn save(world: &mut World, update_status: bool) {
    let rows = world
        .festival
        .records
        .values()
        .flat_map(|cycle| cycle.values())
        .map(|r| entity::seven_signs_festival::Model {
            festival_id: r.festival_id as i32,
            cabal: r.cabal.short_name().to_string(),
            cycle: r.cycle,
            date: r.date_ms,
            score: r.score as i32,
            members: r.members.clone(),
        })
        .collect();
    let _ = world.db.send(DbCommand::SaveSevenSignsFestival { rows });
    if update_status {
        super::save_status(world);
    }
}

/// Java `resetFestivalData`, at the start of a Seven Signs cycle.
pub(crate) fn reset(world: &mut World, update_status: bool) {
    world.seven_signs.festival_cycle = 0;
    world.seven_signs.festival_accumulated_bonus = [0; FESTIVAL_COUNT];
    let state = &mut world.festival;
    state.signs_cycle = world.seven_signs.current_cycle;
    state.dawn_participants.clear();
    state.dawn_previous.clear();
    state.dawn_final_scores.clear();
    state.dusk_participants.clear();
    state.dusk_previous.clear();
    state.dusk_final_scores.clear();
    let blank = blank_records(state.signs_cycle);
    state.records.insert(state.signs_cycle, blank);
    save(world, update_status);
    for player in super::online_players(world) {
        let count = inventory::count_of(world, player, OFFERING_ID);
        if count > 0 {
            take_silently(world, player, OFFERING_ID, count);
        }
    }
    info!("SevenSignsFestival: Reinitialized engine for next competition period.");
}

/// Java `rewardHighestRanked`: the clans of each level range's best party
/// ever gain reputation.
pub(crate) fn reward_highest_ranked(world: &mut World) {
    for festival_id in 0..FESTIVAL_COUNT {
        let Some(record) = world.festival.overall_highest_record(festival_id) else {
            continue;
        };
        let members: Vec<String> = record.members.split(',').map(str::to_string).collect();
        for member in members {
            reward_member_clan(world, &member);
        }
    }
}

fn reward_member_clan(world: &mut World, member: &str) {
    let online_clan = crate::game_loop::party::find_player_by_name(world, member)
        .and_then(|(_, oid)| world.objects.get_component::<Player>(&oid))
        .map(|p| p.clan_id);
    let clan_id = match online_clan {
        Some(clan_id) => clan_id,
        None => world
            .clans
            .values()
            .find(|c| c.members.iter().any(|m| m.name == member))
            .map_or(0, |c| c.id),
    };
    if clan_id == 0 || !world.clans.contains_key(&clan_id) {
        return;
    }
    let points = world.cfg.feature.festival_win_reputation;
    crate::game_loop::clans::add_clan_reputation(world, clan_id, points);
    let message = server_packets::system_message_with(
        sm_ids::CLAN_MEMBER_S1_WAS_AN_ACTIVE_MEMBER_OF_THE_HIGHEST_RANKED_PARTY_IN_THE_FESTIVAL_OF_DARKNESS_S2_POINTS_HAVE_BEEN_ADDED_TO_YOUR_CLAN_S_REPUTATION_SCORE,
        &[SmParam::Text(member.to_string()), SmParam::Int(points)],
    );
    crate::game_loop::clans::broadcast_to_clan(world, clan_id, &message);
}

/// Java `setFinalScore`: record a party's offerings. Returns whether it is
/// the best score of its side this cycle.
pub(crate) fn set_final_score(
    world: &mut World,
    cabal: Cabal,
    festival_id: usize,
    offering_score: i64,
) -> bool {
    let state = &mut world.festival;
    let dawn_high = state.highest_record(Cabal::Dawn, festival_id).score;
    let dusk_high = state.highest_record(Cabal::Dusk, festival_id).score;
    let (own_high, other_high) = if cabal == Cabal::Dawn {
        state.dawn_final_scores.insert(festival_id, offering_score);
        (dawn_high, dusk_high)
    } else {
        state.dusk_final_scores.insert(festival_id, offering_score);
        (dusk_high, dawn_high)
    };
    if offering_score <= own_high {
        return false;
    }
    let names: Vec<String> = state
        .previous(cabal)
        .get(&festival_id)
        .cloned()
        .flatten()
        .unwrap_or_default()
        .into_iter()
        .collect::<Vec<i32>>()
        .into_iter()
        .map(|id| crate::game_loop::social::char_names::char_name_by_id(world, id))
        .collect();
    let now = world.now_millis();
    let cycle = world.festival.signs_cycle;
    if let Some(record) = world
        .festival
        .records
        .get_mut(&cycle)
        .and_then(|c| c.get_mut(&record_index(cabal, festival_id)))
    {
        record.date_ms = now;
        record.score = offering_score;
        record.members = names.join(",");
    }
    // The points go to the side that takes the lead; a side already leading
    // has them.
    if own_high <= other_high && offering_score > other_high {
        add_festival_score(world, cabal, LEVEL_SCORES[festival_id]);
    }
    save(world, true);
    true
}

/// Java `SevenSigns.addFestivalScore`: the points move from the other side,
/// which keeps them when it has fewer.
fn add_festival_score(world: &mut World, cabal: Cabal, amount: i32) {
    let state = &mut world.seven_signs;
    let (gainer, loser) = if cabal == Cabal::Dusk {
        (
            &mut state.dusk_festival_score,
            &mut state.dawn_festival_score,
        )
    } else {
        (
            &mut state.dawn_festival_score,
            &mut state.dusk_festival_score,
        )
    };
    *gainer += amount;
    if *loser >= amount {
        *loser -= amount;
    }
}

/// Java `addAccumulatedBonus`: the stones paid to enter, in Ancient Adena.
pub(crate) fn add_accumulated_bonus(
    world: &mut World,
    festival_id: usize,
    stone_id: i32,
    stones: i64,
) {
    let each = stone_points(stone_id);
    let bonus = &mut world.seven_signs.festival_accumulated_bonus[festival_id];
    *bonus += (stones * each) as i32;
}

/// Java `distribAccumulatedBonus`: a winner's share of the bonus of the
/// level range whose record names them. CT_0 matches the name anywhere in the
/// list, so a name inside another counts.
pub(crate) fn take_accumulated_bonus(world: &mut World, player: i32) -> i32 {
    let player_cabal = world.seven_signs.player_cabal(player);
    if player_cabal != world.seven_signs.leading_cabal() {
        return 0;
    }
    let name = crate::game_loop::social::char_names::char_name_by_id(world, player);
    let Some(cycle) = world.festival.records.get(&world.festival.signs_cycle) else {
        return 0;
    };
    let Some(record) = cycle.values().find(|r| r.members.contains(&name)) else {
        return 0;
    };
    let festival_id = record.festival_id;
    let party_size = record.members.split(',').count() as i32;
    let bonus = &mut world.seven_signs.festival_accumulated_bonus[festival_id];
    let share = *bonus / party_size;
    *bonus -= share;
    share
}

// --- participants --------------------------------------------------------------

/// Java `isParticipant`.
pub(crate) fn is_participant(world: &World, player: i32) -> bool {
    if world.seven_signs.is_seal_validation() || !world.festival.manager_started {
        return false;
    }
    let state = &world.festival;
    state
        .dawn_participants
        .values()
        .chain(state.dusk_participants.values())
        .flatten()
        .any(|members| members.contains(&player))
}

/// Java `getFestivalForPlayer`. CT_0 steps the level range twice a round and
/// looks up Dusk one range ahead, so it finds Dawn parties of ranges 0, 2 and
/// 4 and Dusk parties of ranges 1 and 3 only.
pub(crate) fn festival_of(world: &World, player: i32) -> Option<(Cabal, usize)> {
    let state = &world.festival;
    let mut festival_id = 0;
    while festival_id < FESTIVAL_COUNT {
        let holds = |participants: &Participants, id: usize| {
            participants
                .get(&id)
                .and_then(Option::as_ref)
                .is_some_and(|members| members.contains(&player))
        };
        if holds(&state.dawn_participants, festival_id) {
            return Some((Cabal::Dawn, festival_id));
        }
        festival_id += 1;
        if holds(&state.dusk_participants, festival_id) {
            return Some((Cabal::Dusk, festival_id));
        }
        festival_id += 1;
    }
    None
}

/// Java `setParticipants`: the party's members, or `None` to strike the
/// level range off while keeping its key.
pub(crate) fn set_participants(
    world: &mut World,
    cabal: Cabal,
    festival_id: usize,
    party: Option<Vec<i32>>,
) {
    world
        .festival
        .participants_mut(cabal)
        .insert(festival_id, party);
}

/// Java `updateParticipants`: a participant left the party (`party` holds
/// the members still in it) or the leader called the party out (`None`).
pub(crate) fn update_participants(world: &mut World, player: i32, party: Option<Vec<i32>>) {
    if !is_participant(world, player) {
        return;
    }
    let Some((cabal, festival_id)) = festival_of(world, player) else {
        return;
    };
    if world.festival.initialized {
        let key = arena_key(cabal, festival_id);
        if party.is_none() {
            let members = world
                .festival
                .participants(cabal)
                .get(&festival_id)
                .cloned()
                .flatten()
                .unwrap_or_default();
            for member in members {
                if world.objects.get_component::<Player>(&member).is_some() {
                    relocate_player(world, key, member, true);
                }
            }
        } else {
            relocate_player(world, key, player, true);
        }
    }
    let too_few = party
        .as_ref()
        .is_some_and(|members| (members.len() as i32) < world.cfg.feature.festival_min_players);
    set_participants(world, cabal, festival_id, party);
    if too_few {
        update_participants(world, player, None);
        if let Some(party_id) = crate::game_loop::party::command_channel::party_id_of(world, player)
        {
            crate::game_loop::party::remove_party_member(
                world,
                party_id,
                player,
                crate::game_loop::party::LeaveType::Expelled,
            );
        }
    }
}

/// Java `Party.removePartyMember`'s festival line: `remaining` are the
/// members left in the party.
pub(crate) fn on_left_party(world: &mut World, player: i32, remaining: Vec<i32>) {
    if is_participant(world, player) {
        update_participants(world, player, Some(remaining));
    }
}

/// Java `Player.canLogout` and `RequestRestart`: a participant cannot leave
/// once sign-ups are closed; before, the party hears of it. Returns whether
/// the player may go.
pub(crate) fn may_leave_world(world: &World, player: i32, restarting: bool) -> bool {
    if !is_participant(world, player) {
        return true;
    }
    if world.festival.initialized {
        let refusal = if restarting {
            "You cannot restart while you are a participant in a festival."
        } else {
            "You cannot log out while you are a participant in a Festival."
        };
        helpers::send_message_to_player(world, player, refusal);
        return false;
    }
    let name = crate::game_loop::social::char_names::char_name_by_id(world, player);
    let notice = if restarting {
        format!("{name} has been removed from the upcoming festival.")
    } else {
        format!("{name} has been removed from the upcoming Festival.")
    };
    if let Some(members) = crate::game_loop::party::party_members(world, player) {
        let packet = server_packets::system_message_with(sm_ids::S1_2, &[SmParam::Text(notice)]);
        for member in members {
            helpers::send_to_player(world, member, packet.clone());
        }
    }
    true
}

/// Java `Formulas.calcFestivalRegenModifier`: regeneration falls with the
/// distance from the arena's centre, down to 35%.
pub(crate) fn regen_multiplier(world: &World, player: i32) -> f64 {
    if !world.festival.in_progress || !is_participant(world, player) {
        return 1.0;
    }
    let Some((cabal, festival_id)) = festival_of(world, player) else {
        return 1.0;
    };
    let center = if cabal == Cabal::Dawn {
        spawns::DAWN_PLAYER_SPAWNS[festival_id]
    } else {
        spawns::DUSK_PLAYER_SPAWNS[festival_id]
    };
    let Some(pos) = world.objects.get_component::<Position>(&player) else {
        return 1.0;
    };
    let dx = f64::from(pos.x - center[0]);
    let dy = f64::from(pos.y - center[1]);
    let distance = (dx * dx + dy * dy).sqrt();
    (1.0 - distance * 0.0005).max(0.35)
}

// --- the manager ----------------------------------------------------------------

/// Java `startFestivalManager`: the first run after `AltFestivalManagerStart`,
/// then one every cycle.
pub(crate) fn start_manager(world: &mut World) {
    let feature = &world.cfg.feature;
    let (start_ms, cycle_ms) = (
        feature.festival_manager_start_ms,
        feature.festival_cycle_length_ms,
    );
    let sign_up = sign_up_ms(world);
    let now = world.now_millis();
    world.seven_signs.festival_cycle += 1;
    let state = &mut world.festival;
    state.manager_started = true;
    state.manager_cancelled = false;
    state.manager_generation = state.manager_generation.wrapping_add(1);
    state.next_cycle_start_ms = now + cycle_ms;
    state.next_festival_start_ms = now + start_ms + sign_up;
    state.next_run_ms = now + start_ms;
    let generation = state.manager_generation;
    schedule_step(world, start_ms, FestivalStep::Run, generation);
    info!(
        "SevenSignsFestival: The first Festival of Darkness cycle begins in {} minute(s).",
        start_ms / MS_PER_MINUTE
    );
}

/// Java `getFestivalManagerSchedule().cancel(false)`: no further run starts;
/// a festival under way finishes.
pub(crate) fn cancel_manager(world: &mut World) {
    world.festival.manager_cancelled = true;
    world.festival.manager_generation = world.festival.manager_generation.wrapping_add(1);
}

/// Boot: CT_0's constructor starts the manager outside the seal validation.
pub(crate) fn start_at_boot(world: &mut World) {
    if world.seven_signs.is_seal_validation() {
        info!("SevenSignsFestival: Initialization bypassed due to Seal Validation in effect.");
        return;
    }
    start_manager(world);
}

fn schedule_step(world: &mut World, delay_ms: i64, step: FestivalStep, generation: u32) {
    let ticks = crate::scheduler::ms_to_ticks(delay_ms.max(0)).max(1);
    world.scheduler.schedule(
        world.tick + ticks,
        ScheduledTask::FestivalStep { step, generation },
    );
}

/// The run is over: the next one is due a cycle after the last was, unless
/// the manager was cancelled or replaced meanwhile.
fn finish_run(world: &mut World, generation: u32) {
    if world.festival.manager_cancelled || generation != world.festival.manager_generation {
        return;
    }
    let cycle_ms = world.cfg.feature.festival_cycle_length_ms;
    world.festival.next_run_ms += cycle_ms;
    let delay = world.festival.next_run_ms - world.now_millis();
    let generation = world.festival.manager_generation;
    schedule_step(world, delay, FestivalStep::Run, generation);
}

/// Java `getMinsToNextFestival`.
pub(crate) fn minutes_to_next_festival(world: &World) -> i64 {
    if world.seven_signs.is_seal_validation() {
        return -1;
    }
    (world.festival.next_festival_start_ms - world.now_millis()) / MS_PER_MINUTE + 1
}

/// Java `getMinsToNextCycle`.
pub(crate) fn minutes_to_next_cycle(world: &World) -> i64 {
    if world.seven_signs.is_seal_validation() {
        return -1;
    }
    (world.festival.next_cycle_start_ms - world.now_millis()) / MS_PER_MINUTE
}

/// One step of CT_0's `FestivalManager.run`.
pub(crate) fn handle_step(world: &mut World, step: FestivalStep, generation: u32) {
    let feature = world.cfg.feature.clone();
    match step {
        FestivalStep::Run => {
            if generation != world.festival.manager_generation {
                return;
            }
            let millis_to_period_change =
                world.seven_signs.next_period_change_ms - world.now_millis();
            if world.seven_signs.is_seal_validation()
                || millis_to_period_change < feature.festival_cycle_length_ms
            {
                finish_run(world, generation);
                return;
            }
            if minutes_to_next_festival(world) == 2 {
                shout_to_all(world, REGISTER_NOW);
            }
            schedule_step(
                world,
                sign_up_ms(world),
                FestivalStep::SignUpOver,
                generation,
            );
        }
        FestivalStep::SignUpOver => {
            world.festival.dawn_previous.clear();
            world.festival.dusk_previous.clear();
            let keys: Vec<i32> = world.festival.arenas.keys().copied().collect();
            for key in keys {
                unspawn_arena(world, key);
            }
            begin_unless_nobody(world, generation);
        }
        FestivalStep::NobodyWaitOver => {
            let keys: Vec<i32> = world.festival.arenas.keys().copied().collect();
            for key in keys {
                if world
                    .festival
                    .arenas
                    .get(&key)
                    .is_some_and(|a| !a.monsters.is_empty())
                {
                    unspawn_arena(world, key);
                }
            }
            begin_unless_nobody(world, generation);
        }
        FestivalStep::FirstSpawn => {
            world.festival.in_progress = true;
            for key in arena_keys(world) {
                spawn_monsters(world, key, DEFAULT_RESPAWN_SECONDS, SpawnKind::Primary);
                say_to_participants(world, key, STARTING);
            }
            let delay = feature.festival_first_swarm_ms - feature.festival_first_spawn_ms;
            schedule_step(world, delay, FestivalStep::FirstSwarm, generation);
        }
        FestivalStep::FirstSwarm => {
            for key in arena_keys(world) {
                move_monsters_to_center(world, key);
            }
            let delay = feature.festival_second_spawn_ms - feature.festival_first_swarm_ms;
            schedule_step(world, delay, FestivalStep::SecondSpawn, generation);
        }
        FestivalStep::SecondSpawn => {
            let minutes_left =
                (feature.festival_length_ms - feature.festival_second_spawn_ms) / MS_PER_MINUTE;
            let notice = if minutes_left == 2 {
                "The Festival of Darkness will end in two minutes.".to_string()
            } else {
                format!("The Festival of Darkness will end in {minutes_left} minute(s).")
            };
            for key in arena_keys(world) {
                spawn_monsters(world, key, DEFAULT_RESPAWN_SECONDS / 2, SpawnKind::Archers);
                say_to_participants(world, key, &notice);
            }
            let delay = feature.festival_second_swarm_ms - feature.festival_second_spawn_ms;
            schedule_step(world, delay, FestivalStep::SecondSwarm, generation);
        }
        FestivalStep::SecondSwarm => {
            for key in arena_keys(world) {
                move_monsters_to_center(world, key);
            }
            let delay = feature.festival_chest_spawn_ms - feature.festival_second_swarm_ms;
            schedule_step(world, delay, FestivalStep::ChestSpawn, generation);
        }
        FestivalStep::ChestSpawn => {
            for key in arena_keys(world) {
                spawn_monsters(world, key, DEFAULT_RESPAWN_SECONDS, SpawnKind::Chests);
                say_to_participants(world, key, CHESTS_SPAWNED);
            }
            let delay = feature.festival_length_ms - feature.festival_chest_spawn_ms;
            schedule_step(world, delay, FestivalStep::End, generation);
        }
        FestivalStep::End => {
            world.festival.in_progress = false;
            for key in arena_keys(world) {
                end_arena(world, key);
            }
            world.festival.dawn_participants.clear();
            world.festival.dusk_participants.clear();
            world.festival.initialized = false;
            shout_to_all(world, MOVING_OUT);
            finish_run(world, generation);
        }
    }
}

fn arena_keys(world: &World) -> Vec<i32> {
    world.festival.arenas.keys().copied().collect()
}

/// CT_0's "start only if participants signed up" loop: wait whole cycles
/// while nobody has, else open the arenas.
fn begin_unless_nobody(world: &mut World, generation: u32) {
    let feature = &world.cfg.feature;
    let wait_ms = feature.festival_cycle_length_ms - sign_up_ms(world);
    if world.festival.dawn_participants.is_empty() && world.festival.dusk_participants.is_empty() {
        let now = world.now_millis();
        world.festival.next_cycle_start_ms = now + feature.festival_cycle_length_ms;
        world.festival.next_festival_start_ms = now + wait_ms;
        schedule_step(world, wait_ms, FestivalStep::NobodyWaitOver, generation);
        return;
    }
    for festival_id in 0..FESTIVAL_COUNT {
        for cabal in [Cabal::Dusk, Cabal::Dawn] {
            let signed = world
                .festival
                .participants(cabal)
                .get(&festival_id)
                .is_some_and(Option::is_some);
            if signed {
                open_arena(world, cabal, festival_id);
            }
        }
    }
    world.festival.initialized = true;
    world.festival.next_festival_start_ms =
        world.now_millis() + world.cfg.feature.festival_cycle_length_ms;
    shout_to_all(world, STARTING);
    let first_spawn = world.cfg.feature.festival_first_spawn_ms;
    schedule_step(world, first_spawn, FestivalStep::FirstSpawn, generation);
}

/// Java `sendMessageToAll`: both chat guides shout.
fn shout_to_all(world: &World, text: &str) {
    let guide = |npc_id: i32| {
        world
            .npcs_by_id
            .get(&npc_id)
            .and_then(|oids| oids.last().copied())
    };
    let (Some(dawn), Some(dusk)) = (guide(DAWN_CHAT_GUIDE), guide(DUSK_CHAT_GUIDE)) else {
        return;
    };
    npc::say::npc_shout_text(world, dawn, text);
    npc::say::npc_shout_text(world, dusk, text);
}

// --- the arenas -----------------------------------------------------------------

fn arena_key(cabal: Cabal, festival_id: usize) -> i32 {
    let base = if cabal == Cabal::Dusk { 10 } else { 20 };
    base + festival_id as i32
}

/// Java `new DarknessFestival` and `festivalInit`: the party is teleported
/// in, loses its buffs and stray offerings, and the witch appears.
fn open_arena(world: &mut World, cabal: Cabal, festival_id: usize) {
    let (start, witch) = if cabal == Cabal::Dawn {
        (
            spawns::DAWN_PLAYER_SPAWNS[festival_id],
            spawns::DAWN_WITCH_SPAWNS[festival_id],
        )
    } else {
        (
            spawns::DUSK_PLAYER_SPAWNS[festival_id],
            spawns::DUSK_WITCH_SPAWNS[festival_id],
        )
    };
    let participants = world
        .festival
        .participants(cabal)
        .get(&festival_id)
        .cloned()
        .flatten()
        .unwrap_or_default();
    let key = arena_key(cabal, festival_id);
    let generation = world
        .festival
        .arenas
        .get(&key)
        .map_or(0, |a| a.generation.wrapping_add(1));
    let mut arena = Arena {
        cabal,
        festival_id,
        challenge_increased: false,
        start: (start[0], start[1], start[2]),
        witch_oid: None,
        monsters: Vec::new(),
        participants: Some(participants.clone()),
        original_locations: Default::default(),
        generation,
    };
    for participant in participants {
        let Some(pos) = world
            .objects
            .get_component::<Position>(&participant)
            .copied()
        else {
            continue;
        };
        arena
            .original_locations
            .insert(participant, (pos.x, pos.y, pos.z));
        let (dx, dy) = (world.roll(ARENA_OFFSET), world.roll(ARENA_OFFSET));
        let (x, y) = if world.roll(2) == 0 {
            (start[0] + dx, start[1] + dy)
        } else {
            (start[0] - dx, start[1] - dy)
        };
        crate::game_loop::combat::death::restart::teleport_player_scattered(
            world,
            participant,
            x,
            y,
            start[2],
        );
        strip_effects(world, participant);
        let offerings = inventory::count_of(world, participant, OFFERING_ID);
        if offerings > 0 {
            destroy_with_message(world, participant, OFFERING_ID, offerings);
        }
    }
    arena.witch_oid = npc::spawn_npc_at(world, witch[4], witch[0], witch[1], witch[2], witch[3]);
    world.festival.arenas.insert(key, arena);
    if let Some(witch_oid) = world.festival.arenas[&key].witch_oid {
        for skill_id in WITCH_ARRIVAL_SKILLS {
            broadcast_self_cast(world, witch_oid, skill_id);
        }
    }
    say_to_participants(world, key, REGISTER_NOW);
}

/// `stopAllEffectsExceptThoseThatLastThroughDeath`.
fn strip_effects(world: &mut World, player: i32) {
    crate::game_loop::skills::effects::expire_buffs_where(world, player, |world, buff| {
        !buff.passive
            && !world
                .data
                .skill_data
                .get(buff.skill_id, buff.skill_level)
                .is_some_and(|s| s.stay_after_death)
    });
}

/// `destroyItem(…, sendMessage = true)`.
fn destroy_with_message(world: &mut World, player: i32, item_id: i32, count: i64) {
    take_silently(world, player, item_id, count);
    let message = if count > 1 {
        server_packets::system_message_with(
            sm_ids::S2_S1_HAS_DISAPPEARED,
            &[SmParam::ItemName(item_id), SmParam::Long(count)],
        )
    } else {
        server_packets::system_message_with(
            sm_ids::S1_HAS_DISAPPEARED,
            &[SmParam::ItemName(item_id)],
        )
    };
    helpers::send_to_player(world, player, message);
}

fn broadcast_self_cast(world: &World, npc_oid: i32, skill_id: i32) {
    let Some(pos) = world.objects.get_component::<Position>(&npc_oid) else {
        return;
    };
    let caster = (npc_oid, pos.x, pos.y, pos.z);
    let packet = server_packets::magic_skill_use_raw(caster, caster, skill_id, 1, 1);
    let Some(region) = world
        .objects
        .get_component::<crate::model::components::space::RegionCell>(&npc_oid)
        .map(|r| r.0)
    else {
        return;
    };
    crate::game_loop::net::broadcast::broadcast_near_region(world, region, &packet);
}

/// Java `sendMessageToParticipants`: the witch speaks while the arena has a
/// party.
fn say_to_participants(world: &World, key: i32, text: &str) {
    let Some(arena) = world.festival.arenas.get(&key) else {
        return;
    };
    let has_party = arena.participants.as_ref().is_some_and(|p| !p.is_empty());
    if let (true, Some(witch)) = (has_party, arena.witch_oid) {
        npc::say::npc_say_text(world, witch, text);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpawnKind {
    Primary,
    /// The increased challenge: the primary spawns without the archers, at
    /// two offerings a kill.
    Challenge,
    /// The second wave on the free platforms.
    Archers,
    /// Five offerings a kill.
    Chests,
}

/// Java `isFestivalArcher`.
fn is_archer(npc_id: i32) -> bool {
    (18009..=18108).contains(&npc_id) && matches!(npc_id % 10, 4 | 9)
}

/// Java `spawnFestivalMonsters`.
fn spawn_monsters(world: &mut World, key: i32, respawn_seconds: u64, kind: SpawnKind) {
    let Some(arena) = world.festival.arenas.get(&key) else {
        return;
    };
    let (cabal, festival_id) = (arena.cabal, arena.festival_id);
    let dawn = cabal == Cabal::Dawn;
    let table = match kind {
        SpawnKind::Primary | SpawnKind::Challenge if dawn => {
            spawns::DAWN_PRIMARY_SPAWNS[festival_id]
        }
        SpawnKind::Primary | SpawnKind::Challenge => spawns::DUSK_PRIMARY_SPAWNS[festival_id],
        SpawnKind::Archers if dawn => spawns::DAWN_SECONDARY_SPAWNS[festival_id],
        SpawnKind::Archers => spawns::DUSK_SECONDARY_SPAWNS[festival_id],
        SpawnKind::Chests if dawn => spawns::DAWN_CHEST_SPAWNS[festival_id],
        SpawnKind::Chests => spawns::DUSK_CHEST_SPAWNS[festival_id],
    };
    let offering_bonus = match kind {
        SpawnKind::Challenge => 2,
        SpawnKind::Chests => 5,
        SpawnKind::Primary | SpawnKind::Archers => 1,
    };
    for spot in table {
        let [x, y, z, _, npc_id] = *spot;
        if kind == SpawnKind::Challenge && is_archer(npc_id) {
            continue;
        }
        let heading = world.roll(65536);
        let Some(oid) = npc::spawn_npc_at(world, npc_id, x, y, z, heading) else {
            continue;
        };
        let monster = ArenaMonster {
            npc_id,
            x,
            y,
            z,
            heading,
            respawn_ms: respawn_seconds * 1000,
            offering_bonus,
            oid: Some(oid),
        };
        let arena = world.festival.arenas.get_mut(&key).expect("checked above");
        arena.monsters.push(monster);
        let spot_index = arena.monsters.len() - 1;
        world.festival.monster_spots.insert(oid, (key, spot_index));
    }
}

/// Java `increaseChallenge`: once per festival, more monsters at two
/// offerings a kill.
pub(crate) fn increase_challenge(world: &mut World, cabal: Cabal, festival_id: usize) -> bool {
    if !world.festival.initialized {
        return false;
    }
    let key = arena_key(cabal, festival_id);
    let Some(arena) = world.festival.arenas.get_mut(&key) else {
        return false;
    };
    if arena.challenge_increased {
        return false;
    }
    arena.challenge_increased = true;
    spawn_monsters(world, key, DEFAULT_RESPAWN_SECONDS, SpawnKind::Challenge);
    true
}

/// Java `moveMonstersToCenter`: the living, idle monsters run to near the
/// arena's centre.
fn move_monsters_to_center(world: &mut World, key: i32) {
    let Some(arena) = world.festival.arenas.get(&key) else {
        return;
    };
    let start = arena.start;
    let oids: Vec<i32> = arena.monsters.iter().filter_map(|m| m.oid).collect();
    for oid in oids {
        if helpers::is_dead(world, oid) || !world.objects.contains_id(&oid) {
            continue;
        }
        let idle = world
            .objects
            .get_component::<crate::model::npc::NpcAi>(&oid)
            .is_some_and(|ai| ai.intention == crate::model::npc::NpcIntention::Active);
        if !idle {
            continue;
        }
        let (dx, dy) = (world.roll(ARENA_OFFSET), world.roll(ARENA_OFFSET));
        let (x, y) = if world.roll(2) == 0 {
            (start.0 + dx, start.1 + dy)
        } else {
            (start.0 - dx, start.1 - dy)
        };
        npc::ai::set_running(world, oid);
        npc::ai::set_move_to_intention(world, oid, x, y, start.2);
    }
}

/// Java `festivalEnd`: the party goes back to where it stood and keeps the
/// right to register its score.
fn end_arena(world: &mut World, key: i32) {
    let Some(arena) = world.festival.arenas.get(&key) else {
        return;
    };
    let (cabal, festival_id) = (arena.cabal, arena.festival_id);
    if let Some(participants) = arena.participants.clone().filter(|p| !p.is_empty()) {
        for participant in &participants {
            if world.objects.get_component::<Player>(participant).is_none() {
                continue;
            }
            relocate_player(world, key, *participant, false);
            helpers::send_message_to_player(world, *participant, ENDED);
        }
        world
            .festival
            .previous_mut(cabal)
            .insert(festival_id, Some(participants));
    }
    if let Some(arena) = world.festival.arenas.get_mut(&key) {
        arena.participants = None;
    }
    unspawn_arena(world, key);
}

/// Java `unspawnMobs`: the witch and the monsters go, and stop respawning.
fn unspawn_arena(world: &mut World, key: i32) {
    let Some(arena) = world.festival.arenas.get_mut(&key) else {
        return;
    };
    arena.generation = arena.generation.wrapping_add(1);
    let witch = arena.witch_oid.take();
    let monsters: Vec<i32> = arena.monsters.drain(..).filter_map(|m| m.oid).collect();
    for oid in witch.into_iter().chain(monsters) {
        world.festival.monster_spots.remove(&oid);
        if world.objects.contains_id(&oid) {
            npc::despawn_npc_by_oid(world, oid);
        }
    }
}

/// Java `relocatePlayer`: back to where the participant stood, or to town.
fn relocate_player(world: &mut World, key: i32, player: i32, removing: bool) {
    let origin = world.festival.arenas.get_mut(&key).and_then(|arena| {
        let origin = arena.original_locations.get(&player).copied();
        if removing {
            arena.original_locations.remove(&player);
        }
        origin
    });
    match origin {
        Some((x, y, z)) => crate::game_loop::combat::death::restart::teleport_player_scattered(
            world, player, x, y, z,
        ),
        None => npc::bosses::common::send_to_town(world, player),
    }
    helpers::send_message_to_player(world, player, REMOVED);
}

// --- the monsters ---------------------------------------------------------------

/// Java `FestivalMonster.doItemDrop` and the respawn of its spot: the
/// looter's party leader gets the offerings, and the spot fills again after
/// its delay.
pub(crate) fn on_monster_killed(world: &mut World, npc_oid: i32, looter: Option<i32>) {
    let Some((key, spot)) = world.festival.monster_spots.remove(&npc_oid) else {
        return;
    };
    let Some(arena) = world.festival.arenas.get(&key) else {
        return;
    };
    let Some(monster) = arena.monsters.get(spot) else {
        return;
    };
    let (bonus, respawn_ms, generation) =
        (monster.offering_bonus, monster.respawn_ms, arena.generation);
    if let Some(leader) = looter.and_then(|player| party_leader_of(world, player))
        && let Some(changes) =
            inventory::add_inventory_item_changes(world, leader, OFFERING_ID, bonus)
    {
        inventory::send_inventory_update(world, leader, changes);
    }
    let ticks = crate::scheduler::ms_to_ticks(respawn_ms as i64).max(1);
    world.scheduler.schedule(
        world.tick + ticks,
        ScheduledTask::FestivalRespawn {
            arena: key,
            spot,
            generation,
        },
    );
}

/// Java `destroyItemByItemId` from the server's side.
fn take_silently(world: &mut World, player: i32, item_id: i32, count: i64) {
    if let Some(client_id) = helpers::client_for_player(world, player) {
        inventory::take_items(world, client_id, player, item_id, count);
    }
}

fn stone_points(stone_id: i32) -> i64 {
    use crate::model::seven_signs::*;
    match stone_id {
        BLUE_SEAL_STONE => BLUE_STONE_POINTS,
        GREEN_SEAL_STONE => GREEN_STONE_POINTS,
        RED_SEAL_STONE => RED_STONE_POINTS,
        _ => 0,
    }
}

fn party_leader_of(world: &World, player: i32) -> Option<i32> {
    crate::game_loop::party::party_members(world, player)
        .and_then(|members| members.first().copied())
}

/// A festival monster's spot fills again, unless the arena was emptied.
pub(crate) fn handle_respawn(world: &mut World, key: i32, spot: usize, generation: u32) {
    let Some(arena) = world.festival.arenas.get(&key) else {
        return;
    };
    if arena.generation != generation {
        return;
    }
    let Some(monster) = arena.monsters.get(spot).cloned() else {
        return;
    };
    if let Some(old) = monster.oid
        && world.objects.contains_id(&old)
    {
        npc::despawn_npc_by_oid(world, old);
    }
    let oid = npc::spawn_npc_at(
        world,
        monster.npc_id,
        monster.x,
        monster.y,
        monster.z,
        monster.heading,
    );
    if let Some(arena) = world.festival.arenas.get_mut(&key) {
        arena.monsters[spot].oid = oid;
    }
    if let Some(oid) = oid {
        world.festival.monster_spots.insert(oid, (key, spot));
    }
}
