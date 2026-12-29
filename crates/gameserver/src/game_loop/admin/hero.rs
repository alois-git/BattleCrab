//! Commands for heroes and nobles. `//sethero` makes the target a hero or takes it back,
//! `//givehero` lets somebody claim the title that they won in the Olympiad, and
//! `//setnoble` does the same as the first one for nobles.

use crate::game_loop::combat::target;
use crate::game_loop::helpers::{send_message, send_sm_bare_to_client};
use crate::model::Player;
use crate::model::components::skills::SkillBook;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// The target if it is a player, otherwise the GM. `None` without any target.
fn hero_target(world: &World, gm_object_id: i32) -> Option<i32> {
    let target = target::current(world, gm_object_id)?;
    Some(if world.objects.has_component::<Player>(&target) {
        target
    } else {
        gm_object_id
    })
}

/// `//sethero`: makes the target a hero or takes it back.
pub(super) fn admin_sethero(world: &mut World, client_id: u32, gm_object_id: i32) {
    let Some(target) = hero_target(world, gm_object_id) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    let now = world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(|p| p.is_hero);
    set_hero(world, target, !now);
}

/// `//givehero`: gives the target the hero title that they won in the Olympiad.
pub(super) fn admin_givehero(world: &mut World, client_id: u32, gm_object_id: i32) {
    let Some(target) = hero_target(world, gm_object_id) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    // Already a hero.
    if world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(|p| p.is_hero)
    {
        send_message(
            world,
            client_id,
            "This player has already claimed the hero status.",
        );
        return;
    }
    // Only somebody who won the title in the Olympiad can claim it.
    if !world.olympiad.is_unclaimed_hero(target) {
        send_message(
            world,
            client_id,
            "This player cannot claim the hero status.",
        );
        return;
    }
    crate::game_loop::olympiad::claim_hero(world, target);
}

/// Makes a player a hero or takes it back. The hero skills are only given while the base
/// class is active.
pub(crate) fn set_hero(world: &mut World, target: i32, hero: bool) {
    let on_base = world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(|p| p.base_class_id == p.class_id);
    let hero_skills: Vec<(i32, i32)> = world.data.skill_trees.hero_skills().to_vec();
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&target) {
        if hero && on_base {
            for (id, level) in &hero_skills {
                book.0.insert(*id, *level);
            }
        } else {
            for (id, _) in &hero_skills {
                book.0.remove(id);
            }
        }
    }
    // Heroes glow, and so do GMs when `hero_aura` is set.
    let gm_aura = world.data.gm.hero_aura;
    let is_gm = world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(|p| p.is_gm(&world.data));
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.is_hero = hero;
        p.hero_aura = hero || (is_gm && gm_aura);
    }
    crate::game_loop::clans::clan_skills::refresh_social_rank(world, target);
    super::skills::refresh_skill_list(world, target);
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
}

/// `//setnoble`: makes the target a noble or takes it back.
pub(super) fn admin_setnoble(world: &mut World, client_id: u32, gm_object_id: i32) {
    let Some(target) = hero_target(world, gm_object_id) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    let now = world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(|p| p.is_noble);
    set_noble(world, target, !now);
    let msg = if now {
        "You are no longer a noblesse."
    } else {
        "You are now a noblesse."
    };
    if let Some(cid) = crate::game_loop::helpers::client_for_player(world, target) {
        send_message(world, cid, msg);
    }
}

/// Makes a player a noble or takes it back. Unlike the hero skills, the skills of a noble
/// also work on a subclass.
pub(crate) fn set_noble(world: &mut World, target: i32, noble: bool) {
    let noble_skills: Vec<(i32, i32)> = world.data.skill_trees.noble_skills().to_vec();
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&target) {
        if noble {
            for (id, level) in &noble_skills {
                book.0.insert(*id, *level);
            }
        } else {
            for (id, _) in &noble_skills {
                book.0.remove(id);
            }
        }
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.is_noble = noble;
    }
    crate::game_loop::clans::clan_skills::refresh_social_rank(world, target);
    super::skills::refresh_skill_list(world, target);
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
}
