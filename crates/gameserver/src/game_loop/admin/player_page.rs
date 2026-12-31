//! The page about one player, `//player`: the state of the player, the running buffs and
//! debuffs, and buttons to change them. Its own buttons (`admin_player`) lead back to it.

use super::guard::{self, Guard, OrReject};
use super::{find_online_player, send_message};
use crate::game_loop::combat::death::death_penalty;
use crate::game_loop::combat::target;
use crate::game_loop::skills::effects;
use crate::game_loop::stats::weight;
use crate::game_loop::{clans, community_board, helpers};
use crate::model::Player;
use crate::model::components::skills::Buffs;
use crate::model::components::stats::{PlayerVitals, Vitals};
use crate::model::inventory::Inventory;
use crate::model::skill::active_buff::ActiveBuff;
use crate::network::server_packets::sm_ids;
use crate::world::World;

const FIGHTER_BUFFS: &[i32] = &[
    1204, // Wind Walk
    1040, // Shield
    1036, // Magic Barrier
    1045, // Blessed Body
    1048, // Blessed Soul
    1068, // Might
    1086, // Haste
    1077, // Focus
    1242, // Death Whisper
    1240, // Guidance
    1268, // Vampiric Rage
    1062, // Berserker Spirit
];
const MAGE_BUFFS: &[i32] = &[
    1204, // Wind Walk
    1040, // Shield
    1036, // Magic Barrier
    1045, // Blessed Body
    1048, // Blessed Soul
    1085, // Acumen
    1059, // Empower
    1078, // Concentration
    1303, // Wild Magic
    1062, // Berserker Spirit
];

const EFFECTS_PER_PAGE: usize = 24;
const EFFECTS_IN_A_ROW: usize = 2;
const MOST_SEARCH_RESULTS: usize = 20;

/// `//player [name or object id] [action]`. Without a name it is the selected player, or
/// the GM if there is none. The player also becomes the target, because other pages work
/// with the target.
pub(super) fn admin_player(world: &mut World, client_id: u32, gm: i32, args: &[&str]) {
    let result = player_command(world, client_id, gm, args);
    guard::finish(world, client_id, result);
}

fn player_command(world: &mut World, client_id: u32, gm: i32, args: &[&str]) -> Guard<()> {
    let player = match args.first() {
        Some(name_or_id) => online_player(world, name_or_id)
            .or_msg(format!("The player {name_or_id} is not online."))?,
        None => target::current_player(world, gm).unwrap_or(gm),
    };
    if target::current(world, gm) != Some(player) {
        target::set_target(world, client_id, gm, Some(player));
    }
    let mut page = 0;
    match args.get(1..).unwrap_or_default() {
        ["heal"] => super::vitals::heal_creature(world, player),
        ["res"] => super::vitals::res_creature(world, player),
        ["fighter"] => give_buffs(world, gm, player, FIGHTER_BUFFS),
        ["mage"] => give_buffs(world, gm, player, MAGE_BUFFS),
        ["buff", text @ ..] => {
            if !give_named_buff(world, client_id, gm, player, &text.join(" ")) {
                return Ok(());
            }
        }
        ["remove", skill_id] => {
            let skill_id = skill_id.parse().ok().or_msg("Not a skill id.")?;
            effects::handle_buff_expire(world, player, skill_id);
        }
        ["remove_debuffs"] => {
            effects::expire_buffs_where(world, player, |world, buff| {
                !buff.passive && is_debuff(world, buff)
            });
        }
        ["remove_all"] => {
            effects::expire_active_buffs(world, player);
        }
        ["penalty_down"] => death_penalty::decrease(world, player),
        ["penalty_off"] => death_penalty::remove(world, player),
        ["page", number] => page = number.parse().unwrap_or(0),
        [] => {}
        _ => send_message(world, client_id, "Usage: //player [name] [action]"),
    }
    show_page(world, client_id, player, page)
}

fn online_player(world: &World, name_or_id: &str) -> Option<i32> {
    find_online_player(world, name_or_id).or_else(|| {
        name_or_id
            .parse()
            .ok()
            .filter(|oid| world.objects.has_component::<Player>(oid))
    })
}

