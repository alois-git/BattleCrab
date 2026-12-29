//! The level and the display name of a creature, player or NPC.

use crate::game_loop::{helpers, npc};
use crate::world::World;

/// The level of a creature, or 1 if it is unknown. A cubic has the level of its owner.
pub(crate) fn creature_level(world: &World, oid: i32) -> i32 {
    if let Some(c) = world
        .objects
        .get_component::<crate::model::components::summons::CubicOf>(&oid)
    {
        return world
            .objects
            .get_component::<crate::model::Player>(&c.owner_object_id)
            .map(|p| p.level)
            .unwrap_or(1);
    }
    if crate::game_loop::combat::is_npc_oid(oid) {
        npc::npc_template(world, oid).map(|t| t.level).unwrap_or(1)
    } else {
        world
            .objects
            .get_component::<crate::model::Player>(&oid)
            .map(|p| p.level)
            .unwrap_or(1)
    }
}

/// Who gets the credit for what `oid` does: the owner of a cubic, and any other
/// creature itself.
pub(crate) fn credited_creature(world: &World, oid: i32) -> i32 {
    world
        .objects
        .get_component::<crate::model::components::summons::CubicOf>(&oid)
        .map_or(oid, |cubic| cubic.owner_object_id)
}

#[cfg(test)]
pub(crate) fn creature_level_for_test(world: &World, oid: i32) -> i32 {
    creature_level(world, oid)
}

pub(crate) fn creature_name(world: &World, oid: i32) -> String {
    if crate::game_loop::combat::is_npc_oid(oid) {
        npc::npc_name_or_empty(world, oid)
    } else {
        helpers::player_name_or_empty(world, oid)
    }
}
