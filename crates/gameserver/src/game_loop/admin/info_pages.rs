//! Pages and answers that only inform the game master: help, the search for items, the
//! inventory of a player, Mammon, the Olympiad and the geodata.

use super::guard::{self, Guard, OrReject};
use super::menu::{send_admin_html_content, show_admin_html_replace};
use crate::game_loop::clans::MS_PER_TICK;
use crate::game_loop::combat::attack::{AttackForecast, forecast_attacks};
use crate::game_loop::combat::{death, target, vitals_of};
use crate::game_loop::helpers::{
    nth_arg, player_name_or_empty, send_message, send_sm_bare_to_client,
};
use crate::game_loop::olympiad::season_end_ms;
use crate::game_loop::seven_signs::spawns::{MAMMON_BLACKSMITH, MAMMON_MERCHANT};
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::time::format_datetime;
use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_HOUR, MILLIS_PER_MINUTE};
use crate::geo::{NSWE_EAST, NSWE_NORTH, NSWE_SOUTH, NSWE_WEST};
use crate::model::Player;
use crate::model::inventory::Inventory;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// The number of pages for `count` entries, at least one.
fn page_count(count: usize, per_page: usize) -> usize {
    count.div_ceil(per_page).max(1)
}

fn button(text: &str, command: &str, width: i32) -> String {
    format!(
        "<button value=\"{text}\" action=\"bypass -h admin_{command}\" width={width} height=21 \
         back=\"L2UI_ch3.smallbutton2_over\" fore=\"L2UI_ch3.smallbutton2\">"
    )
}

/// `//commands [page]`: all commands that the access level of the game master allows.
pub(super) fn admin_commands(world: &World, client_id: u32, gm: i32, args: &[&str]) {
    const PER_PAGE: usize = 10;
    let Some(player) = world.objects.get_component::<Player>(&gm) else {
        return;
    };
    let access_level = player.access_level;
    let commands = world.data.admin.commands_for(access_level);
    let pages = page_count(commands.len(), PER_PAGE);
    let page = nth_arg::<usize>(args, 0).unwrap_or(1).clamp(1, pages);
    let rows: String = commands
        .iter()
        .skip((page - 1) * PER_PAGE)
        .take(PER_PAGE)
        .map(|command| {
            let name = command.command.trim_start_matches("admin_");
            format!(
                "<tr><td><font color=\"LEVEL\">//{name}</font></td><td>{}</td></tr>",
                command.description
            )
        })
        .collect();
    let mut links = format!("Page {page} / {pages}<br1>");
    if page > 1 {
        links += &button("Previous", &format!("commands {}", page - 1), 65);
    }
    if page < pages {
        links += &button("Next", &format!("commands {}", page + 1), 65);
    }
    let page = [("list", rows), ("pages", links)];
    show_admin_html_replace(world, client_id, "help/commands.htm", &page);
}

/// `//search [word] [page]`: the items whose name contains the word. A name with several
/// words can be searched too, because only a number at the end is the page.
pub(super) fn admin_search(world: &World, client_id: u32, args: &[&str]) {
    const PER_PAGE: usize = 10;
    const MOST_PAGES: usize = 30;
    let (words, page) = match args {
        [words @ .., last] if !words.is_empty() && last.parse::<usize>().is_ok() => {
            (words, last.parse().unwrap_or(1))
        }
        _ => (args, 1),
    };
    let text = words.join(" ").to_lowercase();
    if text.is_empty() {
        let page = [("items", String::new()), ("pages", String::new())];
        return show_admin_html_replace(world, client_id, "search.htm", &page);
    }
    let mut found: Vec<_> = world
        .data
        .item_data
        .all()
        .filter(|item| item.name.to_lowercase().contains(&text))
        .collect();
    found.sort_by_key(|item| item.item_id);
    let pages = page_count(found.len(), PER_PAGE).min(MOST_PAGES);
    let page = page.clamp(1, pages);
    let mut rows: String = found
        .iter()
        .skip((page - 1) * PER_PAGE)
        .take(PER_PAGE)
        .map(|item| {
            let id = item.item_id;
            format!(
                "<tr><td>{}</td><td><img src=\"{}\" width=32 height=32></td><td>{id}</td>\
                 <td>{:?}</td><td>{}</td></tr>",
                button("Add", &format!("create_item {id}"), 32),
                world.data.item_data.icon(id),
                item.crystal_type,
                item.name
            )
        })
        .collect();
    if rows.is_empty() {
        rows = format!("<tr><td>No items found with word {text}.</td></tr>");
    }
    let links: Vec<String> = (1..=pages)
        .map(|n| match n == page {
            true => n.to_string(),
            false => format!("<a action=\"bypass -h admin_search {text} {n}\">{n}</a>"),
        })
        .collect();
    let page = [("items", rows), ("pages", links.join("&nbsp;"))];
    show_admin_html_replace(world, client_id, "search.htm", &page);
}

