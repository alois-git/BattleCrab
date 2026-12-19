//! Quest and quest-adjacent tests, split by the dist's own quest-number
//! blocks; the helpers every block needs live here.

mod class_quests;
mod class_transfer;
mod collection;
mod ct0_batch1_sagas;
mod ct0_batch1a;
mod ct0_batch1b;
mod ct0_batch1c;
mod ct0_batch1d;
mod ct0_batch2;
mod ct0_q222_q263;
mod ct0_reference;
mod engine;
mod high_level;
mod hunting;
mod shops;
mod trials;
mod tutorial;

use super::*;
use crate::game_loop::character::inventory;
use crate::game_loop::commerce::shop;
use crate::game_loop::items::ground_items;
use crate::game_loop::{npc, quests};

// --- CT_0 quest test kit (see docs/pure-interlude/quest_port_brief.md) ----
//
// Drive a ported quest through the bypasses CT_0's htmls carry and compare
// the served page with the shipped file. Player 3001 (client 1).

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

/// Talk to `quest` at `npc_oid` the way the CT_0 chooser link does
/// (`npc_<oid>_Script <Name>`); the served html, if any.
fn talk(world: &mut World, rx: &mut Rx, npc_oid: i32, quest: &str) -> Option<String> {
    drain(rx);
    handle_request_bypass_to_server(
        world,
        1,
        &bypass_body(&format!("npc_{npc_oid}_Script {quest}")),
    );
    last_html(&drain(rx))
}

/// A quest-page button: the bare `Script <Name> <event>` bypass, routed to
/// the last NPC talked to.
fn event(world: &mut World, rx: &mut Rx, quest: &str, ev: &str) -> Option<String> {
    drain(rx);
    handle_request_bypass_to_server(world, 1, &bypass_body(&format!("Script {quest} {ev}")));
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

// ---------------------------------------------------------------------------

/// Put `item_id` straight into the RHand paperdoll. Bypasses `equip_item`,
/// which would need full weapon templates for these quest items.
fn equip_weapon_row(world: &mut World, player: i32, item_id: i32) {
    let row = item_row(90000, item_id, 1, model::inventory::PaperdollSlot::RHand);
    world
        .objects
        .add_components(&player, Inventory::from_rows(&[row]));
}

fn quest_memo(world: &World, player: i32, quest: &str) -> i32 {
    world
        .objects
        .get_component::<model::components::social::Quests>(&player)
        .and_then(|q| q.0.get(quest))
        .and_then(|qs| qs.vars.get("memoState"))
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(0)
}

/// Force a quest's cond directly — used to jump into a mid-quest stage without
/// replaying the whole chain.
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
