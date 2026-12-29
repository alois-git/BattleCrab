//! Charm of Courage: the next death on a battlefield costs no exp. It works until then, or
//! until its owner is resurrected or leaves the game.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers;
use crate::game_loop::items::destroy_used_item;
use crate::model::components::player::CharmOfCourage;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::world::World;

pub(crate) fn is_active(world: &World, player_oid: i32) -> bool {
    world.objects.has_component::<CharmOfCourage>(&player_oid)
}

/// The charms have a grade, and each grade is for one range of levels.
pub(crate) fn use_charm(world: &mut World, client_id: u32, player_oid: i32, item_object_id: i32) {
    let Some(item_id) = inventory::item_id_of(world, player_oid, item_object_id) else {
        return;
    };
    let charm_grade = world
        .data
        .item_data
        .get(item_id)
        .map_or(0, |item| item.crystal_type.level());
    let level = helpers::level_of(world, player_oid).unwrap_or(1);
    if charm_grade != grade_for_level(level) {
        helpers::send_sm_to_client(
            world,
            client_id,
            sm_ids::S1_CANNOT_BE_USED_DUE_TO_UNSUITABLE_TERMS,
            &[SmParam::ItemName(item_id)],
        );
        return;
    }
    destroy_used_item(world, player_oid, item_object_id);
    world.objects.add_components(&player_oid, CharmOfCourage);
    helpers::send_sm_to_client(
        world,
        client_id,
        sm_ids::THE_EFFECTS_OF_S1_FLOW_THROUGH_YOU,
        &[SmParam::ItemName(item_id)],
    );
    helpers::send_etc_status_update(world, client_id, player_oid);
}

fn grade_for_level(level: i32) -> i32 {
    const FIRST_LEVEL_OF_GRADES: [i32; 5] = [20, 40, 52, 61, 76];
    FIRST_LEVEL_OF_GRADES
        .iter()
        .filter(|first_level| level >= **first_level)
        .count() as i32
}

/// Whether the player had a charm. It is gone now.
pub(super) fn use_up(world: &mut World, player_oid: i32) -> bool {
    if !is_active(world, player_oid) {
        return false;
    }
    world
        .objects
        .remove_component::<CharmOfCourage>(&player_oid);
    if let Some(client_id) = helpers::client_for_player(world, player_oid) {
        helpers::send_etc_status_update(world, client_id, player_oid);
    }
    true
}
