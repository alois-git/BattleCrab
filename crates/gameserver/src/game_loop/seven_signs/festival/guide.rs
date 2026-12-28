//! The festival guides and witches (CT_0 `FestivalGuide` and the `festival`
//! links of `handlers/bypass/npc/Festival`).

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_npc_html;
use crate::game_loop::helpers;
use crate::game_loop::party;
use crate::model::Player;
use crate::model::festival::{FESTIVAL_COUNT, OFFERING_ID, OFFERING_VALUE, festival_name};
use crate::model::npc::Npc;
use crate::model::seven_signs::{BLUE_SEAL_STONE, Cabal, GREEN_SEAL_STONE, RED_SEAL_STONE};
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

const HTML_DIR: &str = "data/html/seven_signs/festival/";

/// A guide's or witch's side, level range and entry fee in seal stones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Guide {
    pub cabal: Cabal,
    pub festival_id: usize,
    pub blue_stones: i64,
    pub green_stones: i64,
    pub red_stones: i64,
}

/// CT_0 `FestivalGuide`'s table: guides 31127..31131 and witches
/// 31132..31136 are Dawn's, 31137..31146 Dusk's.
pub(crate) fn guide_of(npc_id: i32) -> Option<Guide> {
    const FEES: [(i64, i64, i64); FESTIVAL_COUNT] = [
        (900, 540, 270),
        (1500, 900, 450),
        (3000, 1800, 900),
        (4500, 2700, 1350),
        (6000, 3600, 1800),
    ];
    let (cabal, offset) = match npc_id {
        31127..=31136 => (Cabal::Dawn, npc_id - 31127),
        31137..=31146 => (Cabal::Dusk, npc_id - 31137),
        _ => return None,
    };
    let festival_id = (offset % 5) as usize;
    let (blue_stones, green_stones, red_stones) = FEES[festival_id];
    Some(Guide {
        cabal,
        festival_id,
        blue_stones,
        green_stones,
        red_stones,
    })
}

impl Guide {
    /// Java `getStoneCount`.
    fn stones_needed(&self, stone_id: i32) -> i64 {
        match stone_id {
            BLUE_SEAL_STONE => self.blue_stones,
            GREEN_SEAL_STONE => self.green_stones,
            RED_SEAL_STONE => self.red_stones,
            _ => -1,
        }
    }
}

fn npc_guide(world: &World, npc: i32) -> Option<Guide> {
    let npc_id = world.objects.get_component::<Npc>(&npc)?.npc_id;
    let is_guide = world
        .data
        .npc_data
        .get(npc_id)
        .is_some_and(|t| t.type_name == "FestivalGuide");
    if is_guide { guide_of(npc_id) } else { None }
}

/// Whether a link is the festival handler's: CT_0 matches `festival` and
/// `festivaldesc` without regard to case.
pub(crate) fn is_festival_link(verb: &str) -> bool {
    verb.eq_ignore_ascii_case("festival") || verb.eq_ignore_ascii_case("festivaldesc")
}

struct Talk {
    guide: Guide,
    npc: i32,
    client_id: u32,
    player: i32,
}

/// Java `Festival.onCommand`. Returns false where CT_0 does.
pub(crate) fn npc_bypass(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc: i32,
    command: &str,
) -> bool {
    let Some(guide) = npc_guide(world, npc) else {
        return false;
    };
    let talk = Talk {
        guide,
        npc,
        client_id,
        player,
    };
    if command.to_lowercase().starts_with("festivaldesc") {
        let Some(value) = command.get(13..).and_then(|s| s.parse::<i32>().ok()) else {
            return false;
        };
        show_page(world, &talk, value, None, true);
        return true;
    }
    let Some(value) = command.get(9..10).and_then(|s| s.parse::<i32>().ok()) else {
        return false;
    };
    match value {
        1 => sign_up(world, &talk),
        2 => pay_stones(world, &talk, command),
        3 => register_score(world, &talk),
        4 => show_high_scores(world, &talk),
        8 => increase_challenge(world, &talk),
        9 => leave(world, &talk),
        0 => pay_bonus(world, &talk),
        _ => {
            show_page(world, &talk, value, None, false);
            true
        }
    }
}

