//! The links on the pages of the festival guides and witches.

use super::entry::{self, Refusal};
use super::{clock, pools, records, rooms, witch};
use crate::game_loop::helpers;
use crate::game_loop::helpers::send_npc_html;
use crate::model::festival::{FESTIVAL_COUNT, FestivalRecord, RoomKey, festival_name};
use crate::model::seven_signs::{BLUE_SEAL_STONE, Cabal, GREEN_SEAL_STONE, RED_SEAL_STONE};
use crate::network::server_packets;
use crate::world::World;

const HTML_DIR: &str = "data/html/seven_signs/festival/";
/// The pages a link can ask for by name.
const FREE_PAGES: [&str; 6] = [
    "about",
    "rules",
    "bonus_rules",
    "requirements",
    "return_to_village",
    "bonus_only_in_seal_validation",
];

pub(crate) fn is_festival_link(verb: &str) -> bool {
    verb == "Festival"
}

/// Answers `Festival <choice> [argument]`. Returns false when the NPC or the
/// choice has nothing to do with the festival.
pub(crate) fn npc_bypass(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc: i32,
    command: &str,
) -> bool {
    let Some(key) = rooms::room_of_npc(world, npc) else {
        return false;
    };
    let mut words = command.split(' ').skip(1);
    let choice = words.next().unwrap_or("");
    let argument = words.next().unwrap_or("");
    if rooms::guide_of(world, key) != Some(npc) {
        return witch::answer(world, key, npc, client_id, player, choice);
    }
    let stone_id = argument.parse().unwrap_or(0);
    let page = match choice {
        "Page" if FREE_PAGES.contains(&argument) => Some(argument),
        "Participate" => {
            let answer = entry::check_time(world).map(|()| "fee");
            refused_or(world, key, npc, client_id, player, answer)
        }
        "Pay" => {
            let answer = entry::check_party(world, key, player);
            if answer.is_ok() {
                show_teleport_page(world, key, npc, client_id, player, stone_id);
                return true;
            }
            refused_or(world, key, npc, client_id, player, answer.map(|()| ""))
        }
        "Teleport" => {
            if let Err(refusal) = entry::enter(world, key, client_id, player, stone_id) {
                refused_or(world, key, npc, client_id, player, Err(refusal))
            } else {
                None
            }
        }
        "Register" => records::register(world, key, npc, player),
        "RiftParty" => records::take_party_to_the_rift(world, player),
        "RiftFragments" => records::give_fragments(world, player),
        "Claim" => Some(pools::claim(world, key, client_id, player)),
        "HighScores" => Some("high_scores"),
        "Statistics" => Some("statistics"),
        "Fees" => Some("collected_fees"),
        _ => return false,
    };
    if let Some(page) = page {
        show_page(world, key, npc, client_id, player, page);
    } else {
        helpers::send_action_failed(world, client_id);
    }
    true
}

/// The page to show, unless the refusal has already been told in another way.
fn refused_or(
    world: &World,
    key: RoomKey,
    npc: i32,
    client_id: u32,
    player: i32,
    answer: Result<&'static str, Refusal>,
) -> Option<&'static str> {
    match answer {
        Ok(page) | Err(Refusal::Page(page)) => Some(page),
        Err(Refusal::PageAbout(page, member)) => {
            let name = helpers::player_name_or_empty(world, member);
            let html = render_page(world, key, npc, player, page).replace("%name%", &name);
            send_npc_html(world, client_id, npc, &html);
            None
        }
        Err(Refusal::TooHeavy) => {
            entry::send_too_heavy(world, player);
            None
        }
    }
}

fn show_teleport_page(
    world: &World,
    key: RoomKey,
    npc: i32,
    client_id: u32,
    player: i32,
    stone_id: i32,
) {
    let html = render_page(world, key, npc, player, "teleport")
        .replace("%stoneId%", &stone_id.to_string());
    send_npc_html(world, client_id, npc, &html);
    helpers::send_action_failed(world, client_id);
}

pub(super) fn show_page(
    world: &World,
    key: RoomKey,
    npc: i32,
    client_id: u32,
    player: i32,
    page: &str,
) {
    let html = render_page(world, key, npc, player, page);
    send_npc_html(world, client_id, npc, &html);
    helpers::send_to_client(world, client_id, server_packets::action_failed());
}

