//! The bonuses of armor sets. A worn set gives three things:
//!
//! - Passive skills, once enough pieces are worn. They are in the ordinary [`SkillBook`]
//!   but are never saved, see [`ArmorSetData::is_armor_set_skill`].
//! - Extra points in STR, DEX, CON, INT, WIT or MEN, added like those of a dye
//!   ([`set_stat_sums`]).
//! - The enchant level of the set, which makes the armor glow ([`max_set_enchant`]).
//!
//! No set skill can be learned from a trainer. If that ever changes, taking off the set
//! would also remove the learned skill.

use crate::data::armor_set_data::{ArmorSetData, ArmorSetStats};
use crate::game_loop::admin::refresh_skill_list;
use crate::model::components::skills::SkillBook;
use crate::model::inventory::{Inventory, PaperdollSlot};
use crate::world::World;

/// The slots that count for the enchant level of a set. The shield does not count.
const ARMOR_SET_SLOTS: [PaperdollSlot; 5] = [
    PaperdollSlot::Chest,
    PaperdollSlot::Legs,
    PaperdollSlot::Head,
    PaperdollSlot::Gloves,
    PaperdollSlot::Feet,
];

/// How many required pieces of the set are worn. An armor in one piece only uses the chest
/// slot, so it counts once.
fn pieces_count(inv: &Inventory, required: &[i32]) -> i32 {
    inv.equipped_items()
        .iter()
        .filter(|it| required.contains(&it.item_id))
        .count() as i32
}

/// The lowest enchant level among the required pieces, or 0 if the set is not complete.
fn lowest_set_enchant(inv: &Inventory, required: &[i32], minimum_pieces: i32) -> i32 {
    if pieces_count(inv, required) < minimum_pieces {
        return 0;
    }
    ARMOR_SET_SLOTS
        .iter()
        .filter_map(|&slot| inv.paperdoll_item(slot))
        .filter(|it| required.contains(&it.item_id))
        .map(|it| it.enchant_level)
        .min()
        .unwrap_or(0)
}

/// Whether an optional item of the set (the shield) is worn.
fn has_optional_equipped(inv: &Inventory, optional: &[i32]) -> bool {
    inv.equipped_items()
        .iter()
        .any(|it| optional.contains(&it.item_id))
}

/// The skills that the worn sets give now, as `(id, level)`. A skill can need a number of
/// pieces, an enchant level or the shield. If two sets give the same skill, the higher
/// level counts.
pub(crate) fn granted_skills_for(data: &ArmorSetData, inv: &Inventory) -> Vec<(i32, i32)> {
    let mut best: std::collections::BTreeMap<i32, i32> = std::collections::BTreeMap::new();
    let mut seen_sets = std::collections::BTreeSet::new();
    for it in inv.equipped_items() {
        for &set_id in data.sets_for_item(it.item_id) {
            if !seen_sets.insert(set_id) {
                continue;
            }
            let Some(set) = data.get(set_id) else {
                continue;
            };
            // Sets that only change the look give no bonus.
            if set.visual {
                continue;
            }
            let pieces = pieces_count(inv, &set.required_items);
            if pieces < set.minimum_pieces {
                continue;
            }
            let lowest = lowest_set_enchant(inv, &set.required_items, set.minimum_pieces);
            let has_optional = has_optional_equipped(inv, &set.optional_items);
            for skill in &set.skills {
                if skill.minimum_pieces > pieces
                    || skill.minimum_enchant > lowest
                    || (skill.optional && !has_optional)
                {
                    continue;
                }
                // All set skills that players can get are passive, so no cooldown has to be
                // sent here.
                let e = best.entry(skill.skill_id).or_insert(skill.level);
                *e = (*e).max(skill.level);
            }
        }
    }
    best.into_iter().collect()
}

/// Updates the set skills after a change of armor and returns whether something changed.
/// The caller must refresh the stats and the client, as [`refresh_armor_sets`] does.
pub(crate) fn recompute_armor_set_skills(world: &mut World, oid: i32) -> bool {
    let desired = match world.objects.get_component::<Inventory>(&oid) {
        Some(inv) => granted_skills_for(&world.data.armor_sets, inv),
        None => Vec::new(),
    };
    let Some(book) = world.objects.get_component::<SkillBook>(&oid) else {
        return false;
    };
    let sets = &world.data.armor_sets;
    let mut current: Vec<(i32, i32)> = book
        .0
        .iter()
        .filter(|(id, _)| sets.is_armor_set_skill(**id))
        .map(|(&id, &lvl)| (id, lvl))
        .collect();
    current.sort_unstable();
    if current == desired {
        return false;
    }
    let Some(book) = world.objects.get_component_mut::<SkillBook>(&oid) else {
        return false;
    };
    for (id, _) in &current {
        book.0.remove(id);
    }
    for &(id, level) in &desired {
        book.0.insert(id, level);
    }
    true
}

/// The extra points in STR, DEX and so on from all complete sets.
pub(crate) fn set_stat_sums(world: &World, oid: i32) -> ArmorSetStats {
    let Some(inv) = world.objects.get_component::<Inventory>(&oid) else {
        return ArmorSetStats::default();
    };
    set_stat_sums_for(&world.data.armor_sets, inv)
}

/// Like [`set_stat_sums`], for a character that is not in the world yet.
pub(crate) fn set_stat_sums_for(data: &ArmorSetData, inv: &Inventory) -> ArmorSetStats {
    let mut total = ArmorSetStats::default();
    let mut applied = std::collections::BTreeSet::new();
    for it in inv.equipped_items() {
        for &set_id in data.sets_for_item(it.item_id) {
            if !applied.insert(set_id) {
                continue;
            }
            let Some(set) = data.get(set_id) else {
                continue;
            };
            if set.visual || set.stats.is_zero() {
                continue;
            }
            if pieces_count(inv, &set.required_items) >= set.minimum_pieces {
                total += set.stats;
            }
        }
    }
    total
}

/// Updates everything that depends on armor sets after a change of armor. The skills must
/// change first, because the stats are then computed from them.
pub(crate) fn refresh_armor_sets(world: &mut World, oid: i32) {
    let skills_changed = recompute_armor_set_skills(world, oid);
    // The extra points can change even if the skills stay the same.
    let stats_changed = refresh_base_stats(world, oid);
    if !skills_changed && !stats_changed {
        return;
    }
    // The stats of the passive skills must be computed again.
    crate::game_loop::stats::passive_skills::refresh_conditioned_passives(world, oid);
    if stats_changed {
        crate::game_loop::skills::effects::recompute_max_vitals(world, oid);
    }
    if skills_changed {
        refresh_skill_list(world, oid);
    }
}

/// Re-compose `BaseStats` from the class template, hennas, sets and augmentations.
/// Returns whether the value actually moved, so the caller can skip a redundant
/// stat recompute and `UserInfo`.
pub(crate) fn refresh_base_stats(world: &mut World, oid: i32) -> bool {
    let Some(new_base) = crate::model::stat_finalize::compose_base_stats(world, oid) else {
        return false;
    };
    let changed = world
        .objects
        .get_component::<crate::model::components::stats::BaseStats>(&oid)
        .is_some_and(|b| *b != new_base);
    if changed {
        world.objects.add_components(&oid, new_base);
    }
    changed
}
