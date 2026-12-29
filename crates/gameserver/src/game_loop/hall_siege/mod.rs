//! Clan-hall sieges: CT_0 `CHSiegeManager`, `SiegableHall` and the
//! `ClanHallSiegeEngine` every conquerable-hall script extends.
//!
//! A hall's siege runs in three timed steps. `PrepareOwner` (one hour before
//! the battle, two for Devastated Castle and Fortress of the Dead) closes
//! registration. `Start` takes a boss hall away from its owner, who joins the
//! attackers, spawns the guards, closes the doors and turns the battlefield
//! into a combat zone. `End` gives the hall to the clan the hall's script
//! names, or announces a draw, and schedules the next siege.
//!
//! The stored siege date only moves when a siege ends or is cancelled. A date
//! that has passed at boot therefore belongs to a siege that a restart
//! prevented or interrupted, and that siege starts again.
//!
//! What each hall does in between (which boss to kill, who wins) lives in
//! [`halls`] and in the hall scripts under `scripts/`.

pub(crate) mod flag_war;
pub(crate) mod fortress_of_resistance;
pub(crate) mod halls;
pub(crate) mod rainbow_springs;
mod registration;

pub(crate) use registration::{
    add_attacker, handle_attacker_list, handle_join, nearby_hall, send_siege_info, weekday_of,
};

use commons::system_messages::SmParam;
use models::entity::{clanhall_siege_attackers, clanhall_siege_guards, siegable_clanhall};
use tracing::info;

use crate::db::DbCommand;
use crate::game_loop::time::{
    MILLIS_PER_DAY, MILLIS_PER_HOUR, MILLIS_PER_MINUTE, utc_from_wall_clock, wall_clock,
};
use crate::model::Player;
use crate::model::components::space::Position;
use crate::model::door::Door;
use crate::model::hall_siege::{
    DEVASTATED_CASTLE, FORTRESS_OF_RESISTANCE, FORTRESS_OF_THE_DEAD, HallGuardSpawn, HallSiege, HallSiegeStatus, HallSiegeStep, parse_schedule,
};
use crate::network::server_packets::{self, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// A siege whose date passed while the server was down starts this long after
/// the boot, so that players can log in again.
const OVERDUE_SIEGE_START_DELAY_MS: i64 = MILLIS_PER_MINUTE;

const REPUTATION_FOR_A_HALL: i32 = 300;
const LOWEST_LEVEL_WITH_REPUTATION: i32 = 5;

/// `CHSiegeManager.loadClanHalls` followed by each engine's constructor
/// (`setSiege`, the first `PrepareOwner` timer, `loadAttackers`).
pub(crate) fn apply_loaded(
    world: &mut World,
    halls: Vec<siegable_clanhall::Model>,
    attackers: Vec<clanhall_siege_attackers::Model>,
    guards: Vec<clanhall_siege_guards::Model>,
) {
    let now = commons::util::now_millis();
    for row in halls {
        let hall_id = row.clan_hall_id;
        if let Some(hall) = world.clan_halls.get_mut(&hall_id) {
            hall.owner_id = row.owner_id.unwrap_or(0);
        }
        let mut siege = HallSiege::new(hall_id);
        siege.siege_length_ms = i64::from(row.siege_length.unwrap_or(0));
        siege.schedule = parse_schedule(row.schedule_config.as_deref().unwrap_or(""));
        siege.has_engine = halls::has_engine(hall_id);
        if siege.has_engine && !rainbow_springs::is_rainbow_springs(hall_id) {
            siege.attackers = attackers
                .iter()
                .filter(|a| a.clanhall_id == hall_id)
                .map(|a| a.attacker_id)
                .collect();
        }
        siege.guards = guards
            .iter()
            .filter(|g| g.clan_hall_id == hall_id)
            .map(|g| HallGuardSpawn {
                npc_id: g.npc_id,
                x: g.x,
                y: g.y,
                z: g.z,
                heading: g.heading,
                respawn_delay_seconds: g.respawn_delay,
            })
            .collect();
        let stored = row.next_siege.unwrap_or(0);
        world.hall_sieges.insert(hall_id, siege);
        if stored <= 0 {
            update_next_siege(world, hall_id, now);
        } else if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
            siege.next_siege_ms = stored;
        }
        if halls::has_engine(hall_id) {
            schedule_prepare_owner(world, hall_id, now);
        }
    }
    info!(
        "GameLoop: loaded {} conquerable clan halls.",
        world.hall_sieges.len()
    );
}

/// The hall's name, as the siege messages print it.
pub(crate) fn hall_name(world: &World, hall_id: i32) -> String {
    world
        .clan_halls
        .get(&hall_id)
        .map(|h| h.name.clone())
        .unwrap_or_default()
}

