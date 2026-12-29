//! The weekly Fishing Championship, as in aCis: some of the caught fish count, the
//! five longest of the week win, and their fishers claim the prizes from a
//! Fisherman in the week after.

use crate::data::interlude_fishing_data::Fish;
use crate::db::DbCommand;
use crate::game_loop::helpers::send_npc_html_to_player;
use crate::game_loop::helpers::{player_name_or_empty, send_sm_bare_to_player, send_sm_to_player};
use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_HOUR, utc_from_wall_clock, wall_clock};
use crate::game_loop::upkeep::global_vars;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

const END_DATE_VAR: &str = "fishChampionshipEnd";
const HTML_DIR: &str = "data/html/fisherman/championship";
const RANKED_FISH: usize = 5;
/// In thousandths of a centimetre.
const MIN_FISH_LENGTH: i32 = 60_000;
const END_HOUR: i64 = 12;

/// A ranked fish. One fisher can have several.
#[derive(Debug, Clone, PartialEq)]
pub struct Fisher {
    pub name: String,
    pub length: f64,
    /// 0: this week's entry, 1: last week's winner, 2: rewarded.
    pub reward_type: i32,
}

#[derive(Debug, Clone, Default)]
pub struct FishChampionship {
    pub end_date_ms: i64,
    /// The longest fish of this week, longest first. Of two equal fish, the one
    /// caught first is ahead.
    pub this_week: Vec<Fisher>,
    /// The winners of last week, longest first.
    pub winners: Vec<Fisher>,
    /// Tells the live end of the week from a replaced one.
    pub finish_seq: u64,
}

impl FishChampionship {
    pub(crate) fn is_winner(&self, name: &str) -> bool {
        self.winners
            .iter()
            .any(|f| f.name.eq_ignore_ascii_case(name))
    }

    /// Enters a fish. `false` when it is too short for the ranking.
    fn enter(&mut self, name: String, length: f64) -> bool {
        let place = self.this_week.partition_point(|f| f.length >= length);
        if place >= RANKED_FISH {
            return false;
        }
        let entry = Fisher {
            name,
            length,
            reward_type: 0,
        };
        self.this_week.insert(place, entry);
        self.this_week.truncate(RANKED_FISH);
        true
    }
}

/// The text of a length, which always shows a decimal: "75.0".
pub(crate) fn length_text(length: f64) -> String {
    format!("{length:?}")
}

/// The next Monday at 12:00 local time.
pub(crate) fn next_end_of_week(now_ms: i64) -> i64 {
    /// 1970-01-01 was a Thursday, so the first Monday was the 5th.
    const FIRST_MONDAY: i64 = 4 * MILLIS_PER_DAY;
    let first_end = FIRST_MONDAY + END_HOUR * MILLIS_PER_HOUR;
    let week = 7 * MILLIS_PER_DAY;
    let weeks_over = (wall_clock(now_ms) - first_end).div_euclid(week);
    utc_from_wall_clock(first_end + (weeks_over + 1) * week)
}

fn schedule_finish(world: &mut World) {
    let seq = world.next_request_seq();
    world.fish_championship.finish_seq = seq;
    let delay = world.fish_championship.end_date_ms - world.now_millis();
    crate::game_loop::time::schedule_in_ms(
        world,
        delay,
        ScheduledTask::FishingChampionshipFinish { seq },
    );
}

/// Takes over the saved championship. A week that ended while the server was down
/// is closed now.
pub(crate) fn on_loaded(world: &mut World, rows: Vec<(String, f64, i32)>) {
    if !world.cfg.general.alt_fish_championship_enabled {
        return;
    }
    let (mut this_week, mut winners): (Vec<Fisher>, Vec<Fisher>) = rows
        .into_iter()
        .map(|(name, length, reward_type)| Fisher {
            name,
            length,
            reward_type,
        })
        .partition(|fisher| fisher.reward_type == 0);
    for ranking in [&mut this_week, &mut winners] {
        ranking.sort_by(|a, b| b.length.total_cmp(&a.length));
    }
    world.fish_championship = FishChampionship {
        end_date_ms: global_vars::get_i64(world, END_DATE_VAR, 0),
        this_week,
        winners,
        finish_seq: 0,
    };
    if world.fish_championship.end_date_ms <= world.now_millis() {
        finish_week(world);
    } else {
        schedule_finish(world);
    }
}

pub(crate) fn handle_finish(world: &mut World, seq: u64) {
    if seq == world.fish_championship.finish_seq {
        finish_week(world);
    }
}

/// This week's best become the winners.
fn finish_week(world: &mut World) {
    let end_date_ms = next_end_of_week(world.now_millis());
    let state = &mut world.fish_championship;
    state.winners = std::mem::take(&mut state.this_week);
    for winner in &mut state.winners {
        winner.reward_type = 1;
    }
    state.end_date_ms = end_date_ms;
    save(world);
    tracing::info!("Fishing Championship: a new week starts.");
    schedule_finish(world);
}

pub(crate) fn save(world: &mut World) {
    let state = &world.fish_championship;
    let end_date = state.end_date_ms;
    let rows = std::iter::chain(&state.winners, &state.this_week)
        .map(|f| (f.name.clone(), f.length, f.reward_type))
        .collect();
    global_vars::set(world, END_DATE_VAR, end_date);
    let _ = world.db.send(DbCommand::SaveFishingChampionship { rows });
}