/// `//show_inv [page]`: the items of the target, each with a button that deletes it.
pub(super) fn admin_show_inventory(world: &World, client_id: u32, gm: i32, args: &[&str]) {
    let result = show_inventory(world, client_id, gm, args);
    guard::finish(world, client_id, result);
}

fn show_inventory(world: &World, client_id: u32, gm: i32, args: &[&str]) -> Guard<()> {
    const PER_PAGE: usize = 8;
    let player = target::current_player(world, gm).or_sm(sm_ids::INVALID_TARGET)?;
    let inventory = world.objects.get_component::<Inventory>(&player);
    let mut items: Vec<_> = inventory.or_silent()?.items().iter().collect();
    items.sort_by_key(|item| item.object_id);
    let pages = page_count(items.len(), PER_PAGE);
    let page = nth_arg::<usize>(args, 0).unwrap_or(1).clamp(1, pages);
    let rows: String = items
        .iter()
        .skip((page - 1) * PER_PAGE)
        .take(PER_PAGE)
        .map(|item| {
            let template = world.data.item_data.get(item.item_id);
            let name = template.map_or("?", |t| t.name.as_str());
            let enchant = match item.enchant_level {
                0 => String::new(),
                level => format!("+{level} "),
            };
            format!(
                "<tr><td width=36><img src=\"{}\" width=32 height=32></td>\
                 <td width=170>{enchant}{name} ({})</td><td width=65>{}</td></tr>",
                world.data.item_data.icon(item.item_id),
                item.count,
                button("Delete", &format!("delete_item {} 0", item.object_id), 65)
            )
        })
        .collect();
    let turn = |allowed: bool, text: &str, to: usize| match allowed {
        true => button(text, &format!("show_inv {to}"), 65),
        false => String::new(),
    };
    let page = [
        ("PLAYER_NAME", player_name_or_empty(world, player)),
        ("CAT_HEADER", String::new()),
        ("ITEMS", format!("<table width=280>{rows}</table>")),
        (
            "PREV_BUTTON",
            turn(page > 1, "Previous", page.saturating_sub(1)),
        ),
        ("NEXT_BUTTON", turn(page < pages, "Next", page + 1)),
        ("CURRENT_PAGE", page.to_string()),
        ("MAX_PAGES", pages.to_string()),
    ];
    show_admin_html_replace(world, client_id, "inventory.htm", &page);
    Ok(())
}

