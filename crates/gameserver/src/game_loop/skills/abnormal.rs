//! What the buffs and debuffs on a creature stop it from doing: attack, cast, move, be
//! healed and so on.
//!
//! Each [`ActiveBuff`] carries the flags of its skill ([`Skill::effect_flags`]). The flags
//! of a creature are those of all its buffs together, computed when they are needed.

use crate::model::components::skills::Buffs;
use crate::model::skill::effect_flag;
use crate::world::World;

/// The combined flags of all buffs on the creature.
pub(crate) fn flags_of(world: &World, object_id: i32) -> u32 {
    world
        .objects
        .get_component::<Buffs>(&object_id)
        .map(|b| b.0.iter().fold(0, |acc, buff| acc | buff.effect_flags))
        .unwrap_or(0)
}

/// Stunned, asleep or paralyzed: the creature cannot attack, cast or move.
pub(crate) fn is_blocked_from_actions(world: &World, object_id: i32) -> bool {
    admin_paralyzed(world, object_id)
        // A character who is just sitting down cannot act for 2.5 seconds.
        || world
            .objects
            .has_component::<crate::model::components::combat::SitBlock>(&object_id)
        || flags_of(world, object_id) & effect_flag::BLOCK_ACTIONS != 0
}

/// Buffs are refused, debuffs still work.
pub(crate) fn is_buff_blocked(world: &World, object_id: i32) -> bool {
    flags_of(world, object_id) & effect_flag::BUFF_BLOCK != 0
}

/// Whether a buff of this skill is active, at any level.
pub(crate) fn has_buff(world: &World, object_id: i32, skill_id: i32) -> bool {
    world
        .objects
        .get_component::<Buffs>(&object_id)
        .is_some_and(|b| b.0.iter().any(|e| e.skill_id == skill_id))
}

/// A pacified monster does not attack on sight, even if its template is aggressive.
pub(crate) fn is_pacified(world: &World, object_id: i32) -> bool {
    flags_of(world, object_id) & effect_flag::PASSIVE != 0
}

/// Whether the creature is locked in Antharas' nest and cannot escape by scroll or skill.
pub(crate) fn cannot_escape(world: &World, object_id: i32) -> bool {
    crate::scripts::antharas::is_locked_in_nest(world, object_id)
}

/// The visual effects of all buffs on the creature, each one once, in the order of the
/// buffs.
pub(crate) fn visual_effects(world: &World, object_id: i32) -> Vec<i16> {
    let mut out: Vec<i16> = Vec::new();
    // The effects that a GM has set with `//ave_abnormal` come first.
    if let Some(admin) = world
        .objects
        .get_component::<crate::model::components::player::AdminVisuals>(&object_id)
    {
        out.extend(admin.0.iter().copied());
    }
    if let Some(buffs) = world.objects.get_component::<Buffs>(&object_id) {
        // A buff that is hidden from its owner shows no visual effect either.
        for buff in buffs.0.iter().filter(|b| b.displayed) {
            for &id in &buff.abnormal_visuals {
                if !out.contains(&id) {
                    out.push(id);
                }
            }
        }
    }
    out
}

/// Shows the current visual effects to the player and to everyone nearby. They are part of
/// `UserInfo` and `CharInfo`, so both are sent again.
pub(crate) fn refresh_visuals(world: &mut World, object_id: i32) {
    if !world
        .objects
        .has_component::<crate::model::Player>(&object_id)
    {
        return;
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, object_id);
}

/// Sends the visual effects one tick later.
///
/// Mounting, dismounting and transforming make the client build a new model without visual
/// effects. If the effects were sent together with that change, the client would apply them
/// to the old model and they would be lost.
pub(crate) fn schedule_visual_refresh(world: &mut World, object_id: i32) {
    world.scheduler.schedule(
        world.tick + 1,
        crate::scheduler::ScheduledTask::RefreshVisuals { object_id },
    );
}

/// Silenced: the creature cannot cast magic skills.
pub(crate) fn is_muted(world: &World, object_id: i32) -> bool {
    flags_of(world, object_id) & effect_flag::MUTED != 0
}

/// The creature cannot use physical skills.
pub(crate) fn is_physical_muted(world: &World, object_id: i32) -> bool {
    flags_of(world, object_id) & effect_flag::PHYSICAL_MUTED != 0
}

/// MP can neither be drained nor restored.
pub(crate) fn is_mp_blocked(world: &World, object_id: i32) -> bool {
    flags_of(world, object_id) & effect_flag::MP_BLOCK != 0
}

/// Every debuff fails. GM invulnerability is not included.
pub(crate) fn is_debuff_blocked(world: &World, object_id: i32) -> bool {
    flags_of(world, object_id) & effect_flag::DEBUFF_BLOCK != 0
}

/// A feared creature does not obey its player: clicks, skills, items and orders are
/// refused.
pub(crate) fn is_control_blocked(world: &World, object_id: i32) -> bool {
    flags_of(world, object_id) & effect_flag::FEAR != 0
}

/// Damage to HP is refused, for example under Celestial Shield. GM invulnerability is not
/// included.
pub(crate) fn is_hp_blocked(world: &World, object_id: i32) -> bool {
    flags_of(world, object_id) & effect_flag::HP_BLOCK != 0
}

/// Frozen by a GM with `//para`.
fn admin_paralyzed(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&object_id)
        .is_some_and(|f| f.paralyzed)
}

/// Whether the creature cannot cast at all. Movement and normal attacks have their own
/// checks.
pub(crate) fn all_skills_disabled(world: &World, object_id: i32) -> bool {
    world
        .objects
        .has_component::<crate::model::components::combat::SkillsDisabled>(&object_id)
        || is_blocked_from_actions(world, object_id)
}

pub(crate) fn is_movement_disabled(world: &World, object_id: i32) -> bool {
    admin_paralyzed(world, object_id)
        || world
            .objects
            .has_component::<crate::model::components::combat::Immobilized>(&object_id)
        // A character who carries too much cannot move until they drop something.
        || crate::game_loop::stats::weight::is_overloaded(world, object_id)
        || flags_of(world, object_id)
            & (effect_flag::BLOCK_ACTIONS | effect_flag::ROOTED | effect_flag::IMMOBILIZED)
            != 0
}