/// A fish was caught: it may count for the championship.
pub(crate) fn new_fish(world: &mut World, player: i32, lure_item_id: i32, fish: &Fish) {
    if !world.cfg.general.alt_fish_championship_enabled {
        return;
    }
    let (extra_percent, extra_length) = world
        .data
        .interlude_fishing
        .lure(lure_item_id)
        .map_or((0.0, 0), |lure| {
            (lure.extra_championship_percent, lure.extra_length)
        });
    if f64::from(world.roll(100)) >= fish.fish_length_rate + extra_percent {
        return;
    }
    let random_length = world.roll(fish.fish_max_length.max(1));
    let length = f64::from(MIN_FISH_LENGTH + random_length + extra_length) / 1000.0;
    let name = player_name_or_empty(world, player);
    if world.fish_championship.enter(name, length) {
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::BECAUSE_OF_THE_SIZE_OF_FISH_CAUGHT_YOU_WILL_BE_REGISTERED_IN_THE_RANKING,
        );
    }
    send_sm_to_player(
        world,
        player,
        sm_ids::YOU_CAUGHT_A_FISH_S1_IN_LENGTH,
        &[SmParam::Text(length_text(length))],
    );
}

fn read_page(world: &World, player: i32, file: &str) -> String {
    crate::data::htm_cache::read_htm_for(
        world,
        player,
        format!("{}{HTML_DIR}/{file}", world.data.root),
    )
    .unwrap_or_default()
}

/// The five rows of a ranking, empty ones included.
fn ranking_rows(ranking: &[Fisher]) -> String {
    (0..RANKED_FISH)
        .map(|index| {
            let place = index + 1;
            let (name, length) = ranking.get(index).map_or_else(Default::default, |fisher| {
                (fisher.name.as_str(), length_text(fisher.length))
            });
            format!(
                "<tr><td width=70 align=center>{place}</td><td width=110 align=center>{name}</td><td width=80 align=center>{length}</td></tr>"
            )
        })
        .collect()
}

fn ranking_page(world: &World, player: i32, file: &str, ranking: &[Fisher]) -> String {
    let general = &world.cfg.general;
    let minutes_left = (world.fish_championship.end_date_ms - world.now_millis()) / 60_000;
    let prize_item = world
        .data
        .item_data
        .get(general.alt_fish_championship_reward_item)
        .map_or("", |item| item.name.as_str());
    let mut html = read_page(world, player, file)
        .replace("%TABLE%", &ranking_rows(ranking))
        .replace("%refresh%", &minutes_left.to_string())
        .replace("%prizeItem%", prize_item);
    let places = ["First", "Two", "Three", "Four", "Five"];
    for (place, prize) in places.iter().zip(general.alt_fish_championship_rewards) {
        html = html.replace(&format!("%prize{place}%"), &prize.to_string());
    }
    html
}

/// The ranking of this week, behind the button of the fishing window.
pub(crate) fn show_this_week(world: &mut World, player: i32) {
    if !world.cfg.general.alt_fish_championship_enabled {
        return;
    }
    let ranking = &world.fish_championship.this_week;
    let html = ranking_page(world, player, "fish_event001.htm", ranking);
    send_npc_html_to_player(world, player, 0, &html);
}

/// The winners of last week, at a Fisherman.
pub(crate) fn show_winners(world: &mut World, player: i32, npc_oid: i32) {
    let winners = &world.fish_championship.winners;
    let html = if winners.is_empty() {
        read_page(world, player, "no_fish_event001.htm")
    } else {
        ranking_page(world, player, "fish_event002.htm", winners)
            .replace("%objectId%", &npc_oid.to_string())
    };
    send_npc_html_to_player(world, player, npc_oid, &html);
}

/// Pays a winner the prize of every place, once.
pub(crate) fn claim_prizes(world: &mut World, player: i32) {
    let name = player_name_or_empty(world, player);
    let prizes = world.cfg.general.alt_fish_championship_rewards;
    let prize_item = world.cfg.general.alt_fish_championship_reward_item;
    let mut prize_count = 0;
    for (winner, prize) in world.fish_championship.winners.iter_mut().zip(prizes) {
        if winner.reward_type != 2 && winner.name.eq_ignore_ascii_case(&name) {
            winner.reward_type = 2;
            prize_count += i64::from(prize);
        }
    }
    if prize_count > 0 {
        crate::game_loop::skills::effects::support::grant_and_notify(
            world,
            player,
            &[(prize_item, prize_count, 0)],
        );
        store_player_with_prize(world, player);
    }
    let html = read_page(world, player, "fish_event_reward001.htm");
    send_npc_html_to_player(world, player, 0, &html);
}

/// After a crash the prize must be there, and must not be claimed again.
fn store_player_with_prize(world: &mut World, player: i32) {
    if let Some(save) = crate::game_loop::net::player_save_with_items(world, player) {
        let save = Box::new(save);
        let _ = world.db.send(DbCommand::StorePlayer { save });
    }
    save(world);
}