/// The owner of a hall, 0 when free.
pub(crate) fn owner_of(world: &World, hall_id: i32) -> i32 {
    world.clan_halls.get(&hall_id).map_or(0, |h| h.owner_id)
}

/// CT_0 `SiegableHall.updateNextSiege`: the configured number of days,
/// months and years from now, at the configured time of day, then saved.
pub(crate) fn update_next_siege(world: &mut World, hall_id: i32, now: i64) {
    let Some(siege) = world.hall_sieges.get_mut(&hall_id) else {
        return;
    };
    siege.next_siege_ms = next_siege_date(now, siege.schedule);
    save_hall(world, hall_id);
}

/// The day that many days, months and years from now, at the given hour and minute
/// of the server's wall clock.
pub(crate) fn next_siege_date(now: i64, schedule: [i32; 5]) -> i64 {
    let now = wall_clock(now);
    let [days, months, years, hour, minute] = schedule.map(i64::from);
    let day = now.div_euclid(MILLIS_PER_DAY) + days;
    let (year, month, day_of_month) = commons::util::civil_from_days(day);
    let month_index = year * 12 + (month - 1) + months + years * 12;
    let (year, month) = (month_index.div_euclid(12), month_index.rem_euclid(12) + 1);
    let day_of_month = day_of_month.min(days_in_month(year, month));
    utc_from_wall_clock(
        crate::game_loop::olympiad::days_from_civil(year, month, day_of_month) * MILLIS_PER_DAY
            + hour * MILLIS_PER_HOUR
            + minute * MILLIS_PER_MINUTE,
    )
}

fn days_in_month(year: i64, month: i64) -> i64 {
    let next = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    crate::game_loop::olympiad::days_from_civil(next.0, next.1, 1)
        - crate::game_loop::olympiad::days_from_civil(year, month, 1)
}

fn save_hall(world: &World, hall_id: i32) {
    let next_siege_ms = world
        .hall_sieges
        .get(&hall_id)
        .map_or(0, |s| s.next_siege_ms);
    let _ = world.db.send(DbCommand::SaveSiegableHall {
        id: hall_id,
        owner_id: owner_of(world, hall_id),
        next_siege_ms,
    });
}

/// `ClanHallSiegeEngine.saveAttackers`. CT_0 saves them only at shutdown;
/// the port saves on every change.
pub(crate) fn save_attackers(world: &World, hall_id: i32) {
    // A flag-war hall keeps its list in its own tables, and Rainbow Springs
    // in `rainbowsprings_attacker_list` (CT_0 writes this table for it at
    // shutdown but never reads it back).
    if flag_war::is_flag_war(hall_id) || rainbow_springs::is_rainbow_springs(hall_id) {
        return;
    }
    let clan_ids = world
        .hall_sieges
        .get(&hall_id)
        .map(|s| s.attackers.iter().copied().collect())
        .unwrap_or_default();
    let _ = world
        .db
        .send(DbCommand::SaveHallSiegeAttackers { hall_id, clan_ids });
}

fn schedule_step(world: &mut World, hall_id: i32, step: HallSiegeStep, delay_ms: i64) {
    let Some(siege) = world.hall_sieges.get_mut(&hall_id) else {
        return;
    };
    siege.timer_generation += 1;
    let generation = siege.timer_generation;
    crate::game_loop::time::schedule_in_ms(
        world,
        delay_ms,
        ScheduledTask::HallSiege {
            hall_id,
            step,
            generation,
        },
    );
}

/// The `PrepareOwner` timer at the next siege date less the hall's
/// registration lead time.
fn schedule_prepare_owner(world: &mut World, hall_id: i32, now: i64) {
    let next = world
        .hall_sieges
        .get(&hall_id)
        .map_or(0, |s| s.next_siege_ms);
    // Right after a server start the clans are not loaded yet.
    let delay =
        (next - now - halls::registration_lead_time_ms(hall_id)).max(OVERDUE_SIEGE_START_DELAY_MS);
    schedule_step(world, hall_id, HallSiegeStep::PrepareOwner, delay);
}

/// The `Start` timer: at the siege date, and never later than the hall's
/// registration lead time from now. Returns the delay.
fn schedule_start(world: &mut World, hall_id: i32) -> i64 {
    let next = world
        .hall_sieges
        .get(&hall_id)
        .map_or(0, |s| s.next_siege_ms);
    let delay = (next - commons::util::now_millis()).clamp(
        OVERDUE_SIEGE_START_DELAY_MS,
        halls::registration_lead_time_ms(hall_id),
    );
    schedule_step(world, hall_id, HallSiegeStep::Start, delay);
    delay
}

/// The halls that are besieged like a castle: with a siege window, siege camps and
/// doors to break. The other halls have games and battles of their own.
pub(crate) fn is_fought_over_with_camps(hall_id: i32) -> bool {
    matches!(hall_id, DEVASTATED_CASTLE | FORTRESS_OF_THE_DEAD)
}

