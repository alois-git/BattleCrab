//! Passive skills that only work with certain armor or below a certain HP. For example,
//! Spellcraft (163) makes casting faster in a robe and slower in other armor.
//!
//! They are first applied when the player enters the world, and checked again here whenever
//! something changes.

use crate::model::components::skills::SkillBook;
use crate::model::inventory::Inventory;
use crate::model::skill::effects::StatModifierEffect;
use crate::world::World;

/// Checks the passive skills again and sends `UserInfo` if something changed. Must be
/// called after a change of worn items.
pub(crate) fn refresh_conditioned_passives(world: &mut World, object_id: i32) {
    if recompute_conditioned_passives(world, object_id) {
        crate::game_loop::character::player_info::send_user_info(world, object_id);
    }
}

/// Checks the passive skills that depend on HP, such as Final Frenzy (290) and Final
/// Fortress (291). Must be called when the HP of a player change. It returns at once for
/// players without such a skill.
pub(crate) fn refresh_on_hp_change(world: &mut World, object_id: i32) {
    use crate::model::skill::effects::SkillEffect;
    let carries = world
        .objects
        .get_component::<SkillBook>(&object_id)
        .is_some_and(|book| {
            book.0.iter().any(|(&id, &level)| {
                world.data.skill_data.get(id, level).is_some_and(|s| {
                    s.effects
                        .iter()
                        .any(|e| matches!(e, SkillEffect::StatModifier(m) if m.hp_percent > 0))
                })
            })
        });
    if !carries {
        return;
    }
    refresh_conditioned_passives(world, object_id);
}

/// Like [`refresh_conditioned_passives`], but sends nothing. Returns whether something
/// changed.
pub(crate) fn recompute_conditioned_passives(world: &mut World, object_id: i32) -> bool {
    // MP costs and cooldowns are not part of the stats, so they are always updated here.
    // The check below would miss them.
    crate::game_loop::skills::effects::refresh_passive_skill_rates(world, object_id);
    crate::game_loop::skills::effects::refresh_passive_traits(world, object_id);

    // First find out which passive buffs should be active and which are. The penalty for
    // items above the grade (4267) is not in the skill book and is left alone. A skill from
    // an item counts even after it has left the skill book, so that its bonus is removed.
    let Some(book) = world.objects.get_component::<SkillBook>(&object_id) else {
        return false;
    };
    let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
        return false;
    };
    // `AbstractConditionalHpEffect` reads the live HP percentage, so this
    // recompute is also what turns Final Frenzy / Final Fortress on and off as
    // the bar crosses 30 %.
    let hp_percent = world
        .objects
        .get_component::<crate::model::components::stats::Vitals>(&object_id)
        .map(|v| crate::model::max_vitals::hp_percent_of(v.cur_hp, v.max_hp))
        .unwrap_or(100);
    let no_enchants = crate::model::components::skills::SkillEnchants::default();
    let enchants = world
        .objects
        .get_component::<crate::model::components::skills::SkillEnchants>(&object_id)
        .unwrap_or(&no_enchants);
    let desired = crate::model::equip_conditions::conditioned_passive_buffs(
        &world.data,
        book,
        enchants,
        inventory,
        hp_percent,
    );
    let desired_pairs: Vec<(i32, Vec<StatModifierEffect>)> = desired
        .iter()
        .map(|b| (b.skill_id, b.effects.clone()))
        .collect();

    let current: Vec<(i32, Vec<StatModifierEffect>)> =
        crate::game_loop::skills::effects::buffs_snapshot(world, object_id, |buff| {
            (buff.passive
                && (book.0.contains_key(&buff.skill_id)
                    || world.data.is_skill_from_gear(buff.skill_id)))
            .then(|| (buff.skill_id, buff.effects.clone()))
        });
    if same_buff_set(&current, &desired_pairs) {
        return false;
    }

    // The universe to remove before re-adding: everything currently applied plus
    // everything now desired (so a passive that just lost all its effects, e.g.
    // a robe removed, still gets its stale buff dropped).
    let mut managed_ids: Vec<i32> = current.iter().map(|(id, _)| *id).collect();
    for b in &desired {
        if !managed_ids.contains(&b.skill_id) {
            managed_ids.push(b.skill_id);
        }
    }

    // --- apply phase: drop the managed passive buffs, re-add those that apply.
    // `remove_buff`/`apply_buff` rebuild the modifier maps from the remaining
    // buffs, composing with the expertise penalty buffs (distinct skill ids). ---
    let swapped = crate::game_loop::stats::context::with_stat_ctx(world, object_id, |ctx| {
        for &skill_id in &managed_ids {
            ctx.remove(skill_id);
        }
        for buff in desired {
            ctx.apply(buff);
        }
    });
    if swapped.is_none() {
        return false;
    }
    // The maximum HP, MP and CP are computed separately.
    crate::game_loop::skills::effects::recompute_max_vitals(world, object_id);
    true
}

/// Order-insensitive equality of two `(skill_id, effects)` buff sets.
fn same_buff_set(
    a: &[(i32, Vec<StatModifierEffect>)],
    b: &[(i32, Vec<StatModifierEffect>)],
) -> bool {
    a.len() == b.len() && a.iter().all(|entry| b.contains(entry))
}
