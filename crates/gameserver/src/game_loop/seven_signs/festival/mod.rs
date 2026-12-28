//! The Festival of Darkness, as the official C4 server runs it.
//!
//! During the competition ten halls open every 20 minutes, one per side and
//! level range. A party pays its guide in seal stones and is brought into the
//! hall at once. Its leader receives blood offerings for the monsters it
//! kills and registers their number with the guide. The best scores bring the
//! side festival points and, if it wins, their parties a share of the fees.

mod clock;
mod entry;
pub(crate) mod guide;
mod memo;
pub(crate) mod monsters;
pub(crate) mod offerings;
pub(crate) mod pools;
mod records;
pub(crate) mod rooms;
mod run;
mod witch;

use std::collections::BTreeMap;

use models::entity;
use tracing::info;

use crate::db::DbCommand;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers;
use crate::model::Player;
use crate::model::festival::{
    BLOOD_OFFERING, FESTIVAL_COUNT, FestivalRecord, RoomKey, record_index,
};
use crate::model::seven_signs::Cabal;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

pub(crate) use run::close_all_rooms;

const UPDATE_INTERVAL_MS: i64 = 1_000;

/// The highest level a festival accepts.
fn level_limit(festival_id: usize) -> Option<i32> {
    [Some(31), Some(42), Some(53), Some(64), None][festival_id]
}

pub(crate) fn start_at_boot(world: &mut World) {
    schedule_update(world);
}

fn schedule_update(world: &mut World) {
    let ticks = crate::scheduler::ms_to_ticks(UPDATE_INTERVAL_MS);
    world.scheduler.schedule(world.tick + ticks, ScheduledTask::FestivalUpdate);
}

pub(crate) fn handle_scheduled_update(world: &mut World) {
    schedule_update(world);
    update(world);
}

/// Runs the clock and the open halls. Called every second.
pub(crate) fn update(world: &mut World) {
    if world.seven_signs.is_competition() {
        clock::check(world);
        run::update_all_rooms(world);
    } else {
        world.festival.last_clock_minute = None;
        close_all_rooms(world);
    }
}

fn is_in_hall(world: &World, player: i32, key: RoomKey) -> bool {
    rooms::room_around(world, player) == Some(key)
}

pub(crate) fn is_inside_a_hall(world: &World, player: i32) -> bool {
    rooms::room_around(world, player).is_some()
}

/// Nobody can log in inside a hall: he appears beside its guide.
pub(crate) fn on_enter_world(world: &mut World, player: i32) {
    if let Some(key) = rooms::room_around(world, player) {
        run::send_out(world, key, player);
    }
}

// --- offerings and seal stones ------------------------------------------------------

pub(crate) fn remove_offerings(world: &mut World, player: i32) {
    let count = inventory::count_of(world, player, BLOOD_OFFERING);
    if count == 0 {
        return;
    }
    if let Some(client_id) = helpers::client_for_player(world, player)
        && inventory::take_items(world, client_id, player, BLOOD_OFFERING, count)
    {
        send_disappeared(world, player, BLOOD_OFFERING, count);
    }
}

/// A player who goes back to his village loses what he brought out of the
/// festival.
pub(crate) fn forget_festival(world: &mut World, player: i32) {
    remove_offerings(world, player);
    memo::remove(world, player);
}

fn send_disappeared(world: &World, player: i32, item_id: i32, count: i64) {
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

// --- loading and saving --------------------------------------------------------------

fn join_ids(ids: &[i32]) -> String {
    let texts: Vec<String> = ids.iter().map(i32::to_string).collect();
    texts.join(",")
}

fn parse_ids(text: &str) -> Vec<i32> {
    text.split(',').filter_map(|id| id.parse().ok()).collect()
}

/// Takes in the saved records. The fees come with the Seven Signs status row.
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
            member_ids: parse_ids(&row.member_ids),
            claimed_ids: parse_ids(&row.claimed_ids),
            elapsed_seconds: row.elapsed_seconds,
        };
        state
            .records
            .entry(row.cycle)
            .or_default()
            .insert(record_index(cabal, festival_id), record);
    }
    state.signs_cycle = world.seven_signs.current_cycle;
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

fn record_row(record: &FestivalRecord) -> entity::seven_signs_festival::Model {
    entity::seven_signs_festival::Model {
        festival_id: record.festival_id as i32,
        cabal: record.cabal.short_name().to_string(),
        cycle: record.cycle,
        date: record.date_ms,
        score: record.score as i32,
        members: record.members.clone(),
        member_ids: join_ids(&record.member_ids),
        claimed_ids: join_ids(&record.claimed_ids),
        elapsed_seconds: record.elapsed_seconds,
    }
}

/// Saves every record of every cycle.
pub(crate) fn save(world: &World) {
    let records = world.festival.records.values().flat_map(|cycle| cycle.values());
    let rows = records.map(record_row).collect();
    let _ = world.db.send(DbCommand::SaveSevenSignsFestival { rows });
}

/// Saves these players with the fees and the changed records, all or nothing.
/// Whatever a festival takes or gives must go through here.
fn store_players_with_festival(world: &mut World, players: &[i32], changed_records: &[RoomKey]) {
    let Some(status) = super::status_row(world) else {
        return;
    };
    let mut saves = Vec::new();
    for &player in players {
        saves.extend(crate::game_loop::net::player_save_with_items(world, player));
    }
    let records = changed_records
        .iter()
        .map(|key| record_row(&world.festival.highest_record(key.side, key.festival_id)))
        .collect();
    let _ = world.db.send(DbCommand::StorePlayersWithFestival { saves, records, status });
}

/// A new Seven Signs cycle: no records, no fees, no offerings.
pub(crate) fn reset(world: &mut World) {
    world.seven_signs.festival_cycle = 0;
    world.seven_signs.festival_accumulated_bonus = [0; FESTIVAL_COUNT];
    let state = &mut world.festival;
    state.signs_cycle = world.seven_signs.current_cycle;
    let blank = blank_records(state.signs_cycle);
    state.records.insert(state.signs_cycle, blank);
    save(world);
    for player in super::online_players(world) {
        forget_festival(world, player);
    }
    info!("Festival of Darkness: ready for the next competition period.");
}

// --- clan reputation ------------------------------------------------------------------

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