/// Plans the chat messages that count down to a battle in `delay_ms`.
fn schedule_countdown(world: &mut World, hall_id: i32, delay_ms: i64, seconds: &[i32]) {
    let siege = world.hall_sieges.get(&hall_id);
    let generation = siege.map_or(0, |s| s.timer_generation);
    for &seconds_left in seconds {
        let message_delay_ms = delay_ms - i64::from(seconds_left) * 1000;
        if message_delay_ms < 0 {
            continue;
        }
        crate::game_loop::time::schedule_in_ms(
            world,
            message_delay_ms,
            ScheduledTask::HallSiegeCountdown {
                hall_id,
                seconds_left,
                generation,
            },
        );
    }
}

pub(crate) fn count_down(world: &World, hall_id: i32, seconds_left: i32, generation: u64) {
    let siege = world.hall_sieges.get(&hall_id);
    if siege.is_none_or(|s| s.timer_generation != generation) {
        return;
    }
    let (message, number) = if seconds_left >= 60 {
        (
            sm_ids::IN_S1_MINUTE_S_THE_GAME_WILL_BEGIN_ALL_PLAYERS_MUST_HURRY_AND_MOVE_TO_THE_LEFT_SIDE_OF_THE_CLAN_HALL_S_ARENA,
            seconds_left / 60,
        )
    } else {
        (sm_ids::IN_S1_SECOND_S_THE_GAME_WILL_BEGIN, seconds_left)
    };
    if flag_war::is_flag_war(hall_id) {
        flag_war::count_down(world, hall_id, message, number);
    } else {
        rainbow_springs::count_down(world, message, number);
    }
}

/// A siege timer fired; a stale generation was cancelled meanwhile.
pub(crate) fn handle_timer(world: &mut World, hall_id: i32, step: HallSiegeStep, generation: u64) {
    if world
        .hall_sieges
        .get(&hall_id)
        .is_none_or(|s| s.timer_generation != generation)
    {
        return;
    }
    match step {
        HallSiegeStep::PrepareOwner => prepare_owner(world, hall_id),
        HallSiegeStep::Start => start_siege(world, hall_id),
        HallSiegeStep::End | HallSiegeStep::FinishGame => end_siege(world, hall_id),
        HallSiegeStep::Engage => flag_war::engage(world, hall_id),
        HallSiegeStep::FinalRound => flag_war::final_round(world, hall_id),
    }
}

/// CT_0 `cancelSiegeTask`.
pub(crate) fn cancel_siege_task(world: &mut World, hall_id: i32) {
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.timer_generation += 1;
    }
}

/// CT_0 `prepareOwner`, except that a boss hall's owner keeps the hall until
/// the siege starts, as in C4.
pub(crate) fn prepare_owner(world: &mut World, hall_id: i32) {
    if flag_war::is_flag_war(hall_id) {
        flag_war::prepare_owner(world, hall_id);
        return;
    }
    if rainbow_springs::is_rainbow_springs(hall_id) {
        rainbow_springs::prepare_owner(world);
        return;
    }
    if hall_id == FORTRESS_OF_RESISTANCE {
        start_siege(world, hall_id);
        return;
    }
    banish_foreigners(world, hall_id);
    announce(
        world,
        hall_id,
        sm_ids::THE_REGISTRATION_TERM_FOR_S1_HAS_ENDED,
    );
    set_status(world, hall_id, HallSiegeStatus::WaitingBattle);
    schedule_start(world, hall_id);
}

/// Takes the hall from its owner, together with the functions.
pub(crate) fn free_hall(world: &mut World, hall_id: i32) {
    if let Some(hall) = world.clan_halls.get_mut(&hall_id) {
        hall.owner_id = 0;
    }
    crate::game_loop::clans::hall_function::remove_all_functions(world, hall_id);
    save_hall(world, hall_id);
}

/// CT_0 `ClanHall.setOwner`, which does nothing while the hall has an owner.
pub(crate) fn set_owner(world: &mut World, hall_id: i32, clan_id: i32) {
    match world.clan_halls.get_mut(&hall_id) {
        Some(hall) if hall.owner_id == 0 => hall.owner_id = clan_id,
        _ => return,
    }
    crate::game_loop::clans::hall_auction::withdraw_bid_of_new_owner(world, hall_id, clan_id);
    crate::game_loop::clans::hall_ownership::refresh_clan_window(world, clan_id);
    save_hall(world, hall_id);
}

fn set_status(world: &mut World, hall_id: i32, status: HallSiegeStatus) {
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.status = status;
    }
}

