//! What a cast does to each target besides its effects: reflection, PvP flags, hate, and
//! waking the monster.

use crate::game_loop::helpers::stat_add;
use crate::game_loop::npc::npc_template;
use crate::model::Player;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::world::World;
/// Whether the target reflects this debuff to its caster. The chance is one stat for magic
/// skills and another for physical skills. A debuff without an activation rate always
/// succeeds and is never reflected.
pub(super) fn calc_buff_debuff_reflection(
    world: &mut World,
    target_oid: i32,
    skill: &Skill,
) -> bool {
    use crate::model::stats::Stat;
    if !skill.is_debuff || skill.activate_rate == -1 {
        return false;
    }
    let stat = if skill.magic_type == 1 {
        Stat::ReflectSkillMagic
    } else {
        Stat::ReflectSkillPhysic
    };
    let chance = stat_add(world, target_oid, stat);
    if chance <= 0.0 {
        return false;
    }
    chance > world.roll(100) as f64
}

/// The extra effects that a skill has only against monsters (PvE) or only against players
/// (PvP). `None` when a monster casts, or when the target is neither.
pub(super) fn matchup_effects(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
) -> Option<Vec<SkillEffect>> {
    if !world.objects.has_component::<Player>(&caster_oid) {
        return None;
    }
    if world.objects.has_component::<Player>(&target_oid) {
        return Some(skill.pvp_effects.clone());
    }
    let attackable = npc_template(world, target_oid).is_some_and(|t| t.is_attackable_class());
    attackable.then(|| skill.pve_effects.clone())
}

#[cfg(test)]
pub(crate) fn apply_bad_skill_aggro_for_test(
    world: &mut World,
    player_object_id: i32,
    target_oid: i32,
    skill: &Skill,
) {
    apply_cast_consequences(world, player_object_id, target_oid, skill);
}
/// What a cast causes besides its effects on one target: the PvP flag, the hate of a
/// monster and its reaction.
pub(super) fn apply_cast_consequences(
    world: &mut World,
    player_object_id: i32,
    target_oid: i32,
    skill: &Skill,
) {
    // Some self buffs of monsters, such as NPC Ogre Spirit Totem (4091), count as harmful.
    // Their caster must not start to hate and hit itself.
    if target_oid == player_object_id {
        return;
    }
    let target_is_playable = crate::game_loop::helpers::is_playable(world, target_oid);
    let target_is_monster = !target_is_playable
        && npc_template(world, target_oid).is_some_and(|t| t.is_auto_attackable());
    if skill.is_bad() {
        // A harmful skill on a player, pet or servitor flags the caster. A monster gets
        // hate instead.
        if target_is_playable {
            crate::game_loop::combat::pvp::update_pvp_status_target(
                world,
                player_object_id,
                target_oid,
            );
        } else if target_is_monster {
            // A harmful skill always adds hate and makes the monster fight back, even when
            // the monster resisted it.
            //
            // A skill that lowers hate, such as Bluff, does not make the monster react. It
            // still adds the hate of its effect points below.
            if !skill.has_hate_effect() {
                crate::game_loop::combat::npc_wake_on_attacked(world, target_oid, player_object_id);
            }
            let hate = (-skill.effect_point) as f64;
            if hate != 0.0
                && let Some(aggro) = world
                    .objects
                    .get_component_mut::<crate::model::npc::AggroList>(&target_oid)
            {
                aggro.0.entry(player_object_id).or_default().hate += hate;
            }
        }
    } else {
        // Helping a monster, or a player who is flagged or red, flags the caster. Helping a
        // summon counts as helping its owner, and helping one's own summon does not flag.
        let helped_player = crate::game_loop::combat::pvp::acting_player(world, target_oid);
        let helps_somebody_else =
            helped_player != crate::game_loop::combat::pvp::acting_player(world, player_object_id);
        let target_is_flagged = crate::game_loop::combat::pvp::flag_of(world, helped_player) > 0
            || world
                .objects
                .get_component::<Player>(&helped_player)
                .is_some_and(|p| p.karma > 0);
        let flag_self = (skill.effect_point > 0 && target_is_monster)
            || (target_is_playable && helps_somebody_else && target_is_flagged);
        if flag_self {
            crate::game_loop::combat::pvp::update_pvp_status(world, player_object_id);
        }
    }
}
