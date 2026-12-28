//! The skills an equipped weapon, armour or jewel gives its wearer, and the ones
//! a weapon casts by itself on a critical hit or on a spell.
//!
//! As in C4 (`CCreature::ValidateAttachedSkills`), an item above the grade of
//! the wearer gives nothing. The skills live in the `SkillBook` next to the
//! learned ones, like those of an armour set, and are never saved.

use crate::data::GameData;
use crate::data::item_data::template::WornItemSkills;
use crate::game_loop::skills::effects::apply_skill_effects;
use crate::game_loop::skills::expertise::expertise_level;
use crate::game_loop::skills::skill_by_id;
use crate::model::components::skills::SkillBook;
use crate::model::components::stats::Vitals;
use crate::model::inventory::{Inventory, PaperdollSlot};
use crate::model::skill::Skill;
use crate::model::skill::target::OperateType;
use crate::world::World;

const ENCHANT_THAT_UNLOCKS_THE_SKILL: i32 = 4;

/// `(skill_id, level)` of every skill the worn items give right now, sorted by
/// id. When two items give the same skill, the higher level counts.
pub(crate) fn skills_from_worn_items(
    data: &GameData,
    book: &SkillBook,
    inventory: &Inventory,
) -> Vec<(i32, i32)> {
    let expertise = expertise_level(book);
    let mut levels = std::collections::BTreeMap::<i32, i32>::new();
    for item in inventory.equipped_items() {
        let Some(template) = data.item_data.get(item.item_id) else {
            continue;
        };
        if template.crystal_type.level() > expertise {
            continue;
        }
        let unlocked_by_enchant = data
            .item_data
            .worn_skills(item.item_id)
            .and_then(|s| s.on_enchant_4)
            .filter(|_| item.enchant_level >= ENCHANT_THAT_UNLOCKS_THE_SKILL);
        for (id, level) in template
            .item_skills
            .iter()
            .copied()
            .chain(unlocked_by_enchant)
        {
            if data.is_cursed_weapon_skill(id) {
                continue;
            }
            let best = levels.entry(id).or_insert(level);
            *best = (*best).max(level);
        }
    }
    levels.into_iter().collect()
}

/// Puts the skills of the worn items into the `SkillBook` and takes out those of
/// items no longer worn. Returns whether something changed. The caller refreshes
/// the stats and the client, see [`refresh_item_skills`].
pub(crate) fn recompute_item_skills(world: &mut World, player_oid: i32) -> bool {
    let (Some(book), Some(inventory)) = (
        world.objects.get_component::<SkillBook>(&player_oid),
        world.objects.get_component::<Inventory>(&player_oid),
    ) else {
        return false;
    };
    let wanted = skills_from_worn_items(&world.data, book, inventory);
    let mut current: Vec<(i32, i32)> = book
        .0
        .iter()
        .filter(|(id, _)| {
            world.data.item_data.is_worn_item_skill(**id)
                && !world.data.is_cursed_weapon_skill(**id)
        })
        .map(|(&id, &level)| (id, level))
        .collect();
    current.sort_unstable();
    if current == wanted {
        return false;
    }
    let Some(book) = world.objects.get_component_mut::<SkillBook>(&player_oid) else {
        return false;
    };
    for (id, _) in &current {
        book.0.remove(id);
    }
    book.0.extend(wanted.iter().copied());
    let newly_given: Vec<(i32, i32)> = wanted
        .into_iter()
        .filter(|skill| !current.contains(skill))
        .collect();
    start_equip_reuse(world, player_oid, &newly_given);
    true
}

/// Call after anything that changes what is worn, its enchant level or the
/// wearer's Expertise level.
pub(crate) fn refresh_item_skills(world: &mut World, player_oid: i32) {
    if recompute_item_skills(world, player_oid) {
        crate::game_loop::stats::passive_skills::refresh_conditioned_passives(world, player_oid);
        crate::game_loop::admin::refresh_skill_list(world, player_oid);
    }
}