/// CT_0 `startSiege`.
pub(crate) fn start_siege(world: &mut World, hall_id: i32) {
    let game_minutes = crate::game_loop::upkeep::game_time::game_time_minutes();
    if let Some(delay) = halls::start_delay_ms(hall_id, game_minutes) {
        cancel_siege_task(world, hall_id);
        schedule_step(world, hall_id, HallSiegeStep::Start, delay);
        return;
    }
    redate_early_siege(world, hall_id);
    if flag_war::is_flag_war(hall_id) {
        flag_war::start_siege(world, hall_id);
        return;
    }
    if rainbow_springs::is_rainbow_springs(hall_id) {
        rainbow_springs::start_siege(world);
        return;
    }
    if hall_id == FORTRESS_OF_RESISTANCE {
        fortress_of_resistance::start_siege(world);
        return;
    }
    let no_attackers = world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.attackers.is_empty());
    if no_attackers {
        cancel_for_lack_of_interest(world, hall_id);
        return;
    }
    turn_owner_into_attacker(world, hall_id);
    begin_battle(world, hall_id);
    announce(world, hall_id, sm_ids::THE_SIEGE_OF_S1_HAS_STARTED);
}

/// Sends a message that names the hall to everybody.
fn announce(world: &World, hall_id: i32, message_id: i16) {
    let name = SmParam::Text(hall_name(world, hall_id));
    world.broadcast_to_all_online(&server_packets::system_message_with(message_id, &[name]));
}

/// A siege that a game master starts early gets the current time as its date,
/// so that a restart during the battle finds a date that has passed.
fn redate_early_siege(world: &mut World, hall_id: i32) {
    let now = commons::util::now_millis();
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id)
        && siege.next_siege_ms > now + MILLIS_PER_MINUTE
    {
        siege.next_siege_ms = now;
        save_hall(world, hall_id);
    }
}

/// The owner of a boss hall gives it up when the siege starts, and fights for
/// it like everyone else.
fn turn_owner_into_attacker(world: &mut World, hall_id: i32) {
    let owner = owner_of(world, hall_id);
    if owner == 0 {
        return;
    }
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.attackers.insert(owner);
    }
    save_attackers(world, hall_id);
    free_hall(world, hall_id);
    banish_foreigners(world, hall_id);
}

/// The base `startSiege` once the battle may begin: doors, guards, the combat
/// zone, the attackers' siege state, then the script's start and the end
/// timer.
fn begin_battle(world: &mut World, hall_id: i32) {
    repair_and_close_doors(world, hall_id);
    spawn_guards(world, hall_id);
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.zone_active = true;
    }
    for member in attacker_members(world, hall_id) {
        if let Some(p) = world.objects.get_component_mut::<Player>(&member) {
            p.siege_state = 1;
        }
        crate::game_loop::character::player_info::broadcast_user_info(world, member);
    }
    set_status(world, hall_id, HallSiegeStatus::Running);
    halls::on_siege_starts(world, hall_id);
    let length = world
        .hall_sieges
        .get(&hall_id)
        .map_or(0, |s| s.siege_length_ms);
    schedule_step(world, hall_id, HallSiegeStep::End, length);
}

/// Too few clans registered: as in C4, the owner keeps the hall, the attacker
/// list is cleared, the next siege is planned and registration opens again.
fn cancel_for_lack_of_interest(world: &mut World, hall_id: i32) {
    if rainbow_springs::is_rainbow_springs(hall_id) {
        rainbow_springs::forget_selected_clans(world);
    } else {
        if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
            siege.attackers.clear();
        }
        save_attackers(world, hall_id);
        halls::on_siege_ends(world, hall_id);
    }
    let now = commons::util::now_millis();
    update_next_siege(world, hall_id, now);
    schedule_prepare_owner(world, hall_id, now);
    set_status(world, hall_id, HallSiegeStatus::Registering);
    announce(
        world,
        hall_id,
        sm_ids::THE_SIEGE_OF_S1_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_INTEREST,
    );
}

/// CT_0 `endSiege`.
pub(crate) fn end_siege(world: &mut World, hall_id: i32) {
    let is_quiet = hall_id == FORTRESS_OF_RESISTANCE;
    if !is_quiet {
        announce(world, hall_id, sm_ids::THE_SIEGE_OF_S1_HAS_FINISHED);
    }
    decide_owner(world, hall_id);
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.mission_accomplished = false;
        siege.zone_active = false;
    }
    update_next_siege(world, hall_id, commons::util::now_millis());
    // Nurka's battle leaves the doors and the players in the hall as they are.
    if !is_quiet {
        repair_and_close_doors(world, hall_id);
        banish_foreigners(world, hall_id);
    }
    for member in attacker_members(world, hall_id) {
        if let Some(p) = world.objects.get_component_mut::<Player>(&member) {
            p.siege_state = 0;
        }
        crate::game_loop::character::player_info::broadcast_user_info(world, member);
    }
    // Everyone still on the battlefield gets a flag, which lapses at the next
    // sweep unless they already had one running (CT_0 `startPvPFlag`).
    for oid in players_on_battlefield(world, hall_id) {
        crate::game_loop::combat::pvp::update_pvp_flag(world, oid, 1);
    }
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.attackers.clear();
    }
    save_attackers(world, hall_id);
    halls::on_siege_ends(world, hall_id);
    schedule_prepare_owner(world, hall_id, commons::util::now_millis());
    set_status(world, hall_id, HallSiegeStatus::Registering);
    despawn_guards(world, hall_id);
    fortress_of_resistance::remove_nurka(world);
    remove_flags(world, hall_id);
}

