use super::apply_skill_effects;
use crate::game_loop::helpers::send_sm_to_player;
use crate::game_loop::items::cursed_weapon::blocks_support_skill;
use crate::game_loop::skills::cast::{is_reloading, set_item_skill_reuse};
use crate::game_loop::skills::skill_by_id;
use crate::model::components::skills::Buffs;
use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::model::skill::target::OperateType;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::world::World;

fn known_buffs(buffs: &Buffs) -> Vec<(i32, i32)> {
    buffs
        .0
        .iter()
        .filter(|a| !a.passive)
        .map(|a| (a.skill_id, a.skill_level))
        .collect()
}

/// The passive skills that can hold a trigger: learned ones, those of an armor
/// set, and those of the augmentation of the worn weapon.
fn known_passives(world: &World, oid: i32) -> Vec<(i32, i32)> {
    use crate::model::components::skills::{OptionSkills, SkillBook};
    let book = world.objects.get_component::<SkillBook>(&oid);
    let options = world.objects.get_component::<OptionSkills>(&oid);
    std::iter::chain(
        book.into_iter().flat_map(|book| &book.0),
        options.into_iter().flat_map(|options| &options.0),
    )
    .map(|(&skill_id, &level)| (skill_id, level))
    .filter(|&(skill_id, level)| {
        let skill = world.data.skill_data.get(skill_id, level);
        skill.is_some_and(|skill| skill.operate_type == OperateType::Passive)
    })
    .collect()
}

/// Each hit that the bearer takes may cast a skill on the bearer or on the attacker. The
/// effect comes from a buff (Mirage) or a passive skill (an armor set or the augmentation
/// of a weapon).
///
/// It does not work with damage over time, with damage from oneself, on a dead bearer, or
/// while the skill is reloading. The bearer is the caster.
pub(crate) fn fire_damage_received_triggers(
    world: &mut World,
    victim_oid: i32,
    attacker_oid: i32,
    damage: i32,
    is_dot: bool,
) {
    if is_dot || victim_oid == attacker_oid {
        return;
    }
    if crate::game_loop::helpers::is_dead(world, victim_oid) {
        return;
    }
    let mut carriers = known_passives(world, victim_oid);
    if let Some(buffs) = world.objects.get_component::<Buffs>(&victim_oid) {
        carriers.extend(known_buffs(buffs));
    }

    let attacker_is_playable = crate::game_loop::helpers::is_playable(world, attacker_oid);

    let mut fired: Vec<(i32, i32, bool)> = Vec::new();
    for (skill_id, skill_level) in carriers {
        let Some(carrier) = skill_by_id(world, skill_id, skill_level) else {
            continue;
        };
        for effect in &carrier.effects {
            let SkillEffect::TriggerSkillByDamage {
                min_damage,
                chance,
                skill_id: trigger_id,
                skill_level: trigger_level,
                hp_percent,
                attacker_playable_only,
                on_attacker,
            } = effect
            else {
                continue;
            };
            if *chance == 0 || *trigger_id == 0 || *trigger_level == 0 {
                continue;
            }
            if damage < *min_damage {
                continue;
            }
            if *attacker_playable_only && !attacker_is_playable {
                continue;
            }
            // The effect only works when the bearer has at most this share of HP.
            if *hp_percent < 100 {
                let share = world
                    .objects
                    .get_component::<Vitals>(&victim_oid)
                    .filter(|v| v.max_hp > 0)
                    .map(|v| v.cur_hp * 100.0 / v.max_hp as f64)
                    .unwrap_or(100.0);
                if share > *hp_percent as f64 {
                    continue;
                }
            }
            if *chance < 100 && world.roll(100) > *chance {
                continue;
            }
            fired.push((*trigger_id, *trigger_level, *on_attacker));
        }
    }

    for (trigger_id, trigger_level, on_attacker) in fired {
        let Some(trigger) = skill_by_id(world, trigger_id, trigger_level) else {
            continue;
        };
        if is_reloading(world, victim_oid, &trigger) {
            continue;
        }
        set_item_skill_reuse(world, victim_oid, &trigger);
        let target = if on_attacker {
            attacker_oid
        } else {
            victim_oid
        };
        cast_trigger_on(world, victim_oid, &[target], &trigger);
    }
}

