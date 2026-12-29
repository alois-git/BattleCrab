//! The bonuses of augmented items while they are worn.
//!
//! An augmentation has two options ([`crate::data::option_data`]). An option can give
//! stats, points in STR, CON, INT or MEN, passive and active skills, and skills that start
//! by chance.
//!
//! The stats are kept as hidden buffs with a negative id. The skills are in
//! [`OptionSkills`] and [`OptionTriggers`] and not in the
//! [`crate::model::components::skills::SkillBook`], because that one is saved and the
//! skills would stay after the item is gone.

use crate::game_loop::admin::refresh_skill_list;
use crate::game_loop::skills::expertise::expertise_level;
use crate::game_loop::stats::context::with_stat_ctx;
use crate::model::components::skills::{OptionBaseStats, OptionSkills, OptionTriggers, SkillBook};
use crate::model::inventory::Inventory;
use crate::model::skill::BuffSlot;
use crate::model::skill::active_buff::ActiveBuff;
use crate::model::skill::effects::StatModifierEffect;
use crate::world::World;

/// Option buffs live at `OPTION_BUFF_ID_BASE - option_id`, well below any real
/// skill id, so `remove_buff` can target exactly one option's contribution.
const OPTION_BUFF_ID_BASE: i32 = -1_000_000;

fn option_buff_id(option_id: i32) -> i32 {
    OPTION_BUFF_ID_BASE - option_id
}

/// Adds the bonuses of an item that was just put on. Does nothing if they are already
/// active.
pub(crate) fn apply_item_options(world: &mut World, player_oid: i32, item_object_id: i32) {
    if item_bonus_active(world, player_oid, item_object_id) {
        return;
    }
    for option_id in option_ids_of(world, player_oid, item_object_id) {
        apply_option(world, player_oid, option_id);
    }
}

/// Adds the bonuses of all worn items when the player enters the world.
pub(crate) fn apply_equipped_item_options(world: &mut World, player_oid: i32) {
    let equipped: Vec<i32> = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .map(|inv| {
            inv.items()
                .iter()
                .filter(|it| it.is_augmented() && inv.paperdoll_slot_of(it.object_id).is_some())
                .map(|it| it.object_id)
                .collect()
        })
        .unwrap_or_default();
    for item_oid in equipped {
        apply_item_options(world, player_oid, item_oid);
    }
}

/// Removes the bonuses of an item that was just taken off. The item must still be in the
/// bag. If it is gone, use [`remove_option_ids`].
pub(crate) fn remove_item_options(world: &mut World, player_oid: i32, item_object_id: i32) {
    if !item_bonus_active(world, player_oid, item_object_id) {
        return;
    }
    remove_option_ids(
        world,
        player_oid,
        &option_ids_of(world, player_oid, item_object_id),
    );
}

/// Removes the bonuses of an item that has already left the bag. The caller must remember
/// its option ids before. An id of 0 is ignored.
pub(crate) fn remove_option_ids(world: &mut World, player_oid: i32, option_ids: &[i32]) {
    for &option_id in option_ids.iter().filter(|&&id| id != 0) {
        remove_option(world, player_oid, option_id);
    }
}

/// Whether a bonus of this item is active.
fn item_bonus_active(world: &World, player_oid: i32, item_object_id: i32) -> bool {
    let buffs = world
        .objects
        .get_component::<crate::model::components::skills::Buffs>(&player_oid);
    let skills = world.objects.get_component::<OptionSkills>(&player_oid);
    let triggers = world.objects.get_component::<OptionTriggers>(&player_oid);
    let base_stats = world.objects.get_component::<OptionBaseStats>(&player_oid);
    option_ids_of(world, player_oid, item_object_id)
        .into_iter()
        .any(|option_id| {
            let buff_id = option_buff_id(option_id);
            buffs.is_some_and(|b| b.0.iter().any(|x| x.skill_id == buff_id))
                || base_stats.is_some_and(|b| b.0.contains_key(&option_id))
                || world.data.options.get(option_id).is_some_and(|entry| {
                    entry
                        .granted_skills()
                        .any(|(id, _)| skills.is_some_and(|s| s.0.contains_key(&id)))
                        || entry
                            .triggers
                            .iter()
                            .any(|t| triggers.is_some_and(|r| r.0.contains_key(&t.skill_id)))
                })
        })
}

/// The two option ids of an inventory instance, empty when it isn't augmented.
fn option_ids_of(world: &World, player_oid: i32, item_object_id: i32) -> Vec<i32> {
    world
        .objects
        .get_component::<Inventory>(&player_oid)
        .and_then(|inv| {
            inv.by_object_id(item_object_id)
                .map(|it| it.augment_options())
        })
        .map(|ids| ids.into_iter().filter(|&id| id != 0).collect())
        .unwrap_or_default()
}

/// Adds the bonuses of an option.
fn apply_option(world: &mut World, player_oid: i32, option_id: i32) {
    // This must come first, because many options only give a skill and no stats.
    apply_option_skills(world, player_oid, option_id);
    set_option_base_stat(world, player_oid, option_id, true);

    let Some(effects) = option_effects(world, option_id) else {
        return;
    };
    if effects.is_empty() {
        return;
    }
    let buff = ActiveBuff {
        displayed: true,
        skill_id: option_buff_id(option_id),
        skill_level: 1,
        abnormal_type_client_id: 0,
        abnormal_type: String::new(),
        abnormal_level: 0,
        slot: BuffSlot::Uncapped,
        expires_at_tick: 0,
        passive: true,
        effect_flags: 0,
        abnormal_visuals: Vec::new(),
        effects,
        instance_id: 0,
        landed_at_tick: 0,
    };
    with_stat_ctx(world, player_oid, |ctx| ctx.apply(buff));
    // MaxHp/MaxMp/MaxCp options don't reach `recalculate_stats`, which is why
    // the buff paths all follow up with this.
    crate::game_loop::skills::effects::recompute_max_vitals(world, player_oid);
}

