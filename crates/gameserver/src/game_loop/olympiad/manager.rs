//! The pages of the Grand Olympiad Manager (`html/olympiad/`).

use super::UNCLAIMED_POINTS_VAR;
use super::matches::STADIUMS;
use crate::game_loop::helpers::send_npc_html;
use crate::model::Player;
use crate::model::olympiad::CompetitionType;
use crate::world::World;

const HTML_DIR: &str = "data/html/olympiad/";
/// The Olympiad item shops (`OlympiadNoble 7` and `8`).
const NOBLE_MULTISELL: i32 = 102;
const HERO_MULTISELL: i32 = 103;
/// The ranking page has fifteen rows.
const RANKING_ROWS: usize = 15;
/// What an empty stadium's title shows: the client string 906.
const NO_MATCH_TITLE: &str = "\\&$906;";
/// The classes with a ranking page.
const RANKED_CLASSES: std::ops::RangeInclusive<i32> = 88..=118;
/// The class level a noble needs to use the menu (a 3rd class).
const THIRD_CLASS_LEVEL: i32 = 3;

/// Whether `npc` is an `OlympiadManager`, whose links this module answers.
pub(crate) fn is_olympiad_manager(world: &World, npc: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc)
        .and_then(|n| n.template(world))
        .is_some_and(|t| t.type_name == "OlympiadManager")
}

/// The first page of the Olympiad Manager for a noble, and of the Monument of Heroes for a
/// hero or for someone who may become one. Everybody else gets the default page, which has
/// no link to take part or to claim the title.
pub(crate) fn show_first_page(world: &World, client_id: u32, player: i32, npc: i32) -> bool {
    if !is_olympiad_manager(world, npc) {
        return false;
    }
    let is_monument = crate::game_loop::npc::npc_template(world, npc)
        .is_some_and(|t| crate::scripts::monument_of_heroes::MONUMENTS.contains(&t.id));
    let is_noble = world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(|p| p.is_noble);
    let page = if is_monument {
        if !world.olympiad.is_crowned(player) {
            return false;
        }
        "hero_main.htm"
    } else if is_noble {
        "noble_main.htm"
    } else {
        return false;
    };
    send_page(world, client_id, player, npc, page, &[]);
    true
}

fn send_page(
    world: &World,
    client_id: u32,
    player: i32,
    npc: i32,
    file: &str,
    fill: &[(&str, String)],
) {
    let path = format!("{}{HTML_DIR}{file}", world.data.root);
    let Some(mut html) = crate::data::htm_cache::read_htm_for(world, player, path) else {
        return;
    };
    for (key, value) in fill {
        html = html.replace(key, value);
    }
    html = html.replace("%objectId%", &npc.to_string());
    send_npc_html(world, client_id, npc, &html);
}

/// Handles the links of the Olympiad manager. Returns false for anything else.
pub(crate) fn npc_bypass(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc: i32,
    command: &str,
) -> bool {
    if let Some(rest) = command.strip_prefix("OlympiadDesc") {
        // `noble_desc<n><suffix>.htm`; `noble_desc0.htm` is the main page.
        let rest = rest.trim();
        let file = if rest == "0" {
            "noble_main.htm".to_string()
        } else {
            format!("noble_desc{rest}.htm")
        };
        send_page(world, client_id, player, npc, &file, &[]);
        return true;
    }
    if let Some(rest) = command.strip_prefix("OlympiadNoble") {
        noble_menu(world, client_id, player, npc, rest.trim());
        return true;
    }
    if let Some(rest) = command.strip_prefix("Olympiad") {
        olympiad_menu(world, client_id, player, npc, rest.trim());
        return true;
    }
    false
}