fn sign_up(world: &mut World, talk: &Talk) -> bool {
    if world.seven_signs.is_seal_validation() {
        show_page(world, talk, 2, Some("a"), false);
        return true;
    }
    if world.festival.initialized {
        helpers::send_message_to_player(world, talk.player, FESTIVAL_RUNNING);
        return true;
    }
    let Some(members) = party::party_members(world, talk.player) else {
        show_page(world, talk, 2, Some("b"), false);
        return true;
    };
    if members.first() != Some(&talk.player) {
        show_page(world, talk, 2, Some("c"), false);
        return true;
    }
    if (members.len() as i32) < world.cfg.feature.festival_min_players {
        show_page(world, talk, 2, Some("b"), false);
        return true;
    }
    let max_level = super::max_level(world, talk.guide.festival_id);
    for &member in &members {
        if world.seven_signs.player_cabal(member) != talk.guide.cabal {
            let name = crate::game_loop::social::char_names::char_name_by_id(world, member);
            let text = format!("{name} does not belong to the cabal of this Oracle.");
            helpers::send_message_to_player(world, talk.player, &text);
            return true;
        }
        let level = helpers::level_of(world, member).unwrap_or(0);
        if level > max_level || max_class_skill_magic_level(world, member) > max_level {
            show_page(world, talk, 2, Some("d"), false);
            return true;
        }
    }
    if super::is_participant(world, talk.player) {
        super::set_participants(
            world,
            talk.guide.cabal,
            talk.guide.festival_id,
            Some(members),
        );
        show_page(world, talk, 2, Some("f"), false);
        return true;
    }
    if place_is_taken(world, talk) {
        helpers::send_message_to_player(world, talk.player, PLACE_TAKEN);
        return true;
    }
    show_page(world, talk, 1, None, false);
    true
}

/// CT_0 `getMaxClassSkillMagicLevel`: a class skill above the player's level
/// gives a de-levelled character away.
fn max_class_skill_magic_level(world: &World, player: i32) -> i32 {
    let Some(class_id) = world
        .objects
        .get_component::<Player>(&player)
        .map(|p| p.class_id)
    else {
        return 0;
    };
    let Some(book) = world
        .objects
        .get_component::<crate::model::components::skills::SkillBook>(&player)
    else {
        return 0;
    };
    book.0
        .iter()
        .filter(|&(&id, &level)| {
            world
                .data
                .skill_trees
                .skill_learn(class_id, id, level)
                .is_some()
        })
        .filter_map(|(&id, &level)| world.data.skill_data.get(id, level))
        .map(|skill| skill.magic_level)
        .max()
        .unwrap_or(0)
        .max(0)
}

const FESTIVAL_RUNNING: &str = "You cannot sign up while a festival is in progress.";
const PLACE_TAKEN: &str = "A party has already signed up for this festival.";

/// Whether a party has paid for this guide's side and level range.
fn place_is_taken(world: &World, talk: &Talk) -> bool {
    world
        .festival
        .participants(talk.guide.cabal)
        .get(&talk.guide.festival_id)
        .and_then(Option::as_ref)
        .is_some_and(|party| !party.is_empty())
}