/// Gives the hall to the winner. An owner that still had it and did not win loses
/// it, except in the first round of a flag war.
fn decide_owner(world: &mut World, hall_id: i32) {
    let former_owner = if rainbow_springs::is_rainbow_springs(hall_id) {
        rainbow_springs::former_owner(world)
    } else {
        owner_of(world, hall_id)
    };
    let siege = world.hall_sieges.get(&hall_id);
    let is_won = siege.is_some_and(|s| s.mission_accomplished);
    let winner =
        halls::winner(world, hall_id).filter(|clan_id| is_won && world.clans.contains_key(clan_id));
    let owner_stays = match winner {
        Some(winner) => winner == former_owner,
        None => former_owner == 0 || flag_war::is_first_round(world, hall_id),
    };
    if !owner_stays {
        free_hall(world, hall_id);
        if former_owner != 0 {
            change_reputation(world, former_owner, -REPUTATION_FOR_A_HALL);
        }
        if let Some(winner) = winner {
            change_reputation(world, winner, REPUTATION_FOR_A_HALL);
        }
    }
    if let Some(winner) = winner {
        set_owner(world, hall_id, winner);
    }
    let Some(winner) = winner else {
        let message = if former_owner != 0 && flag_war::is_first_round(world, hall_id) {
            sm_ids::THE_PRELIMINARY_MATCH_OF_S1_HAS_ENDED_IN_A_DRAW
        } else {
            sm_ids::THE_SIEGE_OF_S1_HAS_ENDED_IN_A_DRAW
        };
        return announce(world, hall_id, message);
    };
    let names = [
        SmParam::Text(crate::game_loop::clans::clan_name_or_empty(world, winner)),
        SmParam::Text(hall_name(world, hall_id)),
    ];
    world.broadcast_to_all_online(&server_packets::system_message_with(
        sm_ids::CLAN_S1_IS_VICTORIOUS_OVER_S2_S_CASTLE_SIEGE,
        &names,
    ));
}

/// Clans below level 5 have no reputation.
fn change_reputation(world: &mut World, clan_id: i32, points: i32) {
    let clan = world.clans.get(&clan_id);
    if clan.is_none_or(|c| c.level < LOWEST_LEVEL_WITH_REPUTATION) {
        return;
    }
    crate::game_loop::clans::add_clan_reputation(world, clan_id, points);
    let message = if points > 0 {
        server_packets::system_message_with(
            sm_ids::YOUR_CLAN_S_NEWLY_ACQUIRED_CONTESTED_CLAN_HALL_HAS_ADDED_S1_POINTS_TO_YOUR_CLAN_S_REPUTATION_SCORE,
            &[SmParam::Int(points)],
        )
    } else {
        server_packets::system_message_with(
            sm_ids::AFTER_LOSING_THE_CONTESTED_CLAN_HALL_300_POINTS_HAVE_BEEN_DEDUCTED_FROM_YOUR_CLAN_S_REPUTATION_SCORE,
            &[],
        )
    };
    crate::game_loop::clans::broadcast_to_clan(world, clan_id, &message);
}

/// CT_0 `SiegableHall.removeAttacker`, a no-op while no script runs the hall.
pub(crate) fn remove_attacker(world: &mut World, hall_id: i32, clan_id: i32) {
    let removed = world
        .hall_sieges
        .get_mut(&hall_id)
        .is_some_and(|s| s.has_engine && s.attackers.remove(&clan_id));
    if removed {
        save_attackers(world, hall_id);
    }
}

/// `getAttackers().clear()`. A flag-war hall's own roster stays.
pub(crate) fn clear_attackers(world: &mut World, hall_id: i32) {
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.attackers.clear();
    }
    save_attackers(world, hall_id);
}

/// AdminCHSiege `startSiege`: the owner gives the hall up and goes on the
/// attacker list, then the siege starts. The owner of a flag-war hall or of
/// Fortress of Resistance keeps the hall until it loses the battle.
pub(crate) fn force_start(world: &mut World, hall_id: i32) {
    let owner = owner_of(world, hall_id);
    let owner_keeps_hall = flag_war::is_flag_war(hall_id) || hall_id == FORTRESS_OF_RESISTANCE;
    if owner > 0 && world.clans.contains_key(&owner) && !owner_keeps_hall {
        free_hall(world, hall_id);
        add_attacker(world, hall_id, owner);
    }
    start_siege(world, hall_id);
}

