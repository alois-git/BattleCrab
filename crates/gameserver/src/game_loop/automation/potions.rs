//! Auto potions, switched with `.apon` and `.apoff`. Once a second the server drinks
//! potions for each player who opted in and whose HP, CP or MP is below its threshold. Each
//! of the three has its own threshold, switch and list of potions.
//!
//! A potion is used like any other item, with its cast, cooldown and cost. A player who
//! carries none of the potions is told so every second, even at full health.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{hp_pair, send_message};
use crate::model::Player;
use crate::model::components::stats::{PlayerVitals, Vitals};
use crate::world::World;

use crate::game_loop::helpers::client_for_player;

/// In game ticks: once a second.
pub(crate) const TICK_PERIOD: u64 = 10;

/// `.apon` / `.potionon` and `.apoff` / `.potionoff`.
pub(crate) fn handle_voiced(world: &mut World, client_id: u32, player_oid: i32, command: &str) {
    let cfg = &world.cfg.auto_potions;
    if !cfg.enabled {
        return;
    }
    let level = world
        .objects
        .get_component::<Player>(&player_oid)
        .map_or(0, |p| p.level);
    if level < cfg.minimum_level {
        let text = format!(
            "You need to be at least {} to use auto potions.",
            cfg.minimum_level
        );
        send_message(world, client_id, &text);
        return;
    }
    match command {
        "apon" | "potionon" => {
            world.auto_potion_players.insert(player_oid);
            send_message(world, client_id, "Auto potions is enabled.");
        }
        _ => {
            world.auto_potion_players.remove(&player_oid);
            send_message(world, client_id, "Auto potions is disabled.");
        }
    }
}

pub(crate) fn tick(world: &mut World) {
    if !world.cfg.auto_potions.enabled || world.auto_potion_players.is_empty() {
        return;
    }
    let cfg = world.cfg.auto_potions.clone();
    let players: Vec<i32> = world.auto_potion_players.iter().copied().collect();
    for player_oid in players {
        // A player who is dead, offline or in an Olympiad match (without
        // `AutoPotionsInOlympiad`) is removed, and must type `.apon` again.
        let alive = world
            .objects
            .get_component::<Vitals>(&player_oid)
            .is_some_and(|v| !v.dead);
        let online = client_for_player(world, player_oid).is_some();
        let in_oly = crate::game_loop::olympiad::in_match(world, player_oid);
        if !alive || !online || (!world.cfg.auto_potions.in_olympiad && in_oly) {
            world.auto_potion_players.remove(&player_oid);
            continue;
        }
        run_for_player(world, player_oid, &cfg);
    }
}

fn run_for_player(world: &mut World, player_oid: i32, cfg: &crate::config::AutoPotionsConfig) {
    let hp = hp_pair(world, player_oid);
    let mp = world
        .objects
        .get_component::<Vitals>(&player_oid)
        .map(|v| (v.cur_mp, v.max_mp as f64));
    let cp = world
        .objects
        .get_component::<PlayerVitals>(&player_oid)
        .map(|v| (v.cur_cp, v.max_cp as f64));

    let mut carries_any = false;
    for (pool, label, pools) in [
        (&cfg.hp, "HP", hp),
        (&cfg.cp, "CP", cp),
        (&cfg.mp, "MP", mp),
    ] {
        let (Some((current, max)), true) = (pools, pool.enabled) else {
            continue;
        };
        let below = max > 0.0 && (current / max) * 100.0 < pool.percentage as f64;
        // Carrying a potion counts as success, even if it is not needed now. This only
        // decides whether the player is told that the potions ran out.
        for &item_id in &pool.item_ids {
            let Some(item_object_id) = inventory::carried_item(world, player_oid, item_id) else {
                continue;
            };
            carries_any = true;
            if below {
                crate::game_loop::items::use_item_by_object_id(world, player_oid, item_object_id);
                if let Some(cid) = client_for_player(world, player_oid) {
                    send_message(world, cid, &format!("Auto potion: Restored {label}."));
                }
                break;
            }
        }
    }
    if !carries_any && let Some(cid) = client_for_player(world, player_oid) {
        send_message(world, cid, "Auto potion: You are out of potions!");
    }
}

/// Drop a player from the loop (logout, and anything else that ends a session).
pub(crate) fn remove(world: &mut World, player_oid: i32) {
    world.auto_potion_players.remove(&player_oid);
}
