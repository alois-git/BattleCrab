//! The weekly Fishing Championship: CT_0 `FishingChampionshipManager`. Every
//! caught fish gets a random length; the five longest of the week win, and
//! claim their reward from a Fisherman the week after.

use crate::db::DbCommand;
use crate::game_loop::helpers::{
    player_name_or_empty, send_sm_bare_to_player, send_sm_to_player, send_to_player,
};
use crate::game_loop::upkeep::global_vars;
use crate::network::server_packets::{self as sp, SmParam, sm_ids};
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;

const END_DATE_VAR: &str = "fishChampionshipEnd";
const HTML_DIR: &str = "data/html/fisherman/championship";
/// `showMidResult` refreshes the ranking at most once a minute.
const REFRESH_DELAY_MS: u64 = 60_000;
const RANKED_FISHERS: usize = 5;
const MILLIS_PER_DAY: i64 = 86_400_000;
const MILLIS_PER_HOUR: i64 = 3_600_000;

/// Java `FishingChampionshipManager.Fisher`.
#[derive(Debug, Clone, PartialEq)]
pub struct Fisher {
    pub name: String,
    pub length: f64,
    /// 0: this week's entry, 1: last week's winner, 2: rewarded.
    pub reward_type: i32,
}

/// The manager's state.
#[derive(Debug, Clone, Default)]
pub struct FishChampionship {
    pub end_date_ms: i64,
    /// This week's ranking (`_tmpPlayers`), at most five fishers.
    pub tmp_players: Vec<Fisher>,
    /// Last week's winners (`_winPlayers`), longest first.
    pub win_players: Vec<Fisher>,
    /// `_playersName` / `_fishLength`: this week's shown ranking.
    pub shown: Vec<(String, String)>,
    /// `_winPlayersName` / `_winFishLength`.
    pub shown_winners: Vec<(String, String)>,
    pub min_fish_length: f64,
    /// `_needRefresh` is true from this tick on.
    pub refresh_at_tick: u64,
    /// Tells the live `finishChamp` schedule from a replaced one.
    pub finish_seq: u64,
}

impl FishChampionship {
    fn need_refresh(&self, tick: u64) -> bool {
        tick >= self.refresh_at_tick
    }

    /// Java `recalculateMinLength`.
    fn recalculate_min_length(&mut self) {
        self.min_fish_length = self
            .tmp_players
            .iter()
            .map(|f| f.length)
            .fold(99999.0, f64::min);
    }

    /// Java `refreshResult`.
    fn refresh_result(&mut self, tick: u64) {
        self.refresh_at_tick = tick + ms_to_ticks(REFRESH_DELAY_MS);
        bubble_sort_by_length(&mut self.tmp_players);
        self.shown = shown_rows(&self.tmp_players);
    }

    /// Java `refreshWinResult`.
    fn refresh_win_result(&mut self) {
        bubble_sort_by_length(&mut self.win_players);
        self.shown_winners = shown_rows(&self.win_players);
    }

    /// Java `isWinner` (exact, case-sensitive).
    pub(crate) fn is_winner(&self, name: &str) -> bool {
        self.shown_winners.iter().any(|(n, _)| n == name)
    }
}

/// Java's longest-first bubble sort (stable for equal lengths).
fn bubble_sort_by_length(fishers: &mut [Fisher]) {
    let n = fishers.len();
    for _ in 0..n {
        for y in 0..n.saturating_sub(1) {
            if fishers[y].length < fishers[y + 1].length {
                fishers.swap(y, y + 1);
            }
        }
    }
}

fn shown_rows(fishers: &[Fisher]) -> Vec<(String, String)> {
    fishers
        .iter()
        .map(|f| (f.name.clone(), java_double(f.length)))
        .collect()
}

/// Java `Double.toString` for the lengths the championship produces (plain
/// decimals between 60 and 93): the shortest round-trip digits, with ".0"
/// on a whole number.
pub(crate) fn java_double(value: f64) -> String {
    let text = format!("{value}");
    if text.contains('.') || text.contains('e') || text.contains("inf") || text.contains("NaN") {
        text
    } else {
        format!("{text}.0")
    }
}

