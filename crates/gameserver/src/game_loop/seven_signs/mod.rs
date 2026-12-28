//! The Seven Signs engine (CT_0 `mechanics/sevensigns/SevenSigns.java`): a
//! two-week cycle of a competition week and a seal validation week, each
//! ending Monday at 18:00 with a 15-minute period in between. The state lives
//! in [`crate::model::seven_signs`].
//!
//! Times are UTC, like the rest of the port's schedules; Java uses the server's
//! local time.

pub(crate) mod castles;
pub(crate) mod festival;
pub(crate) mod dungeons;
pub(crate) mod npc_pages;
pub(crate) mod priests;
pub(crate) mod rift;
pub(crate) mod spawns;

use crate::db::DbCommand;
use crate::game_loop::helpers;
use crate::model::Player;
use crate::model::components::skills::SealOfStrifeSkill;
use crate::model::seven_signs::{Cabal, Period, Seal, SevenSignsState, SignsPlayer};
use crate::model::skill::active_buff::ActiveBuff;
use crate::network::server_packets;
use crate::network::server_packets::sm_ids;
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;
use models::entity;
use tracing::info;

const MS_PER_MINUTE: i64 = 60_000;
const MS_PER_HOUR: i64 = 60 * MS_PER_MINUTE;
const MS_PER_DAY: i64 = 24 * MS_PER_HOUR;
const MS_PER_WEEK: i64 = 7 * MS_PER_DAY;
/// Each period change falls on a Monday at 18:00.
const PERIOD_START_HOUR: i64 = 18;
/// Day of week with 0 = Sunday; the epoch, 1970-01-01, was a Thursday.
const MONDAY: i64 = 1;
const EPOCH_DAY_OF_WEEK: i64 = 4;
/// The length of the two short periods (Java `PERIOD_MINOR_LENGTH`).
const MINOR_PERIOD_MS: i64 = 15 * MS_PER_MINUTE;
/// Java `DailyResetManager.onSave`'s 30-minute global save.
const STATUS_SAVE_INTERVAL_MS: i64 = 30 * MS_PER_MINUTE;

/// The passive skills members get while a side holds the Seal of Strife:
/// +10% max CP for its members, -10% for the other side's.
const THE_VICTOR_OF_WAR: i32 = 5074;
const THE_VANQUISHED_OF_WAR: i32 = 5075;

/// The `DbEvent::SevenSignsLoaded` half of Java's constructor: take in the
/// rows.
pub(crate) fn apply_loaded(
    world: &mut World,
    status: Option<entity::seven_signs_status::Model>,
    players: Vec<entity::seven_signs::Model>,
) {
    let state = &mut world.seven_signs;
    for row in players {
        state.players.insert(
            row.char_id,
            SignsPlayer {
                cabal: Cabal::from_short_name(&row.cabal),
                seal: row.seal,
                red_stones: row.red_stones,
                green_stones: row.green_stones,
                blue_stones: row.blue_stones,
                ancient_adena_amount: row.ancient_adena_amount,
                contribution_score: row.contribution_score,
            },
        );
    }
    if let Some(row) = status {
        state.current_cycle = row.current_cycle;
        state.period = Period::from_id(row.active_period);
        state.previous_winner = Cabal::from_id(row.previous_winner);
        state.dawn_stone_score = row.dawn_stone_score;
        state.dawn_festival_score = row.dawn_festival_score;
        state.dusk_stone_score = row.dusk_stone_score;
        state.dusk_festival_score = row.dusk_festival_score;
        state.seal_owners =
            [row.avarice_owner, row.gnosis_owner, row.strife_owner].map(Cabal::from_id);
        state.dawn_seal_votes = [
            row.avarice_dawn_score,
            row.gnosis_dawn_score,
            row.strife_dawn_score,
        ];
        state.dusk_seal_votes = [
            row.avarice_dusk_score,
            row.gnosis_dusk_score,
            row.strife_dusk_score,
        ];
        state.festival_cycle = row.festival_cycle;
        state.festival_accumulated_bonus = [
            row.accumulated_bonus0,
            row.accumulated_bonus1,
            row.accumulated_bonus2,
            row.accumulated_bonus3,
            row.accumulated_bonus4,
        ];
        state.last_save_ms = row.date;
    }
    state.loaded = true;
    info!(
        "SevenSigns: Currently in the {} period!",
        state.period.name()
    );
    log_seals(state);
}

