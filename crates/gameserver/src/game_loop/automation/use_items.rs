//! The automatic use of items, a healing potion, buffs and attack skills, in this order,
//! every 300 ms. Their pages are `.playitems`, `.playpotion` and `.playskills`.
//!
//! Only buffs also work in a peace zone, so a player can prepare in town. An item that ran
//! out or a skill that was forgotten is removed from the player's list.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::helpers::{hp_pair, send_npc_html};
use crate::game_loop::skills::item_skills;
use crate::model::Player;
use crate::model::components::player::{AutoPlaySettings, AutoUseSettings};
use crate::model::components::skills::SkillBook;
use crate::model::inventory::Inventory;
use crate::world::World;

use crate::game_loop::helpers::client_for_player;

pub(crate) fn tick(world: &mut World) {
    if !world.cfg.auto_play.enabled {
        return;
    }
    let active: Vec<i32> = world
        .in_game_player_oids()
        .filter(|oid| {
            crate::game_loop::automation::play::settings(world, *oid)
                .is_some_and(|s: AutoPlaySettings| s.active)
        })
        .collect();
    for player_oid in active {
        run_for_player(world, player_oid);
    }
}

fn run_for_player(world: &mut World, player_oid: i32) {
    let blocked = world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.sitting || p.is_mounted())
        || is_dead(world, player_oid)
        || crate::game_loop::abnormal::is_blocked_from_actions(world, player_oid)
        || crate::game_loop::abnormal::is_control_blocked(world, player_oid);
    if blocked {
        return;
    }
    let in_peace = crate::game_loop::space::zones::has_zone_flag(
        world,
        player_oid,
        crate::data::zone_data::ZoneKind::Peace,
    );

    if world.cfg.auto_play.item && !in_peace {
        use_supply_items(world, player_oid);
    }
    if world.cfg.auto_play.potion && !in_peace {
        use_potion(world, player_oid);
    }
    if world.cfg.auto_play.skill {
        cast_buffs(world, player_oid);
        if !in_peace {
            cast_attack_skills(world, player_oid);
        }
    }
}

/// Uses each configured item whose effect the player does not have yet. Items that ran out
/// leave the list.
fn use_supply_items(world: &mut World, player_oid: i32) {
    let ids = setting_list(world, player_oid, |s| &s.supply_items);
    for item_id in ids {
        let Some(item_object_id) = inventory::carried_item(world, player_oid, item_id) else {
            forget_item(world, player_oid, item_id);
            continue;
        };
        if item_skills(world, item_id)
            .iter()
            .any(|&(sid, _)| crate::game_loop::abnormal::has_buff(world, player_oid, sid))
        {
            continue;
        }
        crate::game_loop::items::use_item_by_object_id(world, player_oid, item_object_id);
    }
}

/// Drinks the chosen healing potion when the HP are below `potion_percent`. A potion that
/// has run out is removed from the setting.
fn use_potion(world: &mut World, player_oid: i32) {
    let percent = crate::game_loop::automation::play::settings(world, player_oid)
        .map(|s| s.potion_percent)
        .unwrap_or(0);
    if percent <= 0 {
        return;
    }
    let Some((cur, max)) = hp_pair(world, player_oid) else {
        return;
    };
    if max <= 0.0 || (cur / max) * 100.0 >= percent as f64 {
        return;
    }
    let item_id = world
        .objects
        .get_component::<AutoUseSettings>(&player_oid)
        .map_or(0, |s| s.potion_item);
    if item_id <= 0 {
        return;
    }
    let Some(item_object_id) = inventory::carried_item(world, player_oid, item_id) else {
        let mut s = settings(world, player_oid);
        s.potion_item = 0;
        store(world, player_oid, s);
        return;
    };
    crate::game_loop::items::use_item_by_object_id(world, player_oid, item_object_id);
}

/// Casts missing buffs, also in town. Forgotten skills leave the list.
fn cast_buffs(world: &mut World, player_oid: i32) {
    let ids = setting_list(world, player_oid, |s| &s.buffs);
    for skill_id in ids {
        if known_level(world, player_oid, skill_id).is_none() {
            forget_skill(world, player_oid, skill_id, true);
            continue;
        }
        if crate::game_loop::abnormal::has_buff(world, player_oid, skill_id) {
            continue;
        }
        if busy_casting(world, player_oid) {
            return; // one cast at a time
        }
        cast(world, player_oid, skill_id);
        return;
    }
}