fn render_page(world: &World, key: RoomKey, npc: i32, player: i32, page: &str) -> String {
    let path = format!("{}{HTML_DIR}{page}.htm", world.data.root);
    let html = crate::data::htm_cache::read_htm_for(world, player, path)
        .unwrap_or_else(|| format!("<html><body>Missing page:<br>{HTML_DIR}{page}.htm</body></html>"))
        .replace("%objectId%", &npc.to_string())
        .replace("%minPartyMembers%", &world.cfg.feature.festival_min_players.to_string());
    match page {
        "level_too_high" => {
            let lowest_refused_level = super::level_limit(key.festival_id).unwrap_or(0) + 1;
            html.replace("%lowestRefusedLevel%", &lowest_refused_level.to_string())
        }
        "fee" => {
            let [blue, green, red] = entry::fee_in_stones(key.festival_id);
            html.replace("%blueStones%", &blue.to_string())
                .replace("%greenStones%", &green.to_string())
                .replace("%redStones%", &red.to_string())
                .replace("%blueStoneId%", &BLUE_SEAL_STONE.to_string())
                .replace("%greenStoneId%", &GREEN_SEAL_STONE.to_string())
                .replace("%redStoneId%", &RED_SEAL_STONE.to_string())
        }
        "high_scores" => {
            let festival = &world.festival;
            let dawn = festival.highest_record(Cabal::Dawn, key.festival_id);
            let dusk = festival.highest_record(Cabal::Dusk, key.festival_id);
            let best_ever = festival.overall_highest_record(key.festival_id);
            html.replace("%festival%", festival_name(key.festival_id))
                .replace("%dawnRecord%", &describe_record(Some(&dawn)))
                .replace("%duskRecord%", &describe_record(Some(&dusk)))
                .replace("%bestSide%", best_ever.map_or("None", |record| record.cabal.name()))
                .replace("%bestRecord%", &describe_record(best_ever))
        }
        "statistics" => html.replace("%statistics%", &statistics_rows(world)),
        "collected_fees" => html.replace("%fees%", &fee_rows(world)),
        _ => html,
    }
}

/// The line under a guide's greeting that says when parties can enter.
pub(crate) fn next_registration_text(world: &World) -> String {
    let text = match clock::registration(world) {
        clock::Registration::Open => "You can take part in the festival now.".to_string(),
        clock::Registration::OpensInMinutes(minutes) => {
            format!("Registration for the next festival begins in {minutes} minute(s).")
        }
        clock::Registration::Closed if world.seven_signs.is_seal_validation() => {
            "This is the Seal Validation period. Festivals will resume next week.".to_string()
        }
        clock::Registration::Closed => {
            "The next festival will be held in the next competition period.".to_string()
        }
    };
    format!("<font color=\"FF0000\">{text}</font>")
}

/// `year/month/day` in UTC, like the period changes.
fn record_date(millis: i64) -> String {
    const MS_PER_DAY: i64 = 86_400_000;
    // Howard Hinnant's days-to-civil conversion.
    let days = millis.div_euclid(MS_PER_DAY) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year}/{month}/{day}")
}

fn describe_record(record: Option<&FestivalRecord>) -> String {
    match record.filter(|record| record.score > 0) {
        Some(record) => format!(
            "{}. Score {}<br1>{}",
            record_date(record.date_ms),
            record.score,
            record.members.replace(',', ", ")
        ),
        None => "No record exists.".to_string(),
    }
}

fn statistics_rows(world: &World) -> String {
    let row = |festival_id: usize| {
        let score_of = |side| world.festival.highest_record(side, festival_id).score;
        let leader = match records::leading_side(world, festival_id) {
            Cabal::None => "None",
            side => side.name(),
        };
        format!(
            "<tr><td width=90>{}</td><td width=50 align=right>{}</td><td width=50 align=right>{}</td><td width=80 align=center>{leader}</td></tr>",
            festival_name(festival_id),
            score_of(Cabal::Dusk),
            score_of(Cabal::Dawn),
        )
    };
    (0..FESTIVAL_COUNT).map(row).collect()
}

fn fee_rows(world: &World) -> String {
    let row = |festival_id: usize| {
        format!(
            "<tr><td width=120 align=center>{}</td><td width=150 align=center>{}</td></tr>",
            festival_name(festival_id),
            world.seven_signs.festival_accumulated_bonus[festival_id]
        )
    };
    (0..FESTIVAL_COUNT).map(row).collect()
}
