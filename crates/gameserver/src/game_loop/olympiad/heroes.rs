//! Heroes: the boot-loaded crown, login re-apply, `claim_hero`, the
//! season-end hero computation, the hero diary and the `ExHeroList` roll.

use super::HERO_ACTION_GAINED_HERO;
use super::HERO_ACTION_RAID_KILLED;
use super::HERO_SOCIAL_ACTION;
use super::MIN_MATCHES_TO_BE_CLASSED;
use super::calendar::month_start_ms;
use crate::db::DbCommand;
use crate::db::HeroRow;
use crate::game_loop::helpers::{send_npc_html, send_npc_html_unvalidated, send_to_client};
use crate::game_loop::net::broadcast;
use crate::game_loop::time::wall_clock;
use crate::model::Player;
use crate::model::olympiad::HeroFight;
use crate::network::server_packets as sp;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
/// Restores the heroes at boot, with the diaries and fights of the current ones.
pub(crate) fn apply_heroes_loaded(
    world: &mut World,
    heroes: Vec<HeroRow>,
    diary: Vec<(i32, i64, i8, i32)>,
    fights: Vec<models::entity::olympiad_fights::Model>,
) {
    world.olympiad.hero_counts = heroes.iter().map(|h| (h.char_id, h.count)).collect();
    let crowned: Vec<&HeroRow> = heroes.iter().filter(|h| h.played).collect();
    world.olympiad.heroes = crowned.iter().map(|h| (h.char_id, h.class_id)).collect();
    world.olympiad.claimed_heroes = crowned
        .iter()
        .filter(|h| h.claimed)
        .map(|h| h.char_id)
        .collect();
    world.olympiad.hero_info = crowned
        .iter()
        .map(|h| {
            (
                h.char_id,
                crate::model::olympiad::HeroInfo {
                    name: h.name.clone(),
                    clan_id: h.clan_id,
                    message: h.message.clone(),
                },
            )
        })
        .collect();
    world.olympiad.hero_diary.clear();
    world.olympiad.hero_fights.clear();
    let crowned_ids: Vec<i32> = crowned.iter().map(|h| h.char_id).collect();
    for char_id in crowned_ids {
        store_hero_records(world, char_id, &diary, &fights);
    }
    tracing::info!(
        "GameLoop: loaded {} Olympiad heroes, {} all time.",
        world.olympiad.heroes.len(),
        heroes.len()
    );
}

/// `DbEvent::HeroRecordsLoaded`: the claim's `loadFights` + `loadDiary`.
pub(crate) fn apply_hero_records_loaded(
    world: &mut World,
    char_id: i32,
    diary: Vec<(i32, i64, i8, i32)>,
    fights: Vec<models::entity::olympiad_fights::Model>,
) {
    store_hero_records(world, char_id, &diary, &fights);
}

/// Restores the diaries and fights of heroes. Only fights from before the first day of this
/// month are shown.
fn store_hero_records(
    world: &mut World,
    char_id: i32,
    diary: &[(i32, i64, i8, i32)],
    fights: &[models::entity::olympiad_fights::Model],
) {
    use crate::model::olympiad::DiaryEntry;
    let entries = diary
        .iter()
        .filter(|(id, ..)| *id == char_id)
        .map(|&(_, time, action, param)| DiaryEntry {
            time,
            action,
            param,
        })
        .collect();
    world.olympiad.hero_diary.insert(char_id, entries);
    let before = month_start_ms(commons::util::now_millis());
    let hero_fights = fights
        .iter()
        .filter(|f| f.start < before)
        .filter_map(|f| hero_fight(char_id, f))
        .collect();
    world.olympiad.hero_fights.insert(char_id, hero_fights);
}

/// One `olympiad_fights` row seen from `char_id`'s side (`loadFights`):
/// `winner` 1 is a victory for the first fighter, 2 for the second, 0 a draw.
fn hero_fight(char_id: i32, f: &models::entity::olympiad_fights::Model) -> Option<HeroFight> {
    use crate::model::olympiad::FightResult;
    let (opponent_id, opponent_class, won, lost) = if f.char_one_id == char_id {
        (f.char_two_id, f.char_two_class, 1, 2)
    } else if f.char_two_id == char_id {
        (f.char_one_id, f.char_one_class, 2, 1)
    } else {
        return None;
    };
    let result = match f.winner {
        0 => FightResult::Draw,
        w if w == won => FightResult::Victory,
        w if w == lost => FightResult::Loss,
        _ => return None,
    };
    Some(HeroFight {
        opponent_id,
        opponent_class,
        start_ms: f.start,
        duration_ms: f.time,
        classed: f.classed != 0,
        result,
    })
}