/// AdminCHSiege `forwardSiege`: the siege jumps to its next step.
pub(crate) fn forward(world: &mut World, hall_id: i32) {
    cancel_siege_task(world, hall_id);
    let Some(status) = world.hall_sieges.get(&hall_id).map(|s| s.status) else {
        return;
    };
    match status {
        HallSiegeStatus::Registering => prepare_owner(world, hall_id),
        HallSiegeStatus::WaitingBattle => start_siege(world, hall_id),
        HallSiegeStatus::Running => end_siege(world, hall_id),
    }
}

/// AdminCHSiege `setSiegeDate`: `setNextSiegeDate`, `updateSiege` (the
/// `PrepareOwner` timer moves) and `updateDb`.
pub(crate) fn set_next_siege(world: &mut World, hall_id: i32, next_siege_ms: i64) {
    let Some(siege) = world.hall_sieges.get_mut(&hall_id) else {
        return;
    };
    siege.next_siege_ms = next_siege_ms;
    cancel_siege_task(world, hall_id);
    schedule_prepare_owner(world, hall_id, commons::util::now_millis());
    save_hall(world, hall_id);
}

/// A hall script's boss died: the hall goes to the script's winner now
/// (`_missionAccomplished = true; cancelSiegeTask(); endSiege()`).
pub(crate) fn mission_accomplished(world: &mut World, hall_id: i32) {
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.mission_accomplished = true;
    }
    cancel_siege_task(world, hall_id);
    end_siege(world, hall_id);
}

/// Adds `damage` to the clan's tally against the hall's boss.
pub(crate) fn add_boss_damage(world: &mut World, hall_id: i32, clan_id: i32, damage: i64) {
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        *siege.boss_damage.entry(clan_id).or_default() += damage;
    }
}

/// The online members of every attacker clan.
fn attacker_members(world: &World, hall_id: i32) -> Vec<i32> {
    let clans: Vec<i32> = world
        .hall_sieges
        .get(&hall_id)
        .map(|s| s.attackers.iter().copied().collect())
        .unwrap_or_default();
    clans
        .into_iter()
        .filter(|clan_id| world.clans.contains_key(clan_id))
        .flat_map(|clan_id| crate::game_loop::clans::online_members(world, clan_id))
        .collect()
}

/// The players standing in the hall's battlefield.
pub(crate) fn players_on_battlefield(world: &World, hall_id: i32) -> Vec<i32> {
    world
        .in_game_player_oids()
        .filter(|oid| {
            world
                .objects
                .get_component::<Position>(oid)
                .is_some_and(|p| world.data.zone_data.siege_hall_at(p.x, p.y, p.z) == Some(hall_id))
        })
        .collect()
}

/// CT_0 `ClanHall.banishForeigners`: everyone in the hall's residence zone
/// but the owner's members goes to the zone's banish point, scattered.
pub(crate) fn banish_foreigners(world: &mut World, hall_id: i32) {
    let owner = owner_of(world, hall_id);
    let Some(banish) = world.clan_halls.get(&hall_id).map(|h| h.banish) else {
        return;
    };
    let Some(zone) = world.data.zone_data.siegable_hall_zone(hall_id) else {
        return;
    };
    let foreigners: Vec<i32> = world
        .in_game_player_oids()
        .filter(|&oid| crate::game_loop::helpers::in_zone(world, oid, zone))
        .filter(|&oid| owner == 0 || crate::game_loop::clans::clan_of_or_zero(world, oid) != owner)
        .collect();
    for oid in foreigners {
        crate::game_loop::death::teleport_player_scattered(
            world, oid, banish.0, banish.1, banish.2,
        );
    }
}

/// The object ids of a hall's doors.
pub(crate) fn hall_door_oids(world: &World, hall_id: i32) -> Vec<i32> {
    let Some(door_ids) = world.clan_halls.get(&hall_id).map(|h| h.doors.clone()) else {
        return Vec::new();
    };
    world
        .door_regions
        .values()
        .flatten()
        .copied()
        .filter(|oid| {
            world
                .objects
                .get_component::<Door>(oid)
                .is_some_and(|d| door_ids.contains(&d.door_id))
        })
        .collect()
}

/// The siegable hall a door belongs to.
pub(crate) fn hall_of_door(world: &World, door_oid: i32) -> Option<i32> {
    let door_id = world.objects.get_component::<Door>(&door_oid)?.door_id;
    world.hall_sieges.keys().copied().find(|id| {
        world
            .clan_halls
            .get(id)
            .is_some_and(|h| h.doors.contains(&door_id))
    })
}

