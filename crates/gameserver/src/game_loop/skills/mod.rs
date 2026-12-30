//! Casting and learning skills, and their effects.

pub(crate) mod abnormal;
pub(crate) mod affect;
pub(crate) mod cast;
pub(crate) mod conditions;
pub(in crate::game_loop) mod cubic;
pub(in crate::game_loop) mod effect_point;
pub(crate) mod effects;
pub(crate) mod enchant;
pub mod expertise;
pub(crate) mod instant;
mod learning;
pub(crate) mod shots;
pub(crate) mod trainer;

pub(crate) use learning::{handle_request_acquire_skill, handle_request_acquire_skill_info};

use crate::model;
use crate::world::World;

/// Takes a skill away from a player and ends its effects.
///
/// The effects must be ended here. The bonuses of a passive skill are a hidden buff, and
/// [`super::stats::passive_skills::recompute_conditioned_passives`] only looks at the
/// passives that the player still has.
pub(crate) fn remove_player_skill(world: &mut World, object_id: i32, skill_id: i32) {
    if let Some(book) = world
        .objects
        .get_component_mut::<crate::model::components::skills::SkillBook>(&object_id)
    {
        book.0.remove(&skill_id);
    }
    effects::handle_buff_expire(world, object_id, skill_id);
}

/// A copy of the skill at this level, so that the caller can change the world while using
/// it. For enchanted skills there is `SkillData::get_enchanted`.
pub(crate) fn skill_by_id(world: &World, id: i32, level: i32) -> Option<model::skill::Skill> {
    world.data.skill_data.get(id, level).cloned()
}

/// The skills that using the item casts.
pub(crate) fn item_skills(world: &World, item_id: i32) -> Vec<(i32, i32)> {
    world
        .data
        .item_data
        .get(item_id)
        .map(|t| t.item_skills.clone())
        .unwrap_or_default()
}