/// The entry fee. CT_0 takes the stones before it looks for the party, so a
/// player without one pays and signs up an empty level range.
///
/// Unlike CT_0, a place already paid for, or a festival that started since the
/// fee page was opened, refuses the stones: CT_0 let the second party replace
/// the first, which lost both its place and its stones.
fn pay_stones(world: &mut World, talk: &Talk, command: &str) -> bool {
    let Some(stone_id) = command.get(11..).and_then(|s| s.parse::<i32>().ok()) else {
        return false;
    };
    let stones = talk.guide.stones_needed(stone_id);
    if stones <= 0 {
        return false;
    }
    let refusal = if world.festival.initialized {
        Some(FESTIVAL_RUNNING)
    } else if place_is_taken(world, talk) {
        Some(PLACE_TAKEN)
    } else {
        None
    };
    if let Some(message) = refusal {
        helpers::send_message_to_player(world, talk.player, message);
        return true;
    }
    if inventory::count_of(world, talk.player, stone_id) < stones
        || !inventory::take_items(world, talk.client_id, talk.player, stone_id, stones)
    {
        return false;
    }
    send_disappeared(world, talk.player, stone_id, stones);
    let party = party::party_members(world, talk.player);
    super::set_participants(world, talk.guide.cabal, talk.guide.festival_id, party);
    super::add_accumulated_bonus(world, talk.guide.festival_id, stone_id, stones);
    show_page(world, talk, 2, Some("e"), false);
    true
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

fn register_score(world: &mut World, talk: &Talk) -> bool {
    if world.seven_signs.is_seal_validation() {
        show_page(world, talk, 3, Some("a"), false);
        return true;
    }
    if world.festival.in_progress {
        helpers::send_message_to_player(
            world,
            talk.player,
            "You cannot register a score while a festival is in progress.",
        );
        return true;
    }
    if party::party_members(world, talk.player).is_none() {
        show_page(world, talk, 3, Some("b"), false);
        return true;
    }
    let previous = world
        .festival
        .previous(talk.guide.cabal)
        .get(&talk.guide.festival_id)
        .cloned()
        .flatten()
        .unwrap_or_default();
    if previous.first() != Some(&talk.player) {
        show_page(world, talk, 3, Some("b"), false);
        return true;
    }
    let offerings = inventory::count_of(world, talk.player, OFFERING_ID);
    if offerings == 0 {
        helpers::send_message_to_player(
            world,
            talk.player,
            "You do not have any blood offerings to contribute.",
        );
        return true;
    }
    let score = offerings * OFFERING_VALUE;
    if !inventory::take_items(world, talk.client_id, talk.player, OFFERING_ID, offerings) {
        return true;
    }
    let best = super::set_final_score(world, talk.guide.cabal, talk.guide.festival_id, score);
    helpers::send_to_player(
        world,
        talk.player,
        server_packets::system_message_with(
            sm_ids::YOUR_CONTRIBUTION_SCORE_IS_INCREASED_BY_S1,
            &[SmParam::Int(score as i32)],
        ),
    );
    show_page(world, talk, 3, Some(if best { "c" } else { "d" }), false);
    true
}

/// CT_0 `calculateDate`: `year/month/day` with the month counted from 0, so
/// 2026-12-22 shows as 2026/11/22. Server time is UTC, as for the period
/// changes.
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
    format!("{year}/{}/{day}", month - 1)
}

fn show_high_scores(world: &mut World, talk: &Talk) -> bool {
    let festival_id = talk.guide.festival_id;
    let dawn = world.festival.highest_record(Cabal::Dawn, festival_id);
    let dusk = world.festival.highest_record(Cabal::Dusk, festival_id);
    let overall = world.festival.overall_highest_record(festival_id).cloned();
    let mut html = String::from(
        "<html><body>Festival Guide:<br>These are the top scores of the week, for the ",
    );
    html.push_str(&format!("{} festival.<br>", festival_name(festival_id)));
    for (side, record) in [("Dawn", &dawn), ("Dusk", &dusk)] {
        if record.score > 0 {
            html.push_str(&format!(
                "{side}: {}. Score {}<br>{}<br>",
                record_date(record.date_ms),
                record.score,
                record.members
            ));
        } else {
            html.push_str(&format!("{side}: No record exists. Score 0<br>"));
        }
    }
    match overall.filter(|r| r.score > 0) {
        Some(record) => {
            let side = if record.cabal == Cabal::Dawn {
                "Children of Dawn"
            } else {
                "Children of Dusk"
            };
            html.push_str(&format!(
                "Consecutive top scores: {}. Score {}<br>Affilated side: {side}<br>{}<br>",
                record_date(record.date_ms),
                record.score,
                record.members
            ));
        }
        None => html.push_str("Consecutive top scores: No record exists. Score 0<br>"),
    }
    html.push_str(&format!(
        "<a action=\"bypass -h npc_{}_Chat 0\">Go back.</a></body></html>",
        talk.npc
    ));
    send_npc_html(world, talk.client_id, talk.npc, &html);
    true
}

fn increase_challenge(world: &mut World, talk: &Talk) -> bool {
    let Some(members) = party::party_members(world, talk.player) else {
        return true;
    };
    if !world.festival.in_progress {
        return true;
    }
    if members.first() != Some(&talk.player) {
        show_page(world, talk, 8, Some("a"), false);
        return true;
    }
    let increased = super::increase_challenge(world, talk.guide.cabal, talk.guide.festival_id);
    show_page(
        world,
        talk,
        8,
        Some(if increased { "b" } else { "c" }),
        false,
    );
    true
}

