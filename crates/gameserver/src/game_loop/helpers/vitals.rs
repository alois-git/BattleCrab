//! Vitals, zones, stats and death checks.

use crate::model;
use crate::model::Player;
use crate::model::components::stats::StatModifiers;
use crate::model::components::stats::Vitals;
use crate::model::inventory::Inventory;
use crate::model::stats::Stat;
use crate::world::World;
/// Whether an object stands inside `zone`. False if it left the world.
pub(crate) fn in_zone(world: &World, object_id: i32, zone: &crate::data::zone_data::Zone) -> bool {
    world
        .objects
        .get_component::<model::components::space::Position>(&object_id)
        .is_some_and(|p| zone.contains(p.x, p.y, p.z))
}

/// The current and maximum HP. `None` if the creature left the world.
pub(crate) fn hp_pair(world: &World, object_id: i32) -> Option<(f64, f64)> {
    world
        .objects
        .get_component::<Vitals>(&object_id)
        .map(|v| (v.cur_hp, v.max_hp as f64))
}

/// The current HP as a share of the maximum, from 0 to 1. `None` if the creature left the
/// world or if its maximum is still 0, as it is right after the spawn.
pub(crate) fn hp_fraction(world: &World, object_id: i32) -> Option<f64> {
    world
        .objects
        .get_component::<Vitals>(&object_id)
        .filter(|v| v.max_hp > 0)
        .map(|v| v.cur_hp / v.max_hp as f64)
}

/// Whether a creature is dead. An object without [`Vitals`] left the world or was never a
/// creature, and also counts as dead.
pub(crate) fn is_dead(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Vitals>(&object_id)
        .is_none_or(|v| v.dead)
}
pub(crate) fn is_friend(world: &World, owner_oid: i32, target_oid: i32) -> bool {
    world
        .objects
        .get_component::<model::components::social::Friends>(&owner_oid)
        .is_some_and(|fl| fl.0.iter().any(|f| f.char_id == target_oid))
}

/// Takes MP, but never below 0. The caller must check first whether there is enough.
pub(crate) fn spend_mp(world: &mut World, object_id: i32, amount: f64) {
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&object_id) {
        v.cur_mp = (v.cur_mp - amount).max(0.0);
    }
}

pub(crate) fn restore_hp_mp(world: &mut World, object_id: i32) {
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&object_id) {
        v.cur_hp = v.max_hp as f64;
        v.cur_mp = v.max_mp as f64;
    }
}

/// Recomputes the speeds and combat stats of a player. Call it after changing the player's
/// [`BaseStats`](crate::model::components::stats::BaseStats) or modifiers. Does nothing for
/// NPCs.
pub(crate) fn recalculate_player_stats(world: &mut World, object_id: i32) {
    use crate::model::components::stats::{BaseStats, CombatStats, Speeds};
    if let Some((p, base, mods, inventory, mut speeds, mut combat)) = world.objects.get_many_mut::<(
        &Player,
        &BaseStats,
        &StatModifiers,
        &Inventory,
        &mut Speeds,
        &mut CombatStats,
    )>(&object_id)
    {
        p.recalculate_stats(&world.data, base, mods, inventory, &mut speeds, &mut combat);
    }
}

/// [`recalculate_player_stats`], and also the maximum HP, MP and CP.
pub(crate) fn recalculate_player_stats_and_vitals(world: &mut World, object_id: i32) {
    recalculate_player_stats(world, object_id);
    crate::game_loop::skills::effects::recompute_max_vitals(world, object_id);
}

/// Copies of a player's HP, MP and CP values. `None` if any are missing.
pub(crate) fn vitals_pair(
    world: &World,
    player_oid: i32,
) -> Option<(Vitals, model::components::stats::PlayerVitals)> {
    Some((
        world
            .objects
            .get_component::<Vitals>(&player_oid)
            .copied()?,
        world
            .objects
            .get_component::<model::components::stats::PlayerVitals>(&player_oid)
            .copied()?,
    ))
}

pub(crate) fn absorb_into_hp(world: &mut World, attacker: i32, absorbed: f64) {
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&attacker) {
        v.cur_hp = (v.cur_hp + absorbed).min(v.max_hp as f64);
    }
}
/// The additive modifier standing on `stat`, defaulting to the additive
/// identity. Nothing with no [`StatModifiers`] has been buffed, so "absent"
/// and "zero" are the same answer.
pub(crate) fn stat_add(world: &World, object_id: i32, stat: Stat) -> f64 {
    world
        .objects
        .get_component::<StatModifiers>(&object_id)
        .and_then(|m| m.add.get(&stat).copied())
        .unwrap_or(0.0)
}

/// A value with all modifiers of the stat applied: `mul * base + add`, or a fixed value.
pub(crate) fn stat_value(world: &World, object_id: i32, stat: Stat, base: f64) -> f64 {
    match world.objects.get_component::<StatModifiers>(&object_id) {
        Some(m) => crate::model::stat_finalize::finalize(m, stat, base),
        None => base,
    }
}

/// The bonus that multiplies the stat, or 1.0 without one. See [`stat_add`] for the one
/// that is added.
pub(crate) fn stat_mul(world: &World, object_id: i32, stat: Stat) -> f64 {
    world
        .objects
        .get_component::<StatModifiers>(&object_id)
        .and_then(|m| m.mul.get(&stat).copied())
        .unwrap_or(1.0)
}