/// The rest of Java's constructor: arm the next period change, running it at
/// once when it fell due while the server was down.
pub(crate) fn schedule_at_boot(world: &mut World) {
    let now_ms = world.now_millis();
    let delay_ms = if next_change_was_missed(&world.seven_signs, now_ms) {
        info!(
            "SevenSigns: Next period change was in the past (server was offline), changing periods now!"
        );
        world.seven_signs.next_period_change_ms = now_ms;
        0
    } else {
        world.seven_signs.next_period_change_ms =
            next_period_change_ms(world.seven_signs.period, now_ms);
        world.seven_signs.next_period_change_ms - now_ms
    };
    schedule_period_change(world, delay_ms);
    let save_ticks = ms_to_ticks(STATUS_SAVE_INTERVAL_MS);
    world
        .scheduler
        .schedule(world.tick + save_ticks, ScheduledTask::SevenSignsStatusSave);
}

/// Java `isNextPeriodChangeInPast`. A long period ended on the last Monday
/// 18:00; a short one 15 minutes after the last save.
fn next_change_was_missed(state: &SevenSignsState, now_ms: i64) -> bool {
    let last_change_ms = if state.period.is_minor() {
        state.last_save_ms + MINOR_PERIOD_MS
    } else {
        last_monday_evening_ms(now_ms)
    };
    // A `date` of a few milliseconds is the old column's leftover, not a save.
    state.last_save_ms > 7 && state.last_save_ms < last_change_ms
}

/// The most recent Monday 18:00 at or before `now_ms`.
fn last_monday_evening_ms(now_ms: i64) -> i64 {
    let day_start = now_ms - now_ms.rem_euclid(MS_PER_DAY);
    let days_since_monday = (day_of_week(now_ms) - MONDAY).rem_euclid(7);
    let monday_evening =
        day_start - days_since_monday * MS_PER_DAY + PERIOD_START_HOUR * MS_PER_HOUR;
    if monday_evening > now_ms {
        monday_evening - MS_PER_WEEK
    } else {
        monday_evening
    }
}

/// Java `setCalendarForNextPeriodChange` from `from_ms`: 15 minutes on for a
/// short period, else the next Monday 18:00, or today's when it is Monday
/// before 18:00. Like Java it only sets the hour and minute, so the seconds
/// of `from_ms` carry over.
pub(crate) fn next_period_change_ms(period: Period, from_ms: i64) -> i64 {
    if period.is_minor() {
        return from_ms + MINOR_PERIOD_MS;
    }
    let ms_of_day = from_ms.rem_euclid(MS_PER_DAY);
    let day_start = from_ms - ms_of_day;
    let days_after_monday = day_of_week(from_ms) - MONDAY;
    let mut days = if days_after_monday < 0 {
        -days_after_monday
    } else {
        7 - days_after_monday
    };
    if days == 7 && ms_of_day < PERIOD_START_HOUR * MS_PER_HOUR {
        days = 0;
    }
    day_start
        + days * MS_PER_DAY
        + PERIOD_START_HOUR * MS_PER_HOUR
        + ms_of_day.rem_euclid(MS_PER_MINUTE)
}

fn day_of_week(ms: i64) -> i64 {
    (ms.div_euclid(MS_PER_DAY) + EPOCH_DAY_OF_WEEK).rem_euclid(7)
}

fn schedule_period_change(world: &mut World, delay_ms: i64) {
    let fire_at = world.tick + ms_to_ticks(delay_ms.max(0)).max(1);
    world
        .scheduler
        .schedule(fire_at, ScheduledTask::SevenSignsPeriodChange);
}