/// Casts one attack skill per pass at a living, hostile target outside a peace zone.
fn cast_attack_skills(world: &mut World, player_oid: i32) {
    let ids = setting_list(world, player_oid, |s| &s.skills);
    if ids.is_empty() {
        return;
    }
    let Some(target) = crate::game_loop::combat::target::current(world, player_oid) else {
        return;
    };
    if target == player_oid
        || is_dead(world, target)
        || crate::game_loop::space::zones::has_zone_flag(
            world,
            target,
            crate::data::zone_data::ZoneKind::Peace,
        )
    {
        return;
    }
    for skill_id in ids {
        if known_level(world, player_oid, skill_id).is_none() {
            forget_skill(world, player_oid, skill_id, false);
            continue;
        }
        if busy_casting(world, player_oid) {
            return;
        }
        cast(world, player_oid, skill_id);
        return;
    }
}

/// The pages `.playskills`, `.playitems` and `.playpotion`. Each lists what the player can
/// add and what is already on the list.
pub(crate) fn handle_voiced(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    command: &str,
    args: &[&str],
) {
    let allowed = match command {
        "playskills" => world.cfg.auto_play.skill,
        "playitems" => world.cfg.auto_play.item,
        "playpotion" => world.cfg.auto_play.potion,
        _ => false,
    };
    if !allowed {
        return;
    }
    if let Some(&id) = args.first()
        && let Ok(id) = id.parse::<i32>()
    {
        toggle(world, player_oid, command, id);
    }
    send_page(world, client_id, player_oid, command);
}

fn toggle(world: &mut World, player_oid: i32, command: &str, id: i32) {
    let mut s = settings(world, player_oid);
    match command {
        "playskills" => {
            if world.cfg.auto_play.disabled_skills.contains(&id) {
                return;
            }
            // A skill the player casts on themselves counts as a buff, any other as an
            // attack skill.
            let is_buff = world
                .data
                .skill_data
                .get(id, known_level(world, player_oid, id).unwrap_or(1))
                .is_some_and(|sk| sk.target_type == crate::model::skill::target::TargetType::Self_);
            let list = if is_buff { &mut s.buffs } else { &mut s.skills };
            if let Some(pos) = list.iter().position(|&x| x == id) {
                list.remove(pos);
            } else {
                list.push(id);
            }
        }
        "playitems" => {
            if world.cfg.auto_play.disabled_items.contains(&id) {
                return;
            }
            if let Some(pos) = s.supply_items.iter().position(|&x| x == id) {
                s.supply_items.remove(pos);
            } else {
                s.supply_items.push(id);
            }
        }
        _ => {
            // The potion is a single slot: picking the current one clears it.
            s.potion_item = if s.potion_item == id { 0 } else { id };
        }
    }
    store(world, player_oid, s);
}

fn send_page(world: &World, client_id: u32, player_oid: i32, command: &str) {
    let (file, rows) = match command {
        "playskills" => ("Skills.htm", skill_rows(world, player_oid)),
        "playitems" => ("Items.htm", item_rows(world, player_oid)),
        _ => ("Potion.htm", potion_rows(world, player_oid)),
    };
    let html = crate::data::htm_cache::read_htm_for(
        world,
        player_oid,
        format!("{}data/html/mods/AutoPlay/{file}", world.data.root),
    )
    .unwrap_or_else(|| "<html><body>%list%</body></html>".to_string())
    .replace("%list%", &rows);
    send_npc_html(world, client_id, 0, &html);
}

