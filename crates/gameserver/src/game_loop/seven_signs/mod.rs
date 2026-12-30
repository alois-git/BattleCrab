//! The Seven Signs: one week of competition between Dawn and Dusk, then one week in which
//! the winner keeps the seals. Both end on Monday at 18:00, with a pause of 15 minutes in
//! between. The state is in [`crate::model::seven_signs`].

pub(crate) mod castles;
pub(crate) mod dungeons;
pub(crate) mod festival;
pub(crate) mod npc_pages;
pub(crate) mod priests;
pub(crate) mod rift;
pub(crate) mod spawns;

use crate::db::DbCommand;
use crate::game_loop::helpers;
use crate::game_loop::time::{local_weekday, utc_from_wall_clock, wall_clock};
use crate::model::Player;
use crate::model::clan::Clan;
use crate::model::components::skills::SealOfStrifeSkill;
use crate::model::seven_signs::{Cabal, Period, Seal, SevenSignsState, SignsPlayer, StoneCounts};
use crate::model::skill::active_buff::ActiveBuff;
use crate::network::server_packets::sm_ids;
use crate::network::server_packets::{self, SignsSky};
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
/// Day of week with 0 = Sunday.
const MONDAY: i64 = 1;
/// The length of the two short periods.
const MINOR_PERIOD_MS: i64 = 15 * MS_PER_MINUTE;
const STATUS_SAVE_INTERVAL_MS: i64 = 30 * MS_PER_MINUTE;

/// The passive skills members get while a side holds the Seal of Strife:
/// +10% max CP for its members, -10% for the other side's.
const THE_VICTOR_OF_WAR: i32 = 5074;
const THE_VANQUISHED_OF_WAR: i32 = 5075;

const DAWN_WON_MUSIC: &str = "SSQ_Dawn_01";
const DUSK_WON_MUSIC: &str = "SSQ_Dusk_01";
const PERIOD_CHANGE_MUSIC: &str = "SSQ_Neutral_01";

/// Restores the state from the database.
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
                dawn_stones: StoneCounts {
                    red: row.dawn_red_stones,
                    green: row.dawn_green_stones,
                    blue: row.dawn_blue_stones,
                },
                dusk_stones: StoneCounts {
                    red: row.dusk_red_stones,
                    green: row.dusk_green_stones,
                    blue: row.dusk_blue_stones,
                },
                contribution_score: row.contribution_score,
                free_dawn_cycle: row.free_dawn_cycle,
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

/// Schedules the next change of the period. If one was missed while the server was down, it
/// happens at once.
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

/// Whether a change was missed: the last Monday at 18:00 for a long period, or 15 minutes
/// after the last save for a short one.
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
    let wall_ms = wall_clock(now_ms);
    let day_start = wall_ms - wall_ms.rem_euclid(MS_PER_DAY);
    let days_since_monday = (local_weekday(now_ms) - MONDAY).rem_euclid(7);
    let monday_evening =
        day_start - days_since_monday * MS_PER_DAY + PERIOD_START_HOUR * MS_PER_HOUR;
    utc_from_wall_clock(if monday_evening > wall_ms {
        monday_evening - MS_PER_WEEK
    } else {
        monday_evening
    })
}

/// When the current period ends: after 15 minutes for a short one, otherwise on the next
/// Monday at 18:00. Only the hour and the minute are set, so the seconds of `from_ms` stay.
pub(crate) fn next_period_change_ms(period: Period, from_ms: i64) -> i64 {
    if period.is_minor() {
        return from_ms + MINOR_PERIOD_MS;
    }
    let wall_ms = wall_clock(from_ms);
    let ms_of_day = wall_ms.rem_euclid(MS_PER_DAY);
    let day_start = wall_ms - ms_of_day;
    let days_after_monday = local_weekday(from_ms) - MONDAY;
    let mut days = if days_after_monday < 0 {
        -days_after_monday
    } else {
        7 - days_after_monday
    };
    if days == 7 && ms_of_day < PERIOD_START_HOUR * MS_PER_HOUR {
        days = 0;
    }
    utc_from_wall_clock(
        day_start
            + days * MS_PER_DAY
            + PERIOD_START_HOUR * MS_PER_HOUR
            + ms_of_day.rem_euclid(MS_PER_MINUTE),
    )
}

fn is_monday_before_period_start(now_ms: i64) -> bool {
    let ms_of_day = wall_clock(now_ms).rem_euclid(MS_PER_DAY);
    local_weekday(now_ms) == MONDAY && ms_of_day < PERIOD_START_HOUR * MS_PER_HOUR
}

fn schedule_period_change(world: &mut World, delay_ms: i64) {
    let fire_at = world.tick + ms_to_ticks(delay_ms.max(0)).max(1);
    world
        .scheduler
        .schedule(fire_at, ScheduledTask::SevenSignsPeriodChange);
}