/// Adds an entry to a hero's diary, in the database and in memory if it is loaded.
pub(crate) fn add_diary_entry(world: &mut World, char_id: i32, action: i32, param: i32) {
    let time = commons::util::now_millis();
    let _ = world.db.send(DbCommand::SaveHeroDiary {
        char_id,
        time,
        action,
        param,
    });
    if let Some(list) = world.olympiad.hero_diary.get_mut(&char_id) {
        list.push(crate::model::olympiad::DiaryEntry {
            time,
            action: action as i8,
            param,
        });
    }
}

/// A raid boss died. All nobles in the party of the killer get an entry in their diary.
pub(crate) fn record_raid_kill(world: &mut World, npc_id: i32, killer_oid: i32) {
    let members = crate::game_loop::party::group_or_self(world, killer_oid);
    for member in members {
        if world
            .objects
            .get_component::<Player>(&member)
            .is_some_and(|p| p.is_noble)
        {
            add_diary_entry(world, member, HERO_ACTION_RAID_KILLED, npc_id);
        }
    }
}

/// Gives a hero the status at login. A hero who has not collected it at the monument yet
/// does not get it.
pub(crate) fn on_enter_world(world: &mut World, object_id: i32) {
    if world.olympiad.is_hero(object_id) {
        crate::game_loop::admin::hero::set_hero(world, object_id, true);
    }
}

/// A clan needs this level to get the `HeroPoints` when a member becomes a hero.
const HERO_POINTS_MIN_CLAN_LEVEL: i32 = 5;

pub(crate) fn claim_hero(world: &mut World, object_id: i32) {
    world.olympiad.claimed_heroes.insert(object_id);
    let _ = world.db.send(DbCommand::ClaimHero { char_id: object_id });

    let (clan_id, name) = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| (p.clan_id, p.name.clone()))
        .unwrap_or((0, String::new()));
    let points = world.cfg.feature.hero_points;
    if clan_id != 0
        && world
            .clans
            .get(&clan_id)
            .is_some_and(|c| c.level >= HERO_POINTS_MIN_CLAN_LEVEL)
    {
        crate::game_loop::clans::add_clan_reputation(world, clan_id, points);
        let sm = sp::system_message_with(
            sm_ids::CLAN_MEMBER_S1_WAS_NAMED_A_HERO_2S_POINTS_HAVE_BEEN_ADDED_TO_YOUR_CLAN_S_REPUTATION_SCORE,
            &[SmParam::Text(name), SmParam::Int(points)],
        );
        for member in crate::game_loop::clans::online_members(world, clan_id) {
            crate::game_loop::helpers::send_to_player(world, member, sm.clone());
        }
    }

    crate::game_loop::admin::hero::set_hero(world, object_id, true);
    // The animation for a new hero.
    broadcast::broadcast_including_self(
        world,
        object_id,
        &sp::social_action(object_id, HERO_SOCIAL_ACTION),
    );
    crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
    // Adds the entry for becoming a hero, then loads the diary and the fights. The hero's
    // message starts empty.
    let _ = world.db.send(DbCommand::SaveHeroDiary {
        char_id: object_id,
        time: commons::util::now_millis(),
        action: HERO_ACTION_GAINED_HERO,
        param: 0,
    });
    let _ = world
        .db
        .send(DbCommand::LoadHeroRecords { char_id: object_id });
    if let Some(info) = world.olympiad.hero_info.get_mut(&object_id) {
        info.message.clear();
    }
}

/// Saves the messages of the heroes at shutdown.
pub(crate) fn save_hero_messages(world: &World) {
    let messages: Vec<(i32, String)> = world
        .olympiad
        .hero_info
        .iter()
        .filter(|(id, _)| world.olympiad.hero_diary.contains_key(id))
        .map(|(&id, info)| (id, info.message.clone()))
        .collect();
    if !messages.is_empty() {
        let _ = world.db.send(DbCommand::SaveHeroMessages { messages });
    }
}

/// The classes that can have a hero.
const HERO_CLASS_IDS: std::ops::RangeInclusive<i32> = 88..=118;