/// An active skill starts with the item's `equip_reuse_delay`, unless it is
/// still waiting from an earlier use.
fn start_equip_reuse(world: &mut World, player_oid: i32, newly_given: &[(i32, i32)]) {
    let Some(inventory) = world.objects.get_component::<Inventory>(&player_oid) else {
        return;
    };
    let mut starts: Vec<(i32, i32, i32)> = Vec::new();
    for item in inventory.equipped_items() {
        let Some(template) = world.data.item_data.get(item.item_id) else {
            continue;
        };
        let reuse_ms = world
            .data
            .item_data
            .worn_skills(item.item_id)
            .map_or(0, |s| s.equip_reuse_delay_seconds * 1000);
        if reuse_ms <= 0 {
            continue;
        }
        for &(id, level) in &template.item_skills {
            if newly_given.contains(&(id, level))
                && let Some(skill) = world.data.skill_data.get(id, level)
                && skill.operate_type != OperateType::Passive
            {
                starts.push((skill.reuse_key(), level, reuse_ms));
            }
        }
    }
    let now = world.tick;
    let Some(reuses) = crate::game_loop::helpers::reuses_mut(world, player_oid) else {
        return;
    };
    for (key, skill_level, total_ms) in starts {
        if reuses.0.get(&key).is_some_and(|r| r.until_tick > now) {
            continue;
        }
        reuses.0.insert(
            key,
            crate::model::SkillReuse {
                skill_level,
                until_tick: now + crate::scheduler::ms_to_ticks(total_ms),
                total_ms,
            },
        );
    }
}

/// The skills of the weapon in the player's hand, if its grade lets it cast them.
fn weapon_proc_skills(world: &World, attacker_oid: i32) -> Option<&WornItemSkills> {
    let book = world.objects.get_component::<SkillBook>(&attacker_oid)?;
    let weapon = world
        .objects
        .get_component::<Inventory>(&attacker_oid)?
        .paperdoll_item(PaperdollSlot::RHand)?;
    let template = world.data.item_data.get(weapon.item_id)?;
    if template.crystal_type.level() > expertise_level(book) {
        return None;
    }
    world.data.item_data.worn_skills(weapon.item_id)
}

/// Critical Stun, Critical Poison and the like (C4 `CheckItemSkill`). There is no
/// roll for the weapon itself, only the skill's own landing roll. CT_0 does the
/// same.
pub(crate) fn cast_weapon_skill_on_critical(world: &mut World, attacker_oid: i32, target_oid: i32) {
    let Some((id, level)) =
        weapon_proc_skills(world, attacker_oid).and_then(|s| s.on_critical)
    else {
        return;
    };
    cast_weapon_skill(world, attacker_oid, target_oid, id, level);
}

/// Magic Silence, Magic Regeneration and the like (C4 `CSkillAction2::OnTick`).
/// A harmful skill only follows a harmful spell and a helpful one a helpful
/// one, so healing a friend never poisons him. As in C4 a physical skill counts
/// too, only toggles do not.
pub(crate) fn cast_weapon_skill_on_magic(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    spell: &Skill,
) {
    if spell.operate_type == OperateType::Toggle {
        return;
    }
    let Some(proc) = weapon_proc_skills(world, caster_oid).and_then(|s| s.on_magic)
    else {
        return;
    };
    let same_side = skill_by_id(world, proc.skill_id, proc.skill_level)
        .is_some_and(|skill| skill.effect_point * spell.effect_point > 0);
    if same_side && f64::from(world.roll(100)) < proc.chance_percent {
        cast_weapon_skill(
            world,
            caster_oid,
            target_oid,
            proc.skill_id,
            proc.skill_level,
        );
    }
}

fn cast_weapon_skill(world: &mut World, caster_oid: i32, target_oid: i32, id: i32, level: i32) {
    let Some(skill) = skill_by_id(world, id, level) else {
        return;
    };
    let is_alive = |oid: i32| {
        world
            .objects
            .get_component::<Vitals>(&oid)
            .is_some_and(|v| !v.dead)
    };
    if !is_alive(target_oid) {
        return;
    }
    // Critical Anger costs its wielder 12 HP, but never the last one.
    if skill.hp_consume > 0
        && let Some(vitals) = world.objects.get_component_mut::<Vitals>(&caster_oid)
    {
        let hp_left = vitals.cur_hp - f64::from(skill.hp_consume);
        vitals.cur_hp = hp_left.max(vitals.cur_hp.min(1.0));
    }
    if !crate::game_loop::items::cursed_weapon::blocks_support_skill(
        world, caster_oid, target_oid, &skill,
    ) {
        apply_skill_effects(world, caster_oid, target_oid, &skill);
    }
}