/// Casts the skill on each target at once and for free. Targets that already have it at
/// this level or higher are skipped, so the hits do not renew it again and again.
fn cast_trigger_on(world: &mut World, caster_oid: i32, targets: &[i32], trigger: &Skill) {
    for &t in targets {
        let already = world.objects.get_component::<Buffs>(&t).is_some_and(|b| {
            b.0.iter()
                .any(|x| x.skill_id == trigger.id && x.skill_level >= trigger.level)
        });
        if already || blocks_support_skill(world, caster_oid, t, trigger) {
            continue;
        }
        apply_skill_effects(world, caster_oid, t, trigger);
    }
}

/// May cast the skills of an augmented weapon. `want` selects the ones that fit the event:
///
/// - a hit: `ATTACK`, and also `CRITICAL` if it is critical, as in aCis;
/// - a finished cast: `MAGIC` for a magic skill, `ATTACK` for a physical one.
///
/// The player is told about the activation. A skill that is still reloading is skipped.
fn fire_option_triggers(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    want: impl Fn(crate::data::option_data::OptionSkillType) -> bool,
) {
    let Some(reg) = world
        .objects
        .get_component::<crate::model::components::skills::OptionTriggers>(&caster_oid)
    else {
        return;
    };
    if reg.0.is_empty() {
        return;
    }
    let candidates: Vec<crate::data::option_data::OptionTrigger> =
        reg.0.values().filter(|t| want(t.kind)).copied().collect();

    let mut fired: Vec<(i32, i32)> = Vec::new();
    for t in candidates {
        if t.skill_id == 0 || t.skill_level == 0 {
            continue;
        }
        if (world.roll(100) as f64) < t.chance {
            fired.push((t.skill_id, t.skill_level));
        }
    }
    for (skill_id, skill_level) in fired {
        let Some(skill) = skill_by_id(world, skill_id, skill_level) else {
            continue;
        };
        if is_reloading(world, caster_oid, &skill) {
            continue;
        }
        set_item_skill_reuse(world, caster_oid, &skill);
        send_sm_to_player(
            world,
            caster_oid,
            sm_ids::S1_HAS_BEEN_ACTIVATED,
            &[SmParam::SkillName {
                id: skill.id,
                level: skill.level,
            }],
        );
        // The skill acts on whoever was hit or was the target of the cast.
        if !blocks_support_skill(world, caster_oid, target_oid, &skill) {
            apply_skill_effects(world, caster_oid, target_oid, &skill);
        }
    }
}

/// May cast the skills of an augmented weapon after a normal hit.
pub(crate) fn fire_option_attack_triggers(
    world: &mut World,
    attacker_oid: i32,
    target_oid: i32,
    crit: bool,
) {
    use crate::data::option_data::OptionSkillType;
    fire_option_triggers(world, attacker_oid, target_oid, |kind| match kind {
        OptionSkillType::Attack => true,
        OptionSkillType::Critical => crit,
        OptionSkillType::Magic => false,
    });
}

/// May cast the skills of an augmented weapon after a finished cast. Static skills do not
/// trigger any.
pub(crate) fn fire_option_cast_triggers(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    magic_type: i32,
) {
    use crate::data::option_data::OptionSkillType;
    if magic_type == 2 {
        return;
    }
    fire_option_triggers(world, caster_oid, target_oid, |kind| match kind {
        OptionSkillType::Magic => magic_type == 1,
        OptionSkillType::Attack => magic_type == 0,
        OptionSkillType::Critical => false,
    });
}