/// Java `SevenSignsPeriodChange.run`: end the current period and start the
/// next.
pub(crate) fn handle_period_change(world: &mut World) {
    let ended = world.seven_signs.period;
    match ended {
        Period::Recruiting => {
            world.seven_signs.period = Period::Competition;
            broadcast_message(
                world,
                sm_ids::SEVEN_SIGNS_THE_QUEST_EVENT_PERIOD_HAS_BEGUN_VISIT_A_PRIEST_OF_DAWN_OR_PRIESTESS_OF_DUSK_TO_PARTICIPATE_IN_THE_EVENT,
            );
        }
        Period::Competition => {
            world.seven_signs.period = Period::Results;
            broadcast_message(
                world,
                sm_ids::SEVEN_SIGNS_THE_QUEST_EVENT_PERIOD_HAS_ENDED_THE_NEXT_QUEST_EVENT_WILL_START_IN_ONE_WEEK,
            );
            let winner = world.seven_signs.leading_cabal();
            festival::close_all_rooms(world);
            festival::reward_highest_ranked(world);
            festival::pools::move_fees_to_won_ranges(world, winner);
            update_seal_owners(world);
            match winner {
                Cabal::Dawn => {
                    broadcast_message(world, sm_ids::SEVEN_SIGNS_THE_LORDS_OF_DAWN_HAVE_WON)
                }
                Cabal::Dusk => broadcast_message(
                    world,
                    sm_ids::SEVEN_SIGNS_THE_REVOLUTIONARIES_OF_DUSK_HAVE_WON,
                ),
                Cabal::None => {}
            }
            world.seven_signs.previous_winner = winner;
        }
        Period::Results => {
            world.seven_signs.period = Period::SealValidation;
            log_seals(&world.seven_signs);
            grant_strife_skills_to_all(world);
            broadcast_message(
                world,
                sm_ids::SEVEN_SIGNS_THE_SEAL_VALIDATION_PERIOD_HAS_BEGUN,
            );
            let winner = world.seven_signs.previous_winner;
            info!(
                "SevenSigns: The {} have won the competition with {} points!",
                winner.name(),
                world.seven_signs.total_score(winner)
            );
        }
        Period::SealValidation => {
            world.seven_signs.period = Period::Recruiting;
            broadcast_message(
                world,
                sm_ids::SEVEN_SIGNS_THE_SEAL_VALIDATION_PERIOD_HAS_ENDED,
            );
            remove_strife_skills_from_all(world);
            start_new_cycle(&mut world.seven_signs);
            festival::reset(world);
        }
    }
    save_all_players(world);
    save_status(world);
    dungeons::send_losers_out(world);
    spawns::update(world);
    info!(
        "SevenSigns: The {} period has begun!",
        world.seven_signs.period.name()
    );
    let from_ms = world.seven_signs.next_period_change_ms;
    world.seven_signs.next_period_change_ms =
        next_period_change_ms(world.seven_signs.period, from_ms);
    let delay_ms = world.seven_signs.next_period_change_ms - world.now_millis();
    schedule_period_change(world, delay_ms);
}

/// Java `resetPlayerData`, `resetSeals` and the score reset of a new cycle.
/// Stones and Ancient Adena not yet collected stay.
fn start_new_cycle(state: &mut SevenSignsState) {
    for player in state.players.values_mut() {
        player.cabal = Cabal::None;
        player.seal = 0;
        player.contribution_score = 0;
    }
    state.dawn_seal_votes = [0; 3];
    state.dusk_seal_votes = [0; 3];
    state.current_cycle += 1;
    state.dawn_stone_score = 0;
    state.dusk_stone_score = 0;
    state.dawn_festival_score = 0;
    state.dusk_festival_score = 0;
}