/// Finds the new heroes: for each class the noble with the most points who has at least 9
/// matches and a win. Wins, then the share of wins decide a tie. If two are still equal,
/// the class has no hero.
pub(crate) fn compute_heroes(world: &World) -> Vec<(i32, i32)> {
    let mut heroes = Vec::new();
    for hero_class in HERO_CLASS_IDS {
        let mut candidates: Vec<(i32, &crate::model::olympiad::NobleStats)> = world
            .olympiad
            .nobles
            .iter()
            .filter(|(_, n)| {
                n.class_id == hero_class
                    && n.comp_done >= MIN_MATCHES_TO_BE_CLASSED
                    && n.comp_won > 0
            })
            .map(|(&id, n)| (id, n))
            .collect();
        // The win ratio is compared as fractions: a/b > c/d ⇔ a·d > c·b.
        candidates.sort_by(|(ia, a), (ib, b)| {
            b.points
                .cmp(&a.points)
                .then(b.comp_won.cmp(&a.comp_won))
                .then(
                    (i64::from(b.comp_won) * i64::from(a.comp_done))
                        .cmp(&(i64::from(a.comp_won) * i64::from(b.comp_done))),
                )
                .then(ia.cmp(ib))
        });
        let Some(&(char_id, first)) = candidates.first() else {
            continue;
        };
        let tied = candidates.get(1).is_some_and(|(_, next)| {
            next.points == first.points
                && next.comp_won == first.comp_won
                && next.comp_done == first.comp_done
        });
        if !tied {
            heroes.push((char_id, hero_class));
        }
    }
    heroes
}

/// Reads the class and the page from a link, and finds the hero of that class.
fn hero_page_request(world: &World, args: &str) -> Option<(i32, i32, usize)> {
    let class_id = query_param(args, "class")?;
    let page = query_param(args, "page")?.max(1) as usize;
    let &(char_id, _) = world
        .olympiad
        .heroes
        .iter()
        .find(|(_, cls)| *cls == class_id)?;
    Some((char_id, class_id, page))
}

fn hero_name(world: &World, char_id: i32) -> String {
    match world.olympiad.hero_info.get(&char_id) {
        Some(info) if !info.name.is_empty() => info.name.clone(),
        _ => crate::game_loop::social::char_names::char_name_by_id(world, char_id),
    }
}

/// A Prev/Next button of the diary and fight-history pages.
fn page_button(label: &str, bypass: &str, class_id: i32, page: usize) -> String {
    format!(
        "<button value=\"{label}\" action=\"bypass {bypass}?class={class_id}&page={page}\" \
         width=65 height=21 back=\"L2UI_ch3.smallbutton2_over\" fore=\"L2UI_ch3.smallbutton2\">"
    )
}

/// The Prev (older entries) and Next (newer) buttons: Prev while the page
/// did not reach the last entry, Next past the first page.
fn page_buttons(
    bypass: &str,
    class_id: i32,
    page: usize,
    last_shown: usize,
    total: usize,
) -> (String, String) {
    let prev = if last_shown + 1 < total {
        page_button("Prev", bypass, class_id, page + 1)
    } else {
        String::new()
    };
    let next = if page > 1 {
        page_button("Next", bypass, class_id, page - 1)
    } else {
        String::new()
    };
    (prev, next)
}