fn repair_and_close_doors(world: &mut World, hall_id: i32) {
    for oid in hall_door_oids(world, hall_id) {
        let Some(door) = world.objects.get_component_mut::<Door>(&oid) else {
            continue;
        };
        door.current_hp = door.max_hp;
        let door_id = door.door_id;
        if world.geo.doors.is_open(door_id) {
            crate::game_loop::npc::doors::close_door(world, oid);
        } else {
            crate::game_loop::npc::doors::broadcast_status(world, oid);
        }
    }
}

/// CT_0 `loadGuards` + `spawnSiegeGuards`.
fn spawn_guards(world: &mut World, hall_id: i32) {
    let count = world
        .hall_sieges
        .get(&hall_id)
        .map_or(0, |s| s.guards.len());
    for index in 0..count {
        spawn_guard(world, hall_id, index);
    }
}

fn spawn_guard(world: &mut World, hall_id: i32, index: usize) {
    let Some(spawn) = world
        .hall_sieges
        .get(&hall_id)
        .and_then(|s| s.guards.get(index))
        .copied()
    else {
        return;
    };
    let Some(oid) = crate::game_loop::npc::spawn_npc_at(
        world,
        spawn.npc_id,
        spawn.x,
        spawn.y,
        spawn.z,
        spawn.heading,
    ) else {
        return;
    };
    crate::game_loop::npc::introduce_npc(world, oid);
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.spawned_guards.push((oid, index));
    }
}

/// CT_0 `unSpawnSiegeGuards`: the standing guards go, and none respawn.
fn despawn_guards(world: &mut World, hall_id: i32) {
    let guards = world
        .hall_sieges
        .get_mut(&hall_id)
        .map(|s| std::mem::take(&mut s.spawned_guards))
        .unwrap_or_default();
    for (oid, _) in guards {
        crate::game_loop::npc::despawn_npc_by_oid(world, oid);
    }
}

/// A dead NPC decayed. A siege guard respawns after its delay while the
/// siege runs (a delay of 0 never respawns, CT_0 `stopRespawn`).
pub(crate) fn on_npc_decayed(world: &mut World, npc_oid: i32) {
    if flag_war::on_npc_decayed(world, npc_oid) {
        return;
    }
    let found = world.hall_sieges.iter_mut().find_map(|(&hall_id, siege)| {
        let at = siege
            .spawned_guards
            .iter()
            .position(|&(oid, _)| oid == npc_oid)?;
        let (_, index) = siege.spawned_guards.remove(at);
        Some((
            hall_id,
            index,
            siege.guards[index].respawn_delay_seconds,
            siege.timer_generation,
        ))
    });
    let Some((hall_id, index, delay_seconds, generation)) = found else {
        return;
    };
    if delay_seconds <= 0 {
        return;
    }
    crate::game_loop::time::schedule_in_ms(
        world,
        i64::from(delay_seconds) * 1000,
        ScheduledTask::HallSiegeGuardRespawn {
            hall_id,
            index,
            generation,
        },
    );
}

/// A guard's respawn timer fired; it lapses once the siege it was killed in
/// is over.
pub(crate) fn handle_guard_respawn(world: &mut World, hall_id: i32, index: usize, generation: u64) {
    let still_running = world
        .hall_sieges
        .get(&hall_id)
        .is_some_and(|s| s.is_in_siege() && s.timer_generation == generation);
    if still_running {
        spawn_guard(world, hall_id, index);
    }
}

/// The flags still standing when the siege ends go with it.
fn remove_flags(world: &mut World, hall_id: i32) {
    let flags: Vec<i32> = world
        .hall_sieges
        .get_mut(&hall_id)
        .map(|s| {
            std::mem::take(&mut s.flags)
                .into_values()
                .flatten()
                .collect()
        })
        .unwrap_or_default();
    for oid in flags {
        crate::game_loop::npc::despawn_npc_by_oid(world, oid);
    }
}

/// The hall whose battlefield is a combat zone at `(x, y, z)` right now (CT_0
/// `SiegeZone.isActive()` for a hall's zone).
pub(crate) fn active_hall_at(world: &World, x: i32, y: i32, z: i32) -> Option<i32> {
    let hall_id = world.data.zone_data.siege_hall_at(x, y, z)?;
    world
        .hall_sieges
        .get(&hall_id)
        .filter(|s| s.zone_active)
        .map(|_| hall_id)
}

/// Whether the clan attacks a hall whose siege runs now.
pub(crate) fn attacks_running_hall(world: &World, clan_id: i32) -> bool {
    world
        .hall_sieges
        .values()
        .any(|s| s.is_in_siege() && s.is_attacker(clan_id))
}