fn noble_menu(world: &mut World, client_id: u32, player: i32, npc: i32, arg: &str) {
    let Some((class_id, base_class_id, is_noble)) = world
        .objects
        .get_component::<Player>(&player)
        .map(|p| (p.class_id, p.base_class_id, p.is_noble))
    else {
        return;
    };
    if class_id != base_class_id {
        send_page(world, client_id, player, npc, "noble_desc5.htm", &[]);
        return;
    }
    if !is_noble || crate::game_loop::helpers::class_level(world, class_id) < THIRD_CLASS_LEVEL {
        send_page(world, client_id, player, npc, "noble_desc6.htm", &[]);
        return;
    }
    match arg.parse::<i32>().unwrap_or(0) {
        1 => {
            super::unregister(world, player);
        }
        2 => {
            let (classed, non_classed) = super::waiting_list(world).unwrap_or((0, 0));
            let display = world.cfg.olympiad.registration_display_number;
            let count = |n: usize| {
                if display > 0 {
                    if n < display as usize {
                        format!("Fewer than {display}")
                    } else {
                        format!("More than {display}")
                    }
                } else {
                    n.to_string()
                }
            };
            let team = if display > 0 {
                format!("Fewer than {display}")
            } else {
                "0".to_string()
            };
            send_page(
                world,
                client_id,
                player,
                npc,
                "noble_registered.htm",
                &[
                    ("%listClassed%", count(classed)),
                    ("%listNonClassedTeam%", team),
                    ("%listNonClassed%", count(non_classed)),
                ],
            );
        }
        3 => {
            let points = world.olympiad.nobles.get(&player).map_or(0, |n| n.points);
            send_page(
                world,
                client_id,
                player,
                npc,
                "noble_points1.htm",
                &[("%points%", points.to_string())],
            );
        }
        4 => {
            register(world, client_id, player, npc, CompetitionType::NonClassed);
        }
        5 => {
            register(world, client_id, player, npc, CompetitionType::Classed);
        }
        6 => {
            let file = if unclaimed_passes(world, player) > 0 {
                "noble_settle.htm"
            } else {
                "noble_nopoints.htm"
            };
            send_page(world, client_id, player, npc, file, &[]);
        }
        7 | 8 => {
            let list = if arg == "7" {
                NOBLE_MULTISELL
            } else {
                HERO_MULTISELL
            };
            crate::game_loop::commerce::multisell::separate_and_send(
                world,
                client_id,
                player,
                Some(npc),
                list,
                false,
            );
        }
        9 => {
            let name = world
                .objects
                .get_component::<Player>(&player)
                .map(|p| p.name.clone())
                .unwrap_or_default();
            let points = world
                .olympiad
                .eom_nobles
                .iter()
                .find(|n| n.name == name)
                .map_or(0, |n| n.points);
            send_page(
                world,
                client_id,
                player,
                npc,
                "noble_points2.htm",
                &[("%points%", points.to_string())],
            );
        }
        10 => {
            let passes = unclaimed_passes(world, player);
            if passes > 0 {
                crate::game_loop::helpers::unset_player_var(world, player, UNCLAIMED_POINTS_VAR);
                let (item, per_point) = (
                    world.cfg.olympiad.comp_reward_item,
                    world.cfg.olympiad.gate_passes_per_point,
                );
                crate::game_loop::character::inventory::give_item_with_earned_message(
                    world,
                    client_id,
                    player,
                    item,
                    i64::from(passes) * per_point,
                );
            }
        }
        other => tracing::warn!("Olympiad System: Could not send packet for request {other}"),
    }
}

fn register(world: &mut World, client_id: u32, player: i32, npc: i32, kind: CompetitionType) {
    if super::register(world, player, kind) == super::Registration::NoPoints {
        send_page(world, client_id, player, npc, "noble_nopoints1.htm", &[]);
    }
}

fn unclaimed_passes(world: &World, player: i32) -> i32 {
    crate::game_loop::helpers::player_var_int(world, player, UNCLAIMED_POINTS_VAR, 0)
}

fn olympiad_menu(world: &mut World, client_id: u32, player: i32, npc: i32, arg: &str) {
    let (kind, tail) = arg.split_once('_').unwrap_or((arg, ""));
    match kind {
        "1" => {
            let fill: Vec<(String, String)> = (0..STADIUMS.len())
                .map(|i| {
                    let title = world
                        .olympiad
                        .matches
                        .iter()
                        .find(|m| m.arena == i && m.in_arena)
                        .map_or_else(|| NO_MATCH_TITLE.to_string(), |m| m.title());
                    (format!("%title{}%", i + 1), title)
                })
                .collect();
            let fill: Vec<(&str, String)> =
                fill.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
            send_page(
                world,
                client_id,
                player,
                npc,
                "olympiad_observe1.htm",
                &fill,
            );
        }
        "2" => {
            let Ok(class_id) = tail.parse::<i32>() else {
                return;
            };
            if !RANKED_CLASSES.contains(&class_id) {
                return;
            }
            let names = super::class_leader_board(world, class_id);
            let mut fill: Vec<(String, String)> = Vec::new();
            for index in 1..=RANKING_ROWS {
                let (place, name) = match names.get(index - 1) {
                    Some(name) => (index.to_string(), name.clone()),
                    None => (String::new(), String::new()),
                };
                fill.push((format!("%place{index}%"), place));
                fill.push((format!("%rank{index}%"), name));
            }
            let fill: Vec<(&str, String)> =
                fill.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
            send_page(world, client_id, player, npc, "olympiad_ranking.htm", &fill);
        }
        "3" => {
            if let Ok(arena) = tail.parse::<i32>() {
                super::enter_observer(world, client_id, player, arena);
            }
        }
        "4" => super::heroes::send_hero_list(world, client_id),
        other => tracing::warn!("Olympiad System: Could not send packet for request {other}"),
    }
}