/// Java `calcNewSealOwners`: settle each seal and announce every one a side
/// obtains.
fn update_seal_owners(world: &mut World) {
    for seal in Seal::ALL {
        let owner = world.seven_signs.new_seal_owner(seal);
        world.seven_signs.seal_owners[seal.index()] = owner;
        if seal == Seal::Strife {
            castles::validate_taxes(world, owner);
        }
        let message = match (seal, owner) {
            (_, Cabal::None) => continue,
            (Seal::Avarice, Cabal::Dawn) => {
                sm_ids::SEVEN_SIGNS_THE_LORDS_OF_DAWN_HAVE_OBTAINED_THE_SEAL_OF_AVARICE
            }
            (Seal::Avarice, Cabal::Dusk) => {
                sm_ids::SEVEN_SIGNS_THE_REVOLUTIONARIES_OF_DUSK_HAVE_OBTAINED_THE_SEAL_OF_AVARICE
            }
            (Seal::Gnosis, Cabal::Dawn) => {
                sm_ids::SEVEN_SIGNS_THE_LORDS_OF_DAWN_HAVE_OBTAINED_THE_SEAL_OF_GNOSIS
            }
            (Seal::Gnosis, Cabal::Dusk) => {
                sm_ids::SEVEN_SIGNS_THE_REVOLUTIONARIES_OF_DUSK_HAVE_OBTAINED_THE_SEAL_OF_GNOSIS
            }
            (Seal::Strife, Cabal::Dawn) => {
                sm_ids::SEVEN_SIGNS_THE_LORDS_OF_DAWN_HAVE_OBTAINED_THE_SEAL_OF_STRIFE
            }
            (Seal::Strife, Cabal::Dusk) => {
                sm_ids::SEVEN_SIGNS_THE_REVOLUTIONARIES_OF_DUSK_HAVE_OBTAINED_THE_SEAL_OF_STRIFE
            }
        };
        broadcast_message(world, message);
    }
}

fn log_seals(state: &SevenSignsState) {
    for seal in Seal::ALL {
        let owner = state.seal_owner(seal);
        if owner == Cabal::None {
            info!("SevenSigns: The {} remains unclaimed.", seal.name());
        } else if state.is_seal_validation() {
            info!(
                "SevenSigns: The {} have won the {}.",
                owner.name(),
                seal.name()
            );
        } else {
            info!(
                "SevenSigns: The {} is currently owned by {}.",
                seal.name(),
                owner.name()
            );
        }
    }
}

fn broadcast_message(world: &World, message: i16) {
    world.broadcast_to_all_online(&server_packets::system_message_with(message, &[]));
}

pub(super) fn online_players(world: &mut World) -> Vec<i32> {
    let mut ids = Vec::new();
    world
        .objects
        .for_each_mut::<&Player>(|p| ids.push(p.object_id));
    ids
}

/// Java `giveCPMult(getSealOwner(SEAL_STRIFE))` at the start of the seal
/// validation: every signed-up player gets The Victor of War when their side
/// holds the Seal of Strife, else The Vanquished of War. Kept from CT_0: with
/// the seal unclaimed, every signed-up player is "vanquished" until they log
/// in again.
fn grant_strife_skills_to_all(world: &mut World) {
    let strife_owner = world.seven_signs.seal_owner(Seal::Strife);
    for player in online_players(world) {
        let cabal = world.seven_signs.player_cabal(player);
        if cabal == Cabal::None {
            continue;
        }
        let skill_id = if cabal == strife_owner {
            THE_VICTOR_OF_WAR
        } else {
            THE_VANQUISHED_OF_WAR
        };
        set_strife_skill(world, player, Some(skill_id));
    }
}

/// Java `removeCPMult`.
fn remove_strife_skills_from_all(world: &mut World) {
    for player in online_players(world) {
        set_strife_skill(world, player, None);
    }
}