/// The hero's message for the page, without anything that would work as HTML.
fn sanitize_hero_message(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let mut rest = message;
    // Remove everything from a `<` to the next `>`.
    while let Some(open) = rest.find('<') {
        match rest[open..].find('>') {
            Some(close) => {
                out.push_str(&rest[..open]);
                rest = &rest[open + close + 1..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    out.replace('<', "&lt;").replace('>', "&gt;")
}

/// Shows the diary of a hero, newest entries first and 10 per page. The link is
/// `_diary?class=<classId>&page=<n>`. Shows nothing if the hero has not collected the title
/// yet.
pub(crate) fn show_hero_diary(world: &mut World, client_id: u32, args: &str) {
    const PER_PAGE: usize = 10;
    let Some((char_id, class_id, page)) = hero_page_request(world, args) else {
        return;
    };
    let Some(entries) = world.olympiad.hero_diary.get(&char_id) else {
        return;
    };
    let Some(info) = world.olympiad.hero_info.get(&char_id) else {
        return;
    };
    let Some(template) = crate::data::htm_cache::read_htm_for_client(
        world,
        client_id,
        format!("{}data/html/olympiad/herodiary.htm", world.data.root),
    ) else {
        return;
    };

    let total = entries.len();
    let mut list = String::new();
    let mut last_shown = 0;
    for (n, (i, entry)) in entries
        .iter()
        .rev()
        .enumerate()
        .skip((page - 1) * PER_PAGE)
        .take(PER_PAGE)
        .enumerate()
    {
        last_shown = i;
        let date = diary_date(entry.time);
        let action = diary_action_text(world, entry.action, entry.param);
        let table = if n % 2 == 0 {
            "<table width=270 bgcolor=\"131210\">"
        } else {
            "<table width=270>"
        };
        list.push_str(&format!(
            "<tr><td>{table}<tr><td width=270><font color=\"LEVEL\">{date}:xx</font></td></tr>\
             <tr><td width=270>{action}</td></tr><tr><td>&nbsp;</td></tr></table></td></tr>"
        ));
    }
    let (prev, next) = if total == 0 {
        (String::new(), String::new())
    } else {
        page_buttons("_diary", class_id, page, last_shown, total)
    };

    let html = template
        .replace("%heroname%", &hero_name(world, char_id))
        .replace("%message%", &sanitize_hero_message(&info.message))
        .replace("%list%", &list)
        .replace("%buttprev%", &prev)
        .replace("%buttnext%", &next);
    send_npc_html_unvalidated(world, client_id, &html);
}

/// Shows the Olympiad fights of a hero from before this month, oldest first and 20 per
/// page. The link is `_match?class=<classId>&page=<n>`. Fights against deleted characters
/// are left out, also in the totals.
pub(crate) fn show_hero_fights(world: &mut World, client_id: u32, args: &str) {
    use crate::model::olympiad::FightResult;
    const PER_PAGE: usize = 20;
    let Some((char_id, class_id, page)) = hero_page_request(world, args) else {
        return;
    };
    let Some(all_fights) = world.olympiad.hero_fights.get(&char_id) else {
        return;
    };
    let Some(template) = crate::data::htm_cache::read_htm_for_client(
        world,
        client_id,
        format!("{}data/html/olympiad/herohistory.htm", world.data.root),
    ) else {
        return;
    };
    let fights: Vec<(&HeroFight, String)> = all_fights
        .iter()
        .map(|f| {
            (
                f,
                crate::game_loop::social::char_names::char_name_by_id(world, f.opponent_id),
            )
        })
        .filter(|(_, name)| !name.is_empty())
        .collect();
    let count = |result: FightResult| fights.iter().filter(|(f, _)| f.result == result).count();
    let (wins, draws, losses) = (
        count(FightResult::Victory),
        count(FightResult::Draw),
        count(FightResult::Loss),
    );

    let total = fights.len();
    let mut list = String::new();
    let mut last_shown = 0;
    for (n, (i, (fight, opponent))) in fights
        .iter()
        .enumerate()
        .skip((page - 1) * PER_PAGE)
        .take(PER_PAGE)
        .enumerate()
    {
        last_shown = i;
        let table = if n % 2 == 0 {
            "<table width=270 bgcolor=\"131210\">"
        } else {
            "<table width=270>"
        };
        let start = fight_date(fight.start_ms);
        let result = match fight.result {
            FightResult::Victory => "<font color=\"00ff00\">victory</font>",
            FightResult::Loss => "<font color=\"ff0000\">loss</font>",
            FightResult::Draw => "<font color=\"ffff00\">draw</font>",
        };
        let kind = if fight.classed {
            "<font color=\"FFFF99\">cls</font>"
        } else {
            "<font color=\"999999\">non-cls<font>"
        };
        let opponent_class = world.data.class_list.class_name(fight.opponent_class);
        let duration = fight_duration(fight.duration_ms);
        list.push_str(&format!(
            "<tr><td>{table}<tr><td width=220><font color=\"LEVEL\">{start}</font>&nbsp;&nbsp;{result}</td>\
             <td width=50 align=right>{kind}</td></tr>\
             <tr><td width=220>vs {opponent} ({opponent_class})</td><td width=50 align=right>({duration})</td></tr>\
             <tr><td colspan=2>&nbsp;</td></tr></table></td></tr>"
        ));
    }
    let (prev, next) = if total == 0 {
        (String::new(), String::new())
    } else {
        page_buttons("_match", class_id, page, last_shown, total)
    };

    let html = template
        .replace("%heroname%", &hero_name(world, char_id))
        .replace("%list%", &list)
        .replace("%buttprev%", &prev)
        .replace("%buttnext%", &next)
        .replace("%win%", &wins.to_string())
        .replace("%draw%", &draws.to_string())
        .replace("%loos%", &losses.to_string());
    send_npc_html(world, client_id, 0, &html);
}

/// The text of a diary entry. The action is 1 for a killed raid boss, 2 for becoming a hero
/// and 3 for a captured castle. `param` is the id of the boss or the castle.
fn diary_action_text(world: &World, action: i8, param: i32) -> String {
    match action {
        1 => world
            .data
            .npc_data
            .get(param)
            .map(|t| format!("{} was defeated", t.name))
            .unwrap_or_default(),
        2 => "Gained Hero status".to_string(),
        3 => world
            .castles
            .iter()
            .find(|c| c.id == param)
            .map(|c| format!("{} Castle was successfuly taken", c.name))
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// Read an integer `key` from a `?a=1&b=2` query string.
fn query_param(args: &str, key: &str) -> Option<i32> {
    args.trim_start_matches('?')
        .split('&')
        .find_map(|kv| kv.strip_prefix(key)?.strip_prefix('=')?.parse().ok())
}

/// The date and hour of a diary entry, on the server's clock.
fn diary_date(millis: i64) -> String {
    let (y, m, d, hour, _, _) = commons::util::civil_from_millis(wall_clock(millis));
    format!("{y:04}-{m:02}-{d:02} {hour:02}")
}

/// The date and time at which a fight started, on the server's clock.
fn fight_date(millis: i64) -> String {
    let (y, m, d, hour, minute, _) = commons::util::civil_from_millis(wall_clock(millis));
    format!("{y:04}-{m:02}-{d:02} {hour:02}:{minute:02}")
}

/// The length of a fight as `mm:ss`.
fn fight_duration(millis: i64) -> String {
    let secs = millis / 1000;
    format!("{:02}:{:02}", (secs % 3600) / 60, secs % 60)
}

/// Sends the list of the current heroes with their clans and how often each was a hero.
pub(crate) fn send_hero_list(world: &World, client_id: u32) {
    let rows: Vec<sp::HeroListRow> = world
        .olympiad
        .heroes
        .iter()
        .map(|&(char_id, class_id)| {
            let info = world.olympiad.hero_info.get(&char_id);
            let name = info.map(|i| i.name.clone()).unwrap_or_default();
            let clan = info.and_then(|i| world.clans.get(&i.clan_id));
            let (clan_name, clan_crest) = clan
                .map(|c| (c.name.clone(), c.crest_id))
                .unwrap_or_default();
            let (ally_name, ally_crest) = clan
                .filter(|c| c.ally_id != 0)
                .map(|c| (c.ally_name.clone(), c.ally_crest_id))
                .unwrap_or_default();
            sp::HeroListRow {
                name,
                class_id,
                clan_name,
                clan_crest,
                ally_name,
                ally_crest,
                count: world
                    .olympiad
                    .hero_counts
                    .get(&char_id)
                    .copied()
                    .unwrap_or(0),
            }
        })
        .collect();
    send_to_client(world, client_id, sp::ex_hero_list(&rows));
}

#[cfg(test)]
mod diary_tests {
    use super::{diary_date, fight_duration, query_param, sanitize_hero_message};

    #[test]
    fn hero_words_lose_their_tags_and_stray_brackets() {
        assert_eq!(
            sanitize_hero_message("<a action=\"bypass x\">Click</a> me"),
            "Click me"
        );
        assert_eq!(
            sanitize_hero_message("1 < 2 > 0"),
            "1  0",
            "Java's `<.*?>` takes `< 2 >`"
        );
        assert_eq!(sanitize_hero_message("a > b"), "a &gt; b");
        assert_eq!(sanitize_hero_message("open <tag"), "open &lt;tag");
    }

    #[test]
    fn a_fight_lasts_minutes_and_seconds() {
        assert_eq!(fight_duration(95_000), "01:35");
        assert_eq!(fight_duration(3_605_000), "00:05", "Java drops the hours");
    }

    #[test]
    fn query_param_reads_class_and_page() {
        assert_eq!(query_param("?class=88&page=2", "class"), Some(88));
        assert_eq!(query_param("?class=88&page=2", "page"), Some(2));
        assert_eq!(query_param("?class=88", "page"), None);
    }

    #[test]
    fn diary_date_formats_utc_year_month_day_hour() {
        // 2024-01-01 00:00:00 UTC = epoch day 19723.
        let ms = 19723i64 * 86_400_000;
        assert_eq!(diary_date(ms), "2024-01-01 00");
        assert_eq!(
            diary_date(ms + 13 * 3_600_000 + 30 * 60_000),
            "2024-01-01 13"
        );
    }
}
