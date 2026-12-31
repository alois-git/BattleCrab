//! Turns the collected stat changes into the final value of a stat.

use crate::game_loop;

use super::Player;
use super::components;
use super::components::stats::{BaseStats, StatModifiers};
use super::skill::effects::StatModifierEffect;
use super::stats::{Stat, StatModifierType};

/// `base × mul + add`, or the fixed value if there is one.
///
/// Use this everywhere, because the order matters: `add` is not multiplied. Changes that
/// depend on how the creature moves are not included. Only regeneration and evasion have
/// them, and their callers add them.
pub(crate) fn finalize(mods: &StatModifiers, stat: Stat, base: f64) -> f64 {
    if let Some(&fixed) = mods.fixed.get(&stat) {
        return fixed;
    }
    let mul = mods.mul.get(&stat).copied().unwrap_or(1.0);
    let add = mods.add.get(&stat).copied().unwrap_or(0.0);
    base * mul + add
}

/// The six base stats of a player: the class, plus the dyes and complete armor sets.
/// Everything that needs them must use this, so that nothing is forgotten. `None` if the
/// object is not a player.
pub(crate) fn compose_base_stats(world: &crate::world::World, oid: i32) -> Option<BaseStats> {
    let (class_id, base_class_id) = world
        .objects
        .get_component::<Player>(&oid)
        .map(|p| (p.class_id, p.base_class_id))?;
    let t = world
        .data
        .player_templates
        .get_or_base(class_id, base_class_id)
        .cloned()
        .unwrap_or_default();
    let slots = world
        .objects
        .get_component::<components::skills::HennaSlots>(&oid)
        .map(|h| h.0)
        .unwrap_or_default();
    let hs = world.data.hennas.stat_sums(&slots);
    let sets = game_loop::items::armor_sets::set_stat_sums(world, oid);
    let mut base = compose_base_stats_from(&t, &hs, &sets);
    if let Some(options) = world
        .objects
        .get_component::<components::skills::OptionBaseStats>(&oid)
    {
        for &(stat, amount) in options.0.values() {
            base.add(stat, amount);
        }
    }
    Some(base)
}

/// Like [`compose_base_stats`], for a character who is not in the world yet.
pub(crate) fn compose_base_stats_from(
    t: &crate::data::player_template::PlayerTemplate,
    hs: &crate::data::henna_data::HennaStatSums,
    sets: &crate::data::armor_set_data::ArmorSetStats,
) -> BaseStats {
    BaseStats {
        str_: t.base_str + hs.str_ + sets.str_ as i32,
        dex: t.base_dex + hs.dex + sets.dex as i32,
        con: t.base_con + hs.con + sets.con as i32,
        int_: t.base_int + hs.int_ + sets.int_ as i32,
        wit: t.base_wit + hs.wit + sets.wit as i32,
        men: t.base_men + hs.men + sets.men as i32,
    }
}

/// Adds one effect to the collected changes.
///
/// An effect that only counts in a certain state goes into its own map. In `add` or `mul`
/// it would always count.
pub(crate) fn apply_modifier(mods: &mut StatModifiers, effect: &StatModifierEffect) {
    use crate::model::stats::StatQualifier;
    match effect.qualifier {
        Some(StatQualifier::MoveType(move_type)) => {
            *mods
                .by_move_type
                .entry((effect.stat, move_type))
                .or_insert(0.0) += effect.amount;
            return;
        }
        Some(StatQualifier::Position(position)) => {
            // The percentage becomes a multiplier. Several effects multiply each other.
            *mods
                .by_position
                .entry((effect.stat, position))
                .or_insert(1.0) *= (effect.amount / 100.0) + 1.0;
            return;
        }
        None => {}
    }
    match effect.mode {
        // -25 means 25 % more damage. Several effects multiply each other.
        StatModifierType::Diff if effect.stat.is_element_resistance() => {
            *mods.mul.entry(effect.stat).or_insert(1.0) *= 1.0 - effect.amount / 100.0;
        }
        StatModifierType::Diff => {
            *mods.add.entry(effect.stat).or_insert(0.0) += effect.amount;
        }
        StatModifierType::Per => {
            let entry = mods.mul.entry(effect.stat).or_insert(1.0);
            *entry *= (effect.amount / 100.0) + 1.0;
        }
    }
}
