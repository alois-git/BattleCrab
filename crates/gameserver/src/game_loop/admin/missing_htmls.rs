//! Finds NPCs that players can talk to but that have no page of their own.
//!
//! - `//geomap_missing_htmls`: in the map tile of the GM.
//! - `//world_missing_htmls`: everywhere.
//! - `//next_missing_html`: teleports the GM to the first one.

use crate::game_loop::space::position::maybe_position;
use crate::world::World;

use super::send_message;

/// Types of NPC that nobody talks to.
fn is_excluded_type(type_name: &str) -> bool {
    matches!(
        type_name,
        "Artefact" | "BroadcastingTower" | "FlyTerrainObject"
    )
}

/// Whether there is a page for this NPC in the folder of its type.
fn has_own_html(root: &str, type_name: &str, npc_id: i32) -> bool {
    let folder = crate::game_loop::combat::target::own_html_folder(type_name).unwrap_or("default");
    crate::data::htm_cache::read_htm(format!("{root}data/html/{folder}/{npc_id}.htm")).is_some()
}

/// Every NPC without a page as `(npc_id, x, y, z)`, sorted by id. Only the first NPC of
/// each id counts. `bounds` is `(min_x, min_y, max_x, max_y)`, and NPCs exactly on the edge
/// are left out.
fn scan(world: &mut World, bounds: Option<(i32, i32, i32, i32)>) -> Vec<(i32, i32, i32, i32)> {
    use std::collections::BTreeMap;
    let mut found: BTreeMap<i32, (i32, i32, i32)> = BTreeMap::new();
    let mut npcs: Vec<i32> = Vec::new();
    world
        .objects
        .for_each_mut::<&crate::model::npc::Npc>(|n| npcs.push(n.object_id));

    for oid in npcs {
        let Some(npc) = world.objects.get_component::<crate::model::npc::Npc>(&oid) else {
            continue;
        };
        let npc_id = npc.npc_id;
        if found.contains_key(&npc_id) {
            continue; // `!results.contains(obj.getId())`
        }
        let Some(t) = world.data.npc_data.get(npc_id) else {
            continue;
        };
        if t.is_monster() || is_excluded_type(&t.type_name) || !t.talkable {
            continue;
        }
        // A script makes the window of this NPC, so it needs no page.
        if world.quests.first_talk_quest(npc_id).is_some() {
            continue;
        }
        let Some(pos) = world
            .objects
            .get_component::<crate::model::components::space::Position>(&oid)
        else {
            continue;
        };
        if let Some((min_x, min_y, max_x, max_y)) = bounds
            && !(pos.x > min_x && pos.x < max_x && pos.y > min_y && pos.y < max_y)
        {
            continue;
        }
        if !has_own_html(&world.data.root, &t.type_name, npc_id) {
            found.insert(npc_id, (pos.x, pos.y, pos.z));
        }
    }
    found
        .into_iter()
        .map(|(id, (x, y, z))| (id, x, y, z))
        .collect()
}

/// `//geomap_missing_htmls`: in the map tile of the GM.
pub(super) fn admin_geomap_missing_htmls(world: &mut World, client_id: u32, object_id: i32) {
    let Some(pos) = maybe_position(world, object_id) else {
        return;
    };
    let ((tx, ty), (min_x, min_y), (max_x, max_y)) = world.geo.geomap_tile(pos.x, pos.y);
    send_message(
        world,
        client_id,
        &format!("GeoMap: {tx}_{ty} ({min_x},{min_y} to {max_x},{max_y})"),
    );
    let results = scan(world, Some((min_x, min_y, max_x, max_y)));
    report(world, client_id, &results);
}

/// `//world_missing_htmls`: in the whole world.
pub(super) fn admin_world_missing_htmls(world: &mut World, client_id: u32) {
    send_message(world, client_id, "Missing htmls for the whole world.");
    let results = scan(world, None);
    report(world, client_id, &results);
}

/// `//next_missing_html`: teleports the GM to the first one.
pub(super) fn admin_next_missing_html(world: &mut World, client_id: u32, object_id: i32) {
    let results = scan(world, None);
    let Some(&(npc_id, x, y, z)) = results.first() else {
        return;
    };
    crate::game_loop::death::teleport_player(world, object_id, x, y, z);
    send_message(
        world,
        client_id,
        &format!("NPC {npc_id} does not have a default html."),
    );
}

fn report(world: &mut World, client_id: u32, results: &[(i32, i32, i32, i32)]) {
    for &(npc_id, ..) in results {
        send_message(
            world,
            client_id,
            &format!("NPC {npc_id} does not have a default html."),
        );
    }
    send_message(
        world,
        client_id,
        &format!("Found {} results.", results.len()),
    );
}

#[doc(hidden)]
#[cfg(test)]
pub(crate) fn scan_for_test(
    world: &mut World,
    bounds: Option<(i32, i32, i32, i32)>,
) -> Vec<(i32, i32, i32, i32)> {
    scan(world, bounds)
}