fn is_debuff(world: &World, buff: &ActiveBuff) -> bool {
    let skill = world.data.skill_data.get(buff.skill_id, buff.skill_level);
    skill.is_some_and(|skill| skill.is_debuff)
}

/// Gives each buff at its highest level that is not enchanted.
fn give_buffs(world: &mut World, gm: i32, player: i32, skill_ids: &[i32]) {
    for &skill_id in skill_ids {
        let level = world.data.skill_data.max_plain_level(skill_id);
        if let Some(skill) = crate::game_loop::skills::skill_by_id(world, skill_id, level) {
            effects::apply_skill_effects(world, gm, player, &skill);
        }
    }
}

/// Gives the buff with this id or name. If the name fits several buffs, they are listed to
/// choose from and the result is `false`.
fn give_named_buff(world: &mut World, client_id: u32, gm: i32, player: i32, text: &str) -> bool {
    let found = match text.trim() {
        "" => Vec::new(),
        text => match text.parse::<i32>() {
            Ok(id) if world.data.skill_data.max_plain_level(id) > 0 => vec![id],
            _ => world.data.skill_data.player_buffs_named(text),
        },
    };
    match found.as_slice() {
        [] => send_message(world, client_id, "No buff has this name or id."),
        [only] => give_buffs(world, gm, player, &[*only]),
        several => {
            show_choice(world, client_id, player, text, several);
            return false;
        }
    }
    true
}

fn show_choice(world: &World, client_id: u32, player: i32, text: &str, skill_ids: &[i32]) {
    let rows: String = skill_ids
        .iter()
        .take(MOST_SEARCH_RESULTS)
        .filter_map(|&id| {
            let level = world.data.skill_data.max_plain_level(id);
            let skill = world.data.skill_data.get(id, level)?;
            Some(format!(
                "<a action=\"bypass admin_player {player} buff {id}\">{}</a> ({id})<br1>",
                skill.name
            ))
        })
        .collect();
    let more = match skill_ids.len() > MOST_SEARCH_RESULTS {
        true => "There are more. Type a longer part of the name.",
        false => "",
    };
    let page = [
        ("text", text.to_string()),
        ("oid", player.to_string()),
        ("buffs", rows),
        ("more", more.to_string()),
    ];
    show_in_large_window(world, client_id, "player_buffs.htm", &page);
}

fn show_page(world: &World, client_id: u32, player: i32, page: usize) -> Guard<()> {
    let p = world
        .objects
        .get_component::<Player>(&player)
        .or_sm(sm_ids::INVALID_TARGET)?;
    let vitals = world.objects.get_component::<Vitals>(&player).or_silent()?;
    let cp = world
        .objects
        .get_component::<PlayerVitals>(&player)
        .or_silent()?;
    let penalty = death_penalty::level(world, player);
    let penalty = match penalty {
        0 => "none".to_string(),
        level => format!(
            "<font color=\"FF6060\">level {level}</font> \
             <a action=\"bypass admin_player {player} penalty_down\">-1</a> \
             <a action=\"bypass admin_player {player} penalty_off\">Remove</a>"
        ),
    };
    let clan = match clans::clan_name_or_empty(world, p.clan_id) {
        name if name.is_empty() => "none".to_string(),
        name => name,
    };
    let (effect_rows, pages) = effect_rows(world, player, page);
    let replacements = [
        ("oid", player.to_string()),
        ("name", p.name.clone()),
        ("level", p.level.to_string()),
        ("class", world.data.class_list.class_name(p.class_id)),
        (
            "state",
            if vitals.dead {
                "<font color=\"FF6060\">dead</font>".to_string()
            } else {
                "alive".to_string()
            },
        ),
        (
            "hp",
            format!("{} / {}", vitals.cur_hp as i64, vitals.max_hp),
        ),
        (
            "mp",
            format!("{} / {}", vitals.cur_mp as i64, vitals.max_mp),
        ),
        ("cp", format!("{} / {}", cp.cur_cp as i64, cp.max_cp)),
        ("clan", clan),
        ("karma", p.karma.to_string()),
        ("weight", format!("{}%", weight_percent(world, player))),
        ("penalty", penalty),
        ("effects", effect_rows),
        ("pages", pages),
    ];
    show_in_large_window(world, client_id, "player.htm", &replacements);
    Ok(())
}