/// The options of all worn items that are within the character's grade.
fn worn_options(world: &World, player_oid: i32) -> Vec<i32> {
    let Some(inventory) = world.objects.get_component::<Inventory>(&player_oid) else {
        return Vec::new();
    };
    let has_grade_penalty = |item_id: i32| {
        let expertise = world
            .objects
            .get_component::<SkillBook>(&player_oid)
            .map_or(0, expertise_level);
        world.cfg.character.expertise_penalty
            && world
                .data
                .item_data
                .get(item_id)
                .is_some_and(|template| template.crystal_type.level() > expertise)
    };
    inventory
        .equipped_items()
        .into_iter()
        .filter(|item| !has_grade_penalty(item.item_id))
        .flat_map(|item| item.augment_options())
        .filter(|&option_id| option_id != 0)
        .collect()
}

/// Removes the bonuses of an option, unless another worn item has the same one.
fn remove_option(world: &mut World, player_oid: i32, option_id: i32) {
    if worn_options(world, player_oid).contains(&option_id) {
        return;
    }
    remove_option_skills(world, player_oid, option_id);
    set_option_base_stat(world, player_oid, option_id, false);
    let skill_id = option_buff_id(option_id);
    with_stat_ctx(world, player_oid, |ctx| ctx.remove(skill_id));
    crate::game_loop::skills::effects::recompute_max_vitals(world, player_oid);
}

fn set_option_base_stat(world: &mut World, player_oid: i32, option_id: i32, in_effect: bool) {
    let Some(base_stat) = world
        .data
        .options
        .get(option_id)
        .and_then(|entry| entry.base_stat)
    else {
        return;
    };
    let Some(base_stats) = world
        .objects
        .get_component_mut::<OptionBaseStats>(&player_oid)
    else {
        return;
    };
    if in_effect {
        base_stats.0.insert(option_id, base_stat);
    } else {
        base_stats.0.remove(&option_id);
    }
    if crate::game_loop::items::armor_sets::refresh_base_stats(world, player_oid) {
        crate::game_loop::helpers::recalculate_player_stats_and_vitals(world, player_oid);
        crate::game_loop::character::player_info::send_user_info(world, player_oid);
    }
}

/// The stats an option gives, including those of its passive skills.
fn option_effects(world: &World, option_id: i32) -> Option<Vec<StatModifierEffect>> {
    use crate::model::skill::effects::SkillEffect;
    use crate::model::skill::target::OperateType;

    let entry = world.data.options.get(option_id)?;
    let mut effects = entry.effects.clone();
    for &(skill_id, level) in &entry.passive_skills {
        let Some(skill) = world.data.skill_data.get(skill_id, level) else {
            continue;
        };
        if skill.operate_type != OperateType::Passive {
            continue;
        }
        for effect in &skill.effects {
            if let SkillEffect::StatModifier(m) = effect {
                effects.push(*m);
            }
        }
    }
    Some(effects)
}

/// Adds the active and passive skills of an option, and those that start by chance.
fn insert_option_skills(world: &mut World, player_oid: i32, option_id: i32) {
    let Some(entry) = world.data.options.get(option_id) else {
        return;
    };
    let granted: Vec<(i32, i32)> = entry.granted_skills().collect();
    let triggers = entry.triggers.clone();
    if granted.is_empty() && triggers.is_empty() {
        return;
    }
    if let Some(skills) = world.objects.get_component_mut::<OptionSkills>(&player_oid) {
        for &(skill_id, level) in &granted {
            skills.0.insert(skill_id, level);
        }
    }
    if let Some(reg) = world
        .objects
        .get_component_mut::<OptionTriggers>(&player_oid)
    {
        // If two options give the same skill, it only counts once.
        for trigger in &triggers {
            reg.0.insert(trigger.skill_id, *trigger);
        }
    }
}

fn apply_option_skills(world: &mut World, player_oid: i32, option_id: i32) {
    let gives_skills =
        world.data.options.get(option_id).is_some_and(|entry| {
            !entry.triggers.is_empty() || entry.granted_skills().next().is_some()
        });
    if gives_skills {
        insert_option_skills(world, player_oid, option_id);
        refresh_skill_list(world, player_oid);
    }
}

/// Removes the skills of an option, except those that another worn item also gives.
fn remove_option_skills(world: &mut World, player_oid: i32, option_id: i32) {
    let Some(entry) = world.data.options.get(option_id) else {
        return;
    };
    let granted: Vec<(i32, i32)> = entry.granted_skills().collect();
    let triggers = entry.triggers.clone();
    if granted.is_empty() && triggers.is_empty() {
        return;
    }
    if let Some(skills) = world.objects.get_component_mut::<OptionSkills>(&player_oid) {
        for (skill_id, _) in &granted {
            skills.0.remove(skill_id);
        }
    }
    if let Some(reg) = world
        .objects
        .get_component_mut::<OptionTriggers>(&player_oid)
    {
        for trigger in &triggers {
            reg.0.remove(&trigger.skill_id);
        }
    }
    for worn_option in worn_options(world, player_oid) {
        insert_option_skills(world, player_oid, worn_option);
    }
    refresh_skill_list(world, player_oid);
}