/// `//mammon_find [1|2]`: where the blacksmiths and the merchants of Mammon stand. With 1
/// the game master goes to a blacksmith, with 2 to a merchant.
pub(super) fn admin_mammon_find(world: &mut World, client_id: u32, gm: i32, args: &[&str]) {
    if !world.seven_signs.is_seal_validation() {
        return send_sm_bare_to_client(world, client_id, sm_ids::THIS_IS_A_QUEST_EVENT_PERIOD);
    }
    let wanted = nth_arg::<i32>(args, 0);
    for (number, name, npc_id) in [
        (1, "Blacksmith of Mammon", MAMMON_BLACKSMITH),
        (2, "Merchant of Mammon", MAMMON_MERCHANT),
    ] {
        let places: Vec<(i32, i32, i32)> = mammon_groups(world, npc_id)
            .flat_map(|group| &group.npcs)
            .filter_map(|npc| maybe_position(world, *npc))
            .map(|p| (p.x, p.y, p.z))
            .collect();
        if places.is_empty() {
            send_message(world, client_id, &format!("{name}: not in the world now."));
        }
        for (x, y, z) in &places {
            send_message(world, client_id, &format!("{name}: {x} {y} {z}"));
        }
        if wanted == Some(number)
            && let Some(&(x, y, z)) = places.first()
        {
            death::teleport_player(world, gm, x, y, z);
        }
    }
}

fn mammon_groups(
    world: &World,
    npc_id: i32,
) -> impl Iterator<Item = &crate::model::auto_spawn::AutoSpawnGroup> {
    let groups = world.auto_spawns.groups.iter();
    groups.filter(move |group| group.active && group.npc_id == npc_id)
}

/// `//mammon_respawn`: when the blacksmiths and the merchants of Mammon move on.
pub(super) fn admin_mammon_respawn(world: &World, client_id: u32) {
    if !world.seven_signs.is_seal_validation() {
        return send_sm_bare_to_client(world, client_id, sm_ids::THIS_IS_A_QUEST_EVENT_PERIOD);
    }
    for (name, npc_id) in [
        ("Merchant of Mammon", MAMMON_MERCHANT),
        ("Blacksmith of Mammon", MAMMON_BLACKSMITH),
    ] {
        let next = mammon_groups(world, npc_id).map(|group| group.next_spawn_tick);
        let text = match next.min() {
            Some(tick) => {
                let left_ms = tick.saturating_sub(world.tick) as i64 * MS_PER_TICK;
                let minutes = left_ms / MILLIS_PER_MINUTE;
                format!("The {name} will respawn in {minutes} minute(s).")
            }
            None => format!("{name}: not in the world now."),
        };
        send_message(world, client_id, &text);
    }
}

/// `//checkolympiad`: the end of the season and the next weekly points.
pub(super) fn admin_check_olympiad(world: &World, client_id: u32) {
    let now = commons::util::now_millis();
    let cfg = &world.cfg.olympiad;
    let start = world.olympiad.season_start_ms;
    let end = season_end_ms(cfg, start);
    let week = cfg.weekly_period_ms.max(1);
    let next_week = start + ((now - start).max(0) / week + 1) * week;
    let row = |label: &str, moment: i64| {
        let left = (moment - now).max(0);
        let days = left / MILLIS_PER_DAY;
        let hours = left % MILLIS_PER_DAY / MILLIS_PER_HOUR;
        let minutes = left % MILLIS_PER_HOUR / MILLIS_PER_MINUTE;
        format!(
            "<font color=\"LEVEL\">{label}:</font><br1>{}<br1>in {days} days, {hours} hours, \
             {minutes} minutes<br>",
            format_datetime(moment)
        )
    };
    let html = format!(
        "<html><title>Olympiad Period</title><body>{}{}<br>\
         <font color=\"LEVEL\">Server time:</font><br1>{}<br>{}{}</body></html>",
        button("Main", "admin", 65),
        button("Back", "admin2", 65),
        format_datetime(now),
        row("End of the season", end),
        row("Next weekly points", next_week.min(end)),
    );
    send_admin_html_content(world, client_id, &html);
}