/// Java `setEndOfChamp` in UTC: minutes and seconds cleared (the
/// milliseconds kept), six days on, then Tuesday of that Sunday-first week
/// at 19:00.
pub(crate) fn next_end_of_champ(end_date_ms: i64) -> i64 {
    let day = end_date_ms.div_euclid(MILLIS_PER_DAY);
    let in_day = end_date_ms.rem_euclid(MILLIS_PER_DAY);
    let millis = in_day % 1000;
    let day = day + 6;
    // 1970-01-01 was a Thursday: day 0 is weekday 4 with Sunday as 0.
    let weekday = (day + 4).rem_euclid(7);
    let tuesday = day - weekday + 2;
    tuesday * MILLIS_PER_DAY + 19 * MILLIS_PER_HOUR + millis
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

/// The manager's constructor, run on the boot restore (Java builds it at
/// boot only when the championship is enabled).
pub(crate) fn on_loaded(world: &mut World, rows: Vec<(String, f64, i32)>) {
    if !world.cfg.general.alt_fish_championship_enabled {
        return;
    }
    let mut state = FishChampionship {
        end_date_ms: global_vars::get_i64(world, END_DATE_VAR, 0),
        ..FishChampionship::default()
    };
    for (name, length, rewarded) in rows {
        let fisher = Fisher {
            name,
            length,
            reward_type: rewarded,
        };
        if rewarded == 0 {
            state.tmp_players.push(fisher);
        } else if rewarded > 0 {
            state.win_players.push(fisher);
        }
    }
    state.refresh_win_result();
    state.recalculate_min_length();
    world.fish_championship = state;
    if world.fish_championship.end_date_ms <= world.now_millis() {
        world.fish_championship.end_date_ms = world.now_millis();
        finish_champ(world);
    } else {
        schedule_finish(world);
    }
}

/// A `finishChamp` task came due.
pub(crate) fn handle_finish(world: &mut World, seq: u64) {
    if seq != world.fish_championship.finish_seq {
        return;
    }
    finish_champ(world);
}

/// Java `finishChamp.run`: this week's fishers become the winners.
fn finish_champ(world: &mut World) {
    let state = &mut world.fish_championship;
    state.win_players = std::mem::take(&mut state.tmp_players)
        .into_iter()
        .map(|mut f| {
            f.reward_type = 1;
            f
        })
        .collect();
    state.refresh_win_result();
    state.end_date_ms = next_end_of_champ(state.end_date_ms);
    save(world);
    tracing::info!("FishingChampionshipManager: new event period start.");
    schedule_finish(world);
}

/// Java `FishingChampionshipManager.shutdown`: the end date and every row.
pub(crate) fn save(world: &mut World) {
    let state = &world.fish_championship;
    let end_date = state.end_date_ms;
    let rows: Vec<(String, f64, i32)> = state
        .win_players
        .iter()
        .map(|f| (f.name.clone(), f.length, f.reward_type))
        .chain(
            state
                .tmp_players
                .iter()
                .map(|f| (f.name.clone(), f.length, 0)),
        )
        .collect();
    global_vars::set(world, END_DATE_VAR, end_date);
    let _ = world.db.send(DbCommand::SaveFishingChampionship { rows });
}

/// Java `newFish(player, lureId)`: the catch's length, and the ranking.
pub(crate) fn new_fish(world: &mut World, player: i32, lure_id: i32) {
    if !world.cfg.general.alt_fish_championship_enabled {
        return;
    }
    let mut length = f64::from(world.roll(30) + 60) + f64::from(world.roll(1001)) / 1000.0;
    if (8484..=8486).contains(&lure_id) {
        length += f64::from(world.roll(3001)) / 1000.0;
    }
    send_sm_to_player(
        world,
        player,
        sm_ids::YOU_CAUGHT_A_FISH_S1_IN_LENGTH,
        &[SmParam::Text(java_double(length))],
    );
    let name = player_name_or_empty(world, player);
    let state = &mut world.fish_championship;
    if state.tmp_players.len() >= RANKED_FISHERS && state.min_fish_length >= length {
        return;
    }
    let registered = if let Some(fisher) = state
        .tmp_players
        .iter_mut()
        .find(|f| f.name.eq_ignore_ascii_case(&name))
    {
        // An entered fisher only improves their own length.
        if fisher.length < length {
            fisher.length = length;
            true
        } else {
            false
        }
    } else {
        if state.tmp_players.len() >= RANKED_FISHERS {
            // Java drops the first of the shortest entries.
            let mut min_index = None;
            let mut min_len = 99999.0;
            for (i, f) in state.tmp_players.iter().enumerate() {
                if f.length < min_len {
                    min_index = Some(i);
                    min_len = f.length;
                }
            }
            if let Some(i) = min_index {
                state.tmp_players.remove(i);
            }
        }
        state.tmp_players.push(Fisher {
            name,
            length,
            reward_type: 0,
        });
        true
    };
    if registered {
        state.recalculate_min_length();
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::BECAUSE_OF_THE_SIZE_OF_FISH_CAUGHT_YOU_WILL_BE_REGISTERED_IN_THE_RANKING,
        );
    }
}