/// Ends the current period and starts the next.
pub(crate) fn handle_period_change(world: &mut World) {
    let ended = world.seven_signs.period;
    match ended {
        Period::Recruiting => {
            world.seven_signs.period = Period::Competition;
            start_new_cycle(&mut world.seven_signs);
            festival::reset(world);
            let_castle_clans_join_dawn_for_free(world);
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
        }
    }
    let music = match (world.seven_signs.period, world.seven_signs.leading_cabal()) {
        (Period::SealValidation, Cabal::Dawn) => Some(DAWN_WON_MUSIC),
        (Period::SealValidation, Cabal::Dusk) => Some(DUSK_WON_MUSIC),
        (Period::SealValidation, Cabal::None) => None,
        _ => Some(PERIOD_CHANGE_MUSIC),
    };
    if let Some(music) = music {
        world.broadcast_to_all_online(&server_packets::play_music(music));
    }
    world.broadcast_to_all_online(&server_packets::signs_sky(sky(world)));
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

/// The members of the clans that own a castle, and of their allies, join Dawn for free in this
/// cycle and cannot join Dusk. Who enters or leaves such a clan later changes nothing.
fn let_castle_clans_join_dawn_for_free(world: &mut World) {
    let owners = || world.clans.values().filter(|clan| clan.castle_id > 0);
    let is_owner_or_ally = |clan: &Clan| {
        clan.castle_id > 0
            || (clan.ally_id != 0 && owners().any(|owner| owner.ally_id == clan.ally_id))
    };
    let member_ids: Vec<i32> = world
        .clans
        .values()
        .filter(|clan| is_owner_or_ally(clan))
        .flat_map(|clan| clan.members.iter().map(|member| member.char_id))
        .collect();
    let cycle = world.seven_signs.current_cycle;
    for char_id in member_ids {
        let is_new = !world.seven_signs.players.contains_key(&char_id);
        let player = world.seven_signs.players.entry(char_id).or_default();
        player.free_dawn_cycle = cycle;
        if is_new {
            insert_player(world, char_id);
        }
    }
}

/// During the seal validation the sky shows which side has won.
pub(crate) fn sky(world: &World) -> SignsSky {
    let state = &world.seven_signs;
    match state.leading_cabal() {
        Cabal::Dawn if state.is_seal_validation() => SignsSky::Dawn,
        Cabal::Dusk if state.is_seal_validation() => SignsSky::Dusk,
        _ => SignsSky::Regular,
    }
}

/// Starts a new cycle: all sides, seals and scores are reset. Stones and Ancient Adena that
/// were not collected stay.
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

/// Decides who owns each seal and announces it.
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

/// At the start of the seal validation, the side with the Seal of Strife gets The Victor of
/// War and the other side The Vanquished of War. Nobody gets anything if the seal has no
/// owner.
fn grant_strife_skills_to_all(world: &mut World) {
    let strife_owner = world.seven_signs.seal_owner(Seal::Strife);
    if strife_owner == Cabal::None {
        return;
    }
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

fn remove_strife_skills_from_all(world: &mut World) {
    for player in online_players(world) {
        set_strife_skill(world, player, None);
    }
}

/// Gives the player one of the two skills of the Seal of Strife, or takes them away. They
/// are never saved.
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

/// `RequestSSQStatus`: a page of the Seven Signs window. The predictions are not shown
/// after the competition.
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
    let ends_today = is_monday_before_period_start(world.now_millis());
    let packet = server_packets::ssq_status(state, &world.festival, player, page, ends_today);
    helpers::send_to_client(world, client_id, packet);
}

/// The `SevenSignsRecord` item handler: open the record on its first page.
pub(crate) fn use_record(world: &World, client_id: u32, player: i32) {
    let packet = server_packets::ssq_status(
        &world.seven_signs,
        &world.festival,
        player,
        1,
        is_monday_before_period_start(world.now_millis()),
    );
    helpers::send_to_client(world, client_id, packet);
}

/// Saves the state every 30 minutes.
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

pub(crate) fn save_all_players(world: &World) {
    let players = world
        .seven_signs
        .players
        .iter()
        .map(|(&char_id, player)| player_row(char_id, player))
        .collect();
    let _ = world.db.send(DbCommand::SaveSevenSignsPlayers { players });
}

pub(crate) fn save_player(world: &World, char_id: i32) {
    let Some(player) = world.seven_signs.players.get(&char_id) else {
        return;
    };
    let players = vec![player_row(char_id, player)];
    let _ = world.db.send(DbCommand::SaveSevenSignsPlayers { players });
}

/// Saves a player who signed up for the first time.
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
        dawn_red_stones: player.dawn_stones.red,
        dawn_green_stones: player.dawn_stones.green,
        dawn_blue_stones: player.dawn_stones.blue,
        dusk_red_stones: player.dusk_stones.red,
        dusk_green_stones: player.dusk_stones.green,
        dusk_blue_stones: player.dusk_stones.blue,
        contribution_score: player.contribution_score,
        free_dawn_cycle: player.free_dawn_cycle,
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