/// Give a player one of the two Seal of Strife skills, or take it away. The
/// skill is never stored, like Java's `addSkill(skill)` without saving it:
/// its stats are a hidden passive buff and the skill list shows it.
fn set_strife_skill(world: &mut World, player: i32, skill_id: Option<i32>) {
    let current = world
        .objects
        .get_component::<SealOfStrifeSkill>(&player)
        .map(|s| s.0);
    if current == skill_id {
        return;
    }
    if let Some(old) = current {
        crate::game_loop::skills::effects::handle_buff_expire(world, player, old);
        world.objects.remove_component::<SealOfStrifeSkill>(&player);
    }
    if let Some(new) = skill_id {
        world
            .objects
            .add_components(&player, SealOfStrifeSkill(new));
        let effects = world
            .data
            .skill_data
            .get(new, 1)
            .map(|s| s.stat_modifier_effects())
            .unwrap_or_default();
        if !effects.is_empty() {
            let buff = ActiveBuff::passive_pump(new, 1, effects);
            crate::game_loop::stats::context::with_stat_ctx(world, player, |ctx| ctx.apply(buff));
        }
    }
    crate::game_loop::skills::effects::recompute_max_vitals(world, player);
    crate::game_loop::character::player_info::broadcast_user_info(world, player);
    crate::game_loop::admin::refresh_skill_list(world, player);
}

/// The Seven Signs part of `EnterWorld`: the Seal of Strife skill during the
/// seal validation, then the period message after the welcome.
pub(crate) fn on_enter_world(world: &mut World, client_id: u32, player: i32) {
    let state = &world.seven_signs;
    let strife_owner = state.seal_owner(Seal::Strife);
    let cabal = state.player_cabal(player);
    if state.is_seal_validation() && strife_owner != Cabal::None && cabal != Cabal::None {
        let skill_id = if cabal == strife_owner {
            THE_VICTOR_OF_WAR
        } else {
            THE_VANQUISHED_OF_WAR
        };
        set_strife_skill(world, player, Some(skill_id));
    }
    let message = match world.seven_signs.period {
        Period::Recruiting => sm_ids::SEVEN_SIGNS_PREPARATIONS_HAVE_BEGUN_FOR_THE_NEXT_QUEST_EVENT,
        Period::Competition => {
            sm_ids::SEVEN_SIGNS_THE_QUEST_EVENT_PERIOD_HAS_BEGUN_SPEAK_WITH_A_PRIEST_OF_DAWN_OR_DUSK_PRIESTESS_IF_YOU_WISH_TO_PARTICIPATE_IN_THE_EVENT
        }
        Period::Results => sm_ids::SEVEN_SIGNS_QUEST_EVENT_HAS_ENDED_RESULTS_ARE_BEING_TALLIED,
        Period::SealValidation => {
            sm_ids::SEVEN_SIGNS_THIS_IS_THE_SEAL_VALIDATION_PERIOD_A_NEW_QUEST_EVENT_PERIOD_BEGINS_NEXT_MONDAY
        }
    };
    helpers::send_to_client(
        world,
        client_id,
        server_packets::system_message_with(message, &[]),
    );
    dungeons::on_enter_world(world, player);
    rift::on_enter_world(world, player);
    festival::on_enter_world(world, player);
}

/// CT_0 `RequestSSQStatus`: the record page the client asks for. The
/// predictions page is refused once the competition is over.
pub(crate) fn handle_request_ssq_status(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(page) = commons::network::PacketReader::new(body).read_u8() else {
        return;
    };
    let Some(player) = helpers::player_of(world, client_id) else {
        return;
    };
    let state = &world.seven_signs;
    if (state.is_seal_validation() || state.is_results()) && page == 4 {
        return;
    }
    let packet = server_packets::ssq_status(state, &world.festival, player, page);
    helpers::send_to_client(world, client_id, packet);
}

/// The `SevenSignsRecord` item handler: open the record on its first page.
pub(crate) fn use_record(world: &World, client_id: u32, player: i32) {
    let packet = server_packets::ssq_status(&world.seven_signs, &world.festival, player, 1);
    helpers::send_to_client(world, client_id, packet);
}

/// The 30-minute status save (Java `DailyResetManager.onSave`).
pub(crate) fn handle_status_save(world: &mut World) {
    save_status(world);
    if world.seven_signs.loaded && !world.seven_signs.is_seal_validation() {
        festival::save(world);
    }
    let save_ticks = ms_to_ticks(STATUS_SAVE_INTERVAL_MS);
    world
        .scheduler
        .schedule(world.tick + save_ticks, ScheduledTask::SevenSignsStatusSave);
}