pub(super) fn weight_percent(world: &World, player: i32) -> i64 {
    let inventory = world.objects.get_component::<Inventory>(&player);
    let load = inventory.map_or(0, |inventory| weight::total_load(inventory, &world.data));
    load * 100 / i64::from(weight::max_load(world, player)).max(1)
}

/// The running effects with their icons, the debuffs first, and the links to other pages.
fn effect_rows(world: &World, player: i32, page: usize) -> (String, String) {
    let mut effects: Vec<(bool, &ActiveBuff)> = world
        .objects
        .get_component::<Buffs>(&player)
        .into_iter()
        .flat_map(|buffs| &buffs.0)
        .filter(|buff| !buff.passive)
        .map(|buff| (is_debuff(world, buff), buff))
        .collect();
    effects.sort_by_key(|(is_debuff, _)| !is_debuff);
    if effects.is_empty() {
        return ("<tr><td>None</td></tr>".to_string(), String::new());
    }
    let page_count = effects.len().div_ceil(EFFECTS_PER_PAGE);
    let page = page.min(page_count - 1);
    let on_page: Vec<_> = effects
        .iter()
        .skip(page * EFFECTS_PER_PAGE)
        .take(EFFECTS_PER_PAGE)
        .collect();
    let rows = on_page
        .chunks(EFFECTS_IN_A_ROW)
        .map(|row| {
            let cells: String = row
                .iter()
                .map(|(is_debuff, buff)| effect_cells(world, player, *is_debuff, buff))
                .collect();
            format!("<tr>{cells}</tr>")
        })
        .collect();
    let links: Vec<String> = (0..page_count)
        .filter(|_| page_count > 1)
        .map(|n| match n == page {
            true => (n + 1).to_string(),
            false => format!(
                "<a action=\"bypass admin_player {player} page {n}\">{}</a>",
                n + 1
            ),
        })
        .collect();
    (rows, links.join("&nbsp;"))
}

fn effect_cells(world: &World, player: i32, is_debuff: bool, buff: &ActiveBuff) -> String {
    let skill = world.data.skill_data.get(buff.skill_id, buff.skill_level);
    let (name, icon) = skill.map_or(("?", "icon.skill0000"), |s| (&s.name, &s.icon));
    let color = if is_debuff { "FF6060" } else { "FFFFFF" };
    let seconds = buff.expires_at_tick.saturating_sub(world.tick) / 10;
    format!(
        "<td width=40><img src=\"{icon}\" width=32 height=32></td>\
         <td width=260><font color=\"{color}\">{name} {}</font><br1>\
         <font color=\"AAAAAA\">{}:{:02}</font> \
         <a action=\"bypass admin_player {player} remove {}\">Remove</a></td>",
        buff.skill_level,
        seconds / 60,
        seconds % 60,
        buff.skill_id
    )
}

/// The community board window is much larger than the window of the other admin pages.
fn show_in_large_window(world: &World, client_id: u32, file: &str, values: &[(&str, String)]) {
    let path = format!("{}data/html/admin/{file}", world.data.root);
    let Some(mut html) = crate::data::htm_cache::read_htm_for_client(world, client_id, &path)
    else {
        return send_message(world, client_id, &format!("The page {file} is missing."));
    };
    for (token, value) in values {
        html = html.replace(&format!("%{token}%"), value);
    }
    community_board::send_cb_html(world, client_id, &html);
}

/// The line about the target on the main page: its name and a button to its page.
pub(super) fn target_line(world: &World, gm: i32) -> String {
    let Some(target) = target::current(world, gm) else {
        return "Nobody is selected.".to_string();
    };
    let name = helpers::maybe_object_name(world, target).unwrap_or_default();
    let Some(player) = world.objects.get_component::<Player>(&target) else {
        return format!("Selected: <font color=\"LEVEL\">{name}</font>");
    };
    format!(
        "<a action=\"bypass admin_player {target}\">Open {name}</a>, level {}",
        player.level
    )
}