/// `//geo_type` and `//geo_nswe`: whether there is geodata here, and into which directions
/// one can walk.
pub(super) fn admin_geo_info(world: &World, client_id: u32, gm: i32, command: &str) {
    let Some(position) = maybe_position(world, gm) else {
        return;
    };
    let geo = &world.geo;
    let (x, y) = (geo.get_geo_x(position.x), geo.get_geo_y(position.y));
    let has_geo = geo.has_geo_pos(x, y);
    let text = if !has_geo {
        "There is no geodata at this position.".to_string()
    } else if command == "admin_geo_type" {
        format!("There is geodata at this position (cell {x}, {y}).")
    } else {
        let directions = geo.nearest_nswe(x, y, position.z);
        let open: Vec<&str> = [
            (NSWE_NORTH, "north"),
            (NSWE_SOUTH, "south"),
            (NSWE_WEST, "west"),
            (NSWE_EAST, "east"),
        ]
        .into_iter()
        .filter(|(direction, _)| directions & direction != 0)
        .map(|(_, name)| name)
        .collect();
        format!("Open directions: {}.", open.join(", "))
    };
    send_message(world, client_id, &text);
}

/// `//reload_menu`: a button for every part of the data that `//reload` can read again.
pub(super) fn admin_reload_menu(world: &World, client_id: u32) {
    const PARTS: [&str; 10] = [
        "config",
        "access",
        "npc",
        "skill",
        "item",
        "multisell",
        "buylist",
        "teleport",
        "fish",
        "html",
    ];
    let buttons: String = PARTS
        .chunks(3)
        .map(|row| {
            let cells = row.iter().map(|part| {
                let command = format!("reload {part}");
                format!("<td>{}</td>", button(part, &command, 85))
            });
            format!("<tr>{}</tr>", cells.collect::<String>())
        })
        .collect();
    let page = [("buttons", format!("<table>{buttons}</table>"))];
    show_admin_html_replace(world, client_id, "reload.htm", &page);
}

/// `//fight_calculator_show`: how a fight with normal attacks between the game master and
/// the target would go. Regeneration and skills are left out.
pub(super) fn admin_fight_calculator(world: &mut World, client_id: u32, gm: i32) {
    let result = fight_calculator(world, client_id, gm);
    guard::finish(world, client_id, result);
}

fn fight_calculator(world: &mut World, client_id: u32, gm: i32) -> Guard<()> {
    let target = target::current(world, gm)
        .filter(|target| *target != gm)
        .or_sm(sm_ids::INVALID_TARGET)?;
    let mine = forecast_attacks(world, gm, target).or_sm(sm_ids::INVALID_TARGET)?;
    let theirs = forecast_attacks(world, target, gm).or_sm(sm_ids::INVALID_TARGET)?;
    let max_hp = |id: i32| vitals_of(world, id).map_or(0.0, |v| f64::from(v.max_hp));
    let seconds_to_win = |forecast: &AttackForecast, hp: f64| match forecast.damage_per_second {
        damage if damage > 0.0 => format!("{:.0} s", hp / damage),
        _ => "never".to_string(),
    };
    let row = |label: &str, me: String, them: String| {
        format!("<tr><td width=140>{label}</td><td width=65>{me}</td><td width=65>{them}</td></tr>")
    };
    let percent = |value: f64| format!("{value:.0}%");
    let rows = [
        row("", "me".into(), "target".into()),
        row(
            "Misses",
            percent(mine.miss_percent),
            percent(theirs.miss_percent),
        ),
        row(
            "Critical hits",
            percent(mine.critical_percent),
            percent(theirs.critical_percent),
        ),
        row(
            "Hits blocked",
            percent(mine.shield_percent),
            percent(theirs.shield_percent),
        ),
        row(
            "Damage per second",
            format!("{:.0}", mine.damage_per_second),
            format!("{:.0}", theirs.damage_per_second),
        ),
        row(
            "Max HP",
            format!("{:.0}", max_hp(gm)),
            format!("{:.0}", max_hp(target)),
        ),
        row(
            "Kills the other in",
            seconds_to_win(&mine, max_hp(target)),
            seconds_to_win(&theirs, max_hp(gm)),
        ),
    ];
    let html = format!(
        "<html><title>Fight Calculator</title><body><table>{}</table><br><center>{}</center>\
         </body></html>",
        rows.concat(),
        button("Retry", "fight_calculator_show", 95)
    );
    send_admin_html_content(world, client_id, &html);
    Ok(())
}
