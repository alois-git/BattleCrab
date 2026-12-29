//! Tests of quests and of features close to them, split by quest numbers. This file holds
//! the helpers.

mod class_quest_kill_credit;
mod class_transfer;
mod ct0_ai_talkers;
mod ct0_batch1_sagas;
mod ct0_batch1a;
mod ct0_batch1b;
mod ct0_batch1c;
mod ct0_batch1d;
mod ct0_batch2;
mod ct0_clan;
mod ct0_class_change;
mod ct0_monster_ais;
mod ct0_pets;
mod ct0_q222_q263;
mod ct0_q264_q299;
mod ct0_q303_q331;
mod ct0_q333_q336;
mod ct0_q337_q347;
mod ct0_q348_q362;
mod ct0_q363_q379;
mod ct0_q380_q432;
mod ct0_q601_q619;
mod ct0_q620_q688;
mod ct0_q662_q663;
mod ct0_q999;
mod ct0_reference;
mod engine;
mod quest_walks;
mod quest_window;
mod shops;
mod trials;
mod tutorial;

use super::*;
use crate::game_loop::character::inventory;
use crate::game_loop::commerce::shop;
use crate::game_loop::{npc, quests};

// Helpers that play a quest through the links of its pages and compare the answer with the
// page on disk. The player is 3001 (client 1).

const DIST_Q: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../dist/game/data/scripts/quests/"
);
/// The test player of [`world_with_player`] (client 1).
const PLAYER: i32 = 3001;

/// The shipped page as the client must receive it.
fn page(quest: &str, file: &str, npc_oid: i32) -> String {
    crate::data::htm_cache::read_htm(format!("{DIST_Q}{quest}/{file}"))
        .unwrap_or_else(|| panic!("missing {quest}/{file}"))
        .replace("%objectId%", &npc_oid.to_string())
        .replace("%playername%", &format!("P{PLAYER}"))
}

fn last_html(pkts: &[Vec<u8>]) -> Option<String> {
    pkts.iter().rev().find_map(|p| decode_npc_html(p))
}

/// Talks to an NPC about a quest, like a click in the list of quests. Returns the page, if
/// any.
fn talk(world: &mut World, rx: &mut Rx, npc_oid: i32, quest: &str) -> Option<String> {
    drain(rx);
    bypass_from_open_page(world, 1, &format!("npc_{npc_oid}_Script {quest}"));
    last_html(&drain(rx))
}

/// A click on a quest page (`Script <Name> <event>`), sent to the last NPC talked to. It is
/// allowed without having opened the page, because the quest tests often skip pages.
fn event(world: &mut World, rx: &mut Rx, quest: &str, ev: &str) -> Option<String> {
    drain(rx);
    bypass_from_open_page(world, 1, &format!("Script {quest} {ev}"));
    last_html(&drain(rx))
}

type Rx = tokio::sync::mpsc::UnboundedReceiver<bytes::Bytes>;

fn world_with_player(level: i32) -> (World, Rx) {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = level;
    drain_db(&mut db_rx);
    (world, rx)
}

/// Set the test player's class id (`PlayerClass` ordinal).
fn set_class(world: &mut World, class_id: i32) {
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .class_id = class_id;
}

/// Give `player` a STARTED `quest` at `cond`, to enter a mid-quest stage
/// without replaying the chain.
fn seed_started(world: &mut World, player: i32, quest: &str, cond: i32) {
    let q = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&player)
        .unwrap();
    let qs = q.0.entry(quest.to_string()).or_default();
    qs.state = model::quest::state::STARTED;
    qs.vars.insert("cond".into(), cond.to_string());
}

/// Put `item_id` straight into the RHand paperdoll. Bypasses `equip_item`,
/// which would need full weapon templates for these quest items.
fn equip_weapon_row(world: &mut World, player: i32, item_id: i32) {
    let row = item_row(90000, item_id, 1, model::inventory::PaperdollSlot::RHand);
    world
        .objects
        .add_components(&player, Inventory::from_rows(&[row]));
}

/// Sets the condition of a quest, to jump into the middle of it.
fn set_quest_cond(world: &mut World, player: i32, quest: &str, cond: i32) {
    if let Some(q) = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&player)
        && let Some(qs) = q.0.get_mut(quest)
    {
        qs.vars.insert("cond".to_string(), cond.to_string());
    }
}

fn inject(world: &mut World, oid: i32, obj: i32, item: i32, count: i64) {
    let World { objects, data, .. } = world;
    objects
        .get_component_mut::<Inventory>(&oid)
        .unwrap()
        .add_item(&data.item_data, obj, item, count);
}