fn leave(world: &mut World, talk: &Talk) -> bool {
    let Some(members) = party::party_members(world, talk.player) else {
        return true;
    };
    if members.first() == Some(&talk.player) {
        super::update_participants(world, talk.player, None);
    } else if (members.len() as i32) > world.cfg.feature.festival_min_players {
        if let Some(party_id) = party::command_channel::party_id_of(world, talk.player) {
            party::remove_party_member(world, party_id, talk.player, party::LeaveType::Expelled);
        }
    } else {
        helpers::send_message_to_player(
            world,
            talk.player,
            "Only the party leader can leave a festival when a party has minimum number of members.",
        );
    }
    true
}

/// CT_0 takes the player's share out of the bonus pool and shows the "paid"
/// page, but never gives the Ancient Adena; kept as it is.
fn pay_bonus(world: &mut World, talk: &Talk) -> bool {
    if !world.seven_signs.is_seal_validation() {
        helpers::send_message_to_player(
            world,
            talk.player,
            "Bonuses cannot be paid during the competition period.",
        );
        return true;
    }
    let share = super::take_accumulated_bonus(world, talk.player);
    show_page(
        world,
        talk,
        0,
        Some(if share > 0 { "a" } else { "b" }),
        false,
    );
    true
}

/// Java `FestivalGuide.showChatWindow`.
fn show_page(world: &World, talk: &Talk, value: i32, suffix: Option<&str>, description: bool) {
    let prefix = if description { "desc_" } else { "festival_" };
    let file = format!("{prefix}{value}{}.htm", suffix.unwrap_or(""));
    let path = format!("{}{HTML_DIR}{file}", world.data.root);
    let mut html = crate::data::htm_cache::read_htm_for(world, talk.player, path)
        .unwrap_or_else(|| {
            format!("<html><body>My Text is missing:<br>{HTML_DIR}{file}</body></html>")
        })
        .replace("%objectId%", &talk.npc.to_string())
        .replace("%festivalType%", festival_name(talk.guide.festival_id))
        .replace(
            "%cycleMins%",
            &super::minutes_to_next_cycle(world).to_string(),
        );
    if !description && value == 2 && suffix == Some("b") {
        let min_players = world.cfg.feature.festival_min_players.to_string();
        html = html.replace("%minFestivalPartyMembers%", &min_players);
    }
    if value == 5 {
        html = html.replace("%statsTable%", &stats_table(world));
    }
    if value == 6 {
        html = html.replace("%bonusTable%", &bonus_table(world));
    }
    if value == 1 {
        html = html
            .replace("%blueStoneNeeded%", &talk.guide.blue_stones.to_string())
            .replace("%greenStoneNeeded%", &talk.guide.green_stones.to_string())
            .replace("%redStoneNeeded%", &talk.guide.red_stones.to_string());
    }
    send_npc_html(world, talk.client_id, talk.npc, &html);
    helpers::send_to_client(world, talk.client_id, server_packets::action_failed());
}

fn stats_table(world: &World) -> String {
    let mut table = String::new();
    for festival_id in 0..FESTIVAL_COUNT {
        let dawn = world
            .festival
            .highest_record(Cabal::Dawn, festival_id)
            .score;
        let dusk = world
            .festival
            .highest_record(Cabal::Dusk, festival_id)
            .score;
        let winner = if dawn > dusk {
            "Children of Dawn"
        } else if dawn == dusk {
            "None"
        } else {
            "Children of Dusk"
        };
        table.push_str(&format!(
            "<tr><td width=\"100\" align=\"center\">{}</td><td align=\"center\" width=\"35\">{dusk}</td><td align=\"center\" width=\"35\">{dawn}</td><td align=\"center\" width=\"130\">{winner}</td></tr>",
            festival_name(festival_id)
        ));
    }
    table
}

fn bonus_table(world: &World) -> String {
    let mut table = String::new();
    for festival_id in 0..FESTIVAL_COUNT {
        table.push_str(&format!(
            "<tr><td align=\"center\" width=\"150\">{}</td><td align=\"center\" width=\"150\">{}</td></tr>",
            festival_name(festival_id),
            world.seven_signs.festival_accumulated_bonus[festival_id]
        ));
    }
    table
}