fn skill_rows(world: &World, player_oid: i32) -> String {
    let s = settings(world, player_oid);
    let mut ids: Vec<(i32, i32)> = world
        .objects
        .get_component::<SkillBook>(&player_oid)
        .map(|b| b.0.iter().map(|(id, lv)| (*id, *lv)).collect())
        .unwrap_or_default();
    ids.sort_unstable();
    let mut out = String::new();
    for (id, level) in ids {
        if world.cfg.auto_play.disabled_skills.contains(&id) {
            continue;
        }
        let on = s.buffs.contains(&id) || s.skills.contains(&id);
        let name = world
            .data
            .skill_data
            .get(id, level)
            .map(|sk| sk.name.clone())
            .unwrap_or_else(|| format!("Skill {id}"));
        out.push_str(&row(&name, on, "playskills", id));
    }
    out
}
fn inventory_item_ids(world: &World, player_oid: i32) -> Vec<i32> {
    world
        .objects
        .get_component::<Inventory>(&player_oid)
        .map(|inv| inv.items().iter().map(|i| i.item_id).collect())
        .unwrap_or_default()
}
fn item_rows(world: &World, player_oid: i32) -> String {
    let s = settings(world, player_oid);
    let mut ids: Vec<i32> = inventory_item_ids(world, player_oid);
    ids.sort_unstable();
    ids.dedup();
    let mut out = String::new();
    for id in ids {
        if world.cfg.auto_play.disabled_items.contains(&id) {
            continue;
        }
        // Only an item that *does* something on use can be auto-used.
        if item_skills(world, id).is_empty() {
            continue;
        }
        let name = item_name(world, id);
        out.push_str(&row(&name, s.supply_items.contains(&id), "playitems", id));
    }
    out
}

fn potion_rows(world: &World, player_oid: i32) -> String {
    let s = settings(world, player_oid);
    let mut ids: Vec<i32> = inventory_item_ids(world, player_oid);
    ids.sort_unstable();
    ids.dedup();
    let mut out = String::new();
    for id in ids {
        if item_skills(world, id).is_empty() {
            continue;
        }
        out.push_str(&row(
            &item_name(world, id),
            s.potion_item == id,
            "playpotion",
            id,
        ));
    }
    out
}

fn row(name: &str, on: bool, command: &str, id: i32) -> String {
    let box_img = if on {
        "L2UI.CheckBox_checked"
    } else {
        "L2UI.CheckBox"
    };
    format!(
        "<tr><td><img src=\"{box_img}\" width=16 height=16></td>\
         <td><a action=\"bypass voice .{command} {id}\">{name}</a></td></tr>"
    )
}

pub(crate) fn settings(world: &World, player_oid: i32) -> AutoUseSettings {
    world
        .objects
        .get_component::<AutoUseSettings>(&player_oid)
        .cloned()
        .unwrap_or_default()
}

/// One of the lists, copied, because the callers change the world while they go through it.
fn setting_list(
    world: &World,
    player_oid: i32,
    pick: fn(&AutoUseSettings) -> &Vec<i32>,
) -> Vec<i32> {
    world
        .objects
        .get_component::<AutoUseSettings>(&player_oid)
        .map(|s| pick(s).clone())
        .unwrap_or_default()
}

fn store(world: &mut World, player_oid: i32, s: AutoUseSettings) {
    world.objects.add_components(&player_oid, s);
}

fn forget_item(world: &mut World, player_oid: i32, item_id: i32) {
    let mut s = settings(world, player_oid);
    s.supply_items.retain(|&x| x != item_id);
    store(world, player_oid, s);
}

fn forget_skill(world: &mut World, player_oid: i32, skill_id: i32, buff: bool) {
    let mut s = settings(world, player_oid);
    if buff {
        s.buffs.retain(|&x| x != skill_id);
    } else {
        s.skills.retain(|&x| x != skill_id);
    }
    store(world, player_oid, s);
}

fn item_name(world: &World, item_id: i32) -> String {
    world
        .data
        .item_data
        .get(item_id)
        .map(|t| t.name.clone())
        .unwrap_or_else(|| format!("Item {item_id}"))
}

fn known_level(world: &World, player_oid: i32, skill_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<SkillBook>(&player_oid)
        .and_then(|b| b.0.get(&skill_id).copied())
}

fn busy_casting(world: &World, player_oid: i32) -> bool {
    world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&player_oid)
}

fn cast(world: &mut World, player_oid: i32, skill_id: i32) {
    if let Some(cid) = client_for_player(world, player_oid) {
        crate::game_loop::skills::cast::use_magic(world, cid, player_oid, skill_id, false, false);
    }
}