/// CT_0 `EnterWorld`: a member of a clan registered on a hall whose siege
/// runs takes the attacker's siege state for that hall.
pub(crate) fn on_enter_world(world: &mut World, player_oid: i32) {
    let clan_id = crate::game_loop::clans::clan_of_or_zero(world, player_oid);
    if clan_id == 0 {
        return;
    }
    let halls: Vec<i32> = world
        .hall_sieges
        .values()
        .filter(|s| s.is_in_siege() && s.is_attacker(clan_id))
        .map(|s| s.hall_id)
        .collect();
    for hall_id in halls {
        if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
            p.siege_state = 1;
            p.siege_side = hall_id;
        }
    }
}

/// Where a character appears who logs in on the hall's running battlefield, as on
/// the official C4 server. `None` leaves the character in place.
///
/// At Devastated Castle and Fortress of the Dead, an attacker appears next to
/// their clan's headquarters (`CSiegeAgit::OnStartInBattleField`). Anyone else,
/// and everyone in a flag war, appears in a village or at a chaotic restart point
/// (`CTeamBattleAgit::OnStartInBattleField`). Fortress of Resistance has no such
/// rule.
pub(crate) fn login_point(
    world: &World,
    hall_id: i32,
    clan_id: i32,
    has_karma: bool,
) -> Option<(i32, i32, i32)> {
    if hall_id == FORTRESS_OF_RESISTANCE {
        return None;
    }
    headquarters_of(world, hall_id, clan_id)
        .and_then(|flag_oid| crate::game_loop::siege::point_near_flag(world, flag_oid))
        .or_else(|| {
            let restart_points = world.data.hall_restart_points.get(&hall_id)?;
            crate::game_loop::siege::random_village_point(world, restart_points, has_karma)
        })
}

pub(crate) fn headquarters_of_clan(world: &World, clan_id: i32) -> Vec<i32> {
    world
        .hall_sieges
        .keys()
        .filter_map(|&hall_id| headquarters_of(world, hall_id, clan_id))
        .collect()
}

/// The flags of a flag war mark the posts of the clans, so they do not count.
fn headquarters_of(world: &World, hall_id: i32, clan_id: i32) -> Option<i32> {
    if !is_fought_over_with_camps(hall_id) {
        return None;
    }
    let siege = world.hall_sieges.get(&hall_id)?;
    if !siege.is_attacker(clan_id) {
        return None;
    }
    siege.flags.get(&clan_id)?.first().copied()
}

/// CT_0 `ClanTable.destroyClan`: a clan that owns no hall leaves every
/// attacker list; one that owns a siegable hall frees it.
pub(crate) fn on_clan_destroyed(world: &mut World, clan_id: i32) {
    let owned: Vec<i32> = world
        .hall_sieges
        .keys()
        .copied()
        .filter(|&id| owner_of(world, id) == clan_id)
        .collect();
    if owned.is_empty() {
        let halls: Vec<i32> = world
            .hall_sieges
            .iter_mut()
            .filter_map(|(&id, s)| s.attackers.remove(&clan_id).then_some(id))
            .collect();
        for hall_id in halls {
            save_attackers(world, hall_id);
        }
    }
    for hall_id in owned {
        free_hall(world, hall_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_siege_starts_at_the_hour_of_the_servers_clock() {
        crate::game_loop::time::set_test_zone_offset(2 * MILLIS_PER_HOUR);
        // 23:00 UTC on December 22 is one in the morning of December 23.
        let now = crate::game_loop::olympiad::days_from_civil(2026, 12, 22) * MILLIS_PER_DAY
            + 23 * MILLIS_PER_HOUR;
        let expected = crate::game_loop::olympiad::days_from_civil(2027, 1, 6) * MILLIS_PER_DAY
            + 10 * MILLIS_PER_HOUR;
        assert_eq!(next_siege_date(now, [14, 0, 0, 12, 0]), expected);
        crate::game_loop::time::set_test_zone_offset(0);
    }

    #[test]
    fn next_siege_date_follows_the_schedule_config() {
        // 2026-12-22 15:30:00.250 UTC.
        let now = crate::game_loop::olympiad::days_from_civil(2026, 12, 22) * MILLIS_PER_DAY
            + 15 * MILLIS_PER_HOUR
            + 30 * MILLIS_PER_MINUTE
            + 250;
        let next = next_siege_date(now, [14, 0, 0, 12, 0]);
        let expected = crate::game_loop::olympiad::days_from_civil(2027, 1, 5) * MILLIS_PER_DAY
            + 12 * MILLIS_PER_HOUR;
        assert_eq!(next, expected);
        // A month added to January 31 lands on the last day of February.
        let jan31 = crate::game_loop::olympiad::days_from_civil(2027, 1, 31) * MILLIS_PER_DAY;
        assert_eq!(
            next_siege_date(jan31, [0, 1, 0, 0, 0]),
            crate::game_loop::olympiad::days_from_civil(2027, 2, 28) * MILLIS_PER_DAY
        );
    }
}