fn read_page(world: &World, player: i32, file: &str) -> String {
    crate::data::htm_cache::read_htm_for(
        world,
        player,
        format!("{}{HTML_DIR}/{file}", world.data.root),
    )
    .unwrap_or_default()
}

/// The five ranking rows. Java starts its string at `null` and appends to
/// it, so the table opens with the text "null" (kept).
fn table(rows: &[(String, String)]) -> String {
    let mut table = String::from("null");
    for x in 1..=RANKED_FISHERS {
        let (name, length) = rows
            .get(x - 1)
            .map_or(("None", "0"), |(n, l)| (n.as_str(), l.as_str()));
        table.push_str(&format!(
            "<tr><td width=70 align=center>{x}</td><td width=110 align=center>{name}</td><td width=80 align=center>{length}</td></tr>"
        ));
    }
    table
}

fn fill_prizes(world: &World, html: String) -> String {
    let g = &world.cfg.general;
    let item_name = world
        .data
        .item_data
        .get(g.alt_fish_championship_reward_item)
        .map(|t| t.name.clone())
        .unwrap_or_default();
    let r = g.alt_fish_championship_rewards;
    html.replace("%prizeItem%", &item_name)
        .replace("%prizeFirst%", &r[0].to_string())
        .replace("%prizeTwo%", &r[1].to_string())
        .replace("%prizeThree%", &r[2].to_string())
        .replace("%prizeFour%", &r[3].to_string())
        .replace("%prizeFive%", &r[4].to_string())
}

/// Java `showMidResult` (`RequestExFishRanking` and the Fisherman): the
/// first look in a minute only refreshes the ranking.
pub(crate) fn show_mid_result(world: &mut World, player: i32) {
    let tick = world.tick;
    if world.fish_championship.need_refresh(tick) {
        let html = read_page(world, player, "fish_event003.htm");
        send_to_player(world, player, sp::npc_html_message(0, &html));
        world.fish_championship.refresh_result(tick);
        return;
    }
    let html = read_page(world, player, "fish_event002.htm")
        .replace("%TABLE%", &table(&world.fish_championship.shown));
    let html = fill_prizes(world, html);
    send_to_player(world, player, sp::npc_html_message(0, &html));
}

/// Java `showChampScreen`: last week's winners. The page is sent with no
/// NPC object id (Java's bare `NpcHtmlMessage()`), only `%objectId%` names
/// the Fisherman.
pub(crate) fn show_champ_screen(world: &mut World, player: i32, npc_oid: i32) {
    let remaining_min = (world.fish_championship.end_date_ms - world.now_millis()) / 60_000;
    let html = read_page(world, player, "fish_event001.htm")
        .replace("%TABLE%", &table(&world.fish_championship.shown_winners));
    let html = fill_prizes(world, html)
        .replace("%refresh%", &remaining_min.to_string())
        .replace("%objectId%", &npc_oid.to_string());
    send_to_player(world, player, sp::npc_html_message(0, &html));
}

/// Java `getReward`: a winner's prize, once.
pub(crate) fn get_reward(world: &mut World, player: i32) {
    let name = player_name_or_empty(world, player);
    let rewards = world.cfg.general.alt_fish_championship_rewards;
    let item = world.cfg.general.alt_fish_championship_reward_item;
    let mut grants = Vec::new();
    let state = &mut world.fish_championship;
    for fisher in &mut state.win_players {
        if !fisher.name.eq_ignore_ascii_case(&name) || fisher.reward_type == 2 {
            continue;
        }
        let mut reward_count = 0;
        for (x, (winner, _)) in state.shown_winners.iter().enumerate() {
            if winner.eq_ignore_ascii_case(&name) && x < RANKED_FISHERS {
                reward_count = rewards[x];
            }
        }
        fisher.reward_type = 2;
        if reward_count > 0 {
            grants.push(reward_count);
        }
    }
    for count in grants {
        // `addItem(REWARD, …, true)`: "You have obtained …".
        crate::game_loop::skills::effects::support::grant_and_notify(
            world,
            player,
            &[(item, i64::from(count), 0)],
        );
        let html = read_page(world, player, "fish_event_reward001.htm");
        send_to_player(world, player, sp::npc_html_message(0, &html));
    }
}