/// Java `saveSevenSignsStatus`.
pub(crate) fn save_status(world: &mut World) {
    if let Some(status) = status_row(world) {
        let _ = world.db.send(DbCommand::SaveSevenSignsStatus { status });
    }
}

/// The status row to save now, or `None` before the saved one was loaded.
fn status_row(world: &mut World) -> Option<entity::seven_signs_status::Model> {
    if !world.seven_signs.loaded {
        return None;
    }
    world.seven_signs.last_save_ms = world.now_millis();
    let state = &world.seven_signs;
    let [avarice_owner, gnosis_owner, strife_owner] = state.seal_owners.map(|c| c as i32);
    let [avarice_dawn_score, gnosis_dawn_score, strife_dawn_score] = state.dawn_seal_votes;
    let [avarice_dusk_score, gnosis_dusk_score, strife_dusk_score] = state.dusk_seal_votes;
    let [
        accumulated_bonus0,
        accumulated_bonus1,
        accumulated_bonus2,
        accumulated_bonus3,
        accumulated_bonus4,
    ] = state.festival_accumulated_bonus;
    Some(entity::seven_signs_status::Model {
        id: 0,
        current_cycle: state.current_cycle,
        festival_cycle: state.festival_cycle,
        active_period: state.period as i32,
        date: state.last_save_ms,
        previous_winner: state.previous_winner as i32,
        dawn_stone_score: state.dawn_stone_score,
        dawn_festival_score: state.dawn_festival_score,
        dusk_stone_score: state.dusk_stone_score,
        dusk_festival_score: state.dusk_festival_score,
        avarice_owner,
        gnosis_owner,
        strife_owner,
        avarice_dawn_score,
        gnosis_dawn_score,
        strife_dawn_score,
        avarice_dusk_score,
        gnosis_dusk_score,
        strife_dusk_score,
        accumulated_bonus0,
        accumulated_bonus1,
        accumulated_bonus2,
        accumulated_bonus3,
        accumulated_bonus4,
    })
}

/// Java `saveSevenSignsData()`: every player's row.
pub(crate) fn save_all_players(world: &World) {
    let players = world
        .seven_signs
        .players
        .iter()
        .map(|(&char_id, player)| player_row(char_id, player))
        .collect();
    let _ = world.db.send(DbCommand::SaveSevenSignsPlayers { players });
}

/// Java `saveSevenSignsData(objectId)`, run from `Player.store`.
pub(crate) fn save_player(world: &World, char_id: i32) {
    let Some(player) = world.seven_signs.players.get(&char_id) else {
        return;
    };
    let players = vec![player_row(char_id, player)];
    let _ = world.db.send(DbCommand::SaveSevenSignsPlayers { players });
}

/// Java `setPlayerInfo`'s INSERT, for a player signing up the first time.
pub(crate) fn insert_player(world: &World, char_id: i32) {
    let Some(player) = world.seven_signs.players.get(&char_id) else {
        return;
    };
    let player = player_row(char_id, player);
    let _ = world.db.send(DbCommand::InsertSevenSignsPlayer { player });
}

fn player_row(char_id: i32, player: &SignsPlayer) -> entity::seven_signs::Model {
    entity::seven_signs::Model {
        char_id,
        cabal: player.cabal.short_name().to_string(),
        seal: player.seal,
        red_stones: player.red_stones,
        green_stones: player.green_stones,
        blue_stones: player.blue_stones,
        ancient_adena_amount: player.ancient_adena_amount,
        contribution_score: player.contribution_score,
    }
}

/// `Shutdown`'s Seven Signs saves.
pub(crate) fn save_on_shutdown(world: &mut World) {
    if !world.seven_signs.loaded {
        return;
    }
    save_all_players(world);
    save_status(world);
    if !world.seven_signs.is_seal_validation() {
        festival::save(world);
    }
}
