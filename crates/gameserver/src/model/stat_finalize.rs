//! Turning accumulated `StatModifiers` into a final stat value — Java's
//! `Stat.getValue` and the finalizers that deviate from it.

use crate::game_loop;

use super::Player;
use super::components;
use super::components::stats::{BaseStats, StatModifiers};
use super::skill::effects::StatModifierEffect;
use super::stats::{Stat, StatModifierType};

/// `Stat.defaultValue`: `base * mul + add` from the accumulated modifier
/// maps (1.0/0.0 when nothing has touched this stat). `pub(crate)`: also used
/// by `game_loop::combat::shield_stats`, which finalizes `ShieldDefence`/
/// `ShieldDefenceRate` over the equipped shield's own `sDef`/`rShld` outside
/// the `recalculate_stats` pass (shield block stats aren't cached on
/// `CombatStats`, so they're finalized fresh at combat-lookup time instead).
///
/// **This is the one place the order lives.** Java's `getValue(stat, base)` is
/// `(mul × base) + add`, and the alternative reading — folding `add` inside the
/// multiply — agrees on every stat carrying only one kind of modifier, so a
/// respelling of this formula elsewhere can be wrong for years without a test
/// noticing. `water::breath_ms` was, until 2026-08-18. Call this; do not
/// rewrite it.
///
/// **One term is deliberately missing.** Java adds
/// `getMoveTypeValue(stat, creature.getMoveType())`, which this cannot: the
/// move type is not a property of `StatModifiers`. That is safe only because
/// of what the datapack contains — the sole stats any `StatByMoveType` effect
/// on this dist targets are `REGENERATE_*` (64 entries) and `EVASION` (1), and
/// both are finalized at their own call sites, which do add the term
/// (`game_loop::stats::regen`, `game_loop::combat`). A stat that acquires a
/// `by_move_type` entry **and** comes through here would silently lose it, so
/// check that before routing a new stat to this function.
pub(crate) fn finalize(mods: &StatModifiers, stat: Stat, base: f64) -> f64 {
    if let Some(&fixed) = mods.fixed.get(&stat) {
        return fixed;
    }
    let mul = mods.mul.get(&stat).copied().unwrap_or(1.0);
    let add = mods.add.get(&stat).copied().unwrap_or(0.0);
    base * mul + add
}

/// The armor-conditioned passive buffs currently in effect for a player: for
/// every known passive skill carrying stat effects, the subset whose
/// `<armorType>` condition passes against the worn gear, as a hidden permanent
/// `ActiveBuff` (Java's `Player.addSkill` passive effects, re-evaluated at pump
/// time). Skills whose effects are all gated out contribute nothing. Shared by
/// `from_char` (enter-world) and `game_loop::stats::passive_skills` (equip changes).
/// `BaseStats` = the class template's six values **plus every flat bonus that
/// stacks onto them**: worn hennas (Java `recalcHennaStats`) and complete armor
/// sets (`BaseStatFinalizer`'s `getBaseStatValue`).
///
/// This exists because the composition had drifted into three hand-rolled
/// copies — the login build, the henna redraw, and (once sets landed) the
/// paperdoll change — and a term added to one is invisible to the others. Any
/// new flat base-stat source belongs here and nowhere else.
///
/// `None` when the object has no `Player`, i.e. nothing to compose for.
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

/// [`compose_base_stats`]'s arithmetic, for the login path that has the three
/// inputs in hand before the object exists to look them up on.
///
/// Java sums the set bonus as a double into the finalizer's base value and the
/// consumer truncates; every `<stat val>` on this dist is a whole number, so
/// the cast is exact rather than lossy.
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

/// Java `CreatureStat.mergeAdd`/`mergeMul`/`mergeMoveTypeValue`/
/// `mergePositionTypeValue` — accumulate one effect's contribution into the
/// modifier maps (multiple buffs on the same stat stack).
///
/// A *qualified* effect goes to its own map instead of `add`/`mul`, exactly as
/// Java routes it: it must not be folded into `add`/`mul`, or it would apply in
/// every state rather than the one it names. Each kind keeps Java's own merge
/// and identity — move type adds into 0.0, position multiplies into 1.0 — so
/// `mode` is not consulted on either path.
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
            // `mergePositionTypeValue(stat, position, (amount/100)+1, MathUtil::mul)`
            // — the percentage is turned into a multiplier by the *handler*,
            // not the merge, and stacking positions multiply.
            *mods
                .by_position
                .entry((effect.stat, position))
                .or_insert(1.0) *= (effect.amount / 100.0) + 1.0;
            return;
        }
        None => {}
    }
    match effect.mode {
        StatModifierType::Diff => {
            *mods.add.entry(effect.stat).or_insert(0.0) += effect.amount;
        }
        StatModifierType::Per => {
            let entry = mods.mul.entry(effect.stat).or_insert(1.0);
            *entry *= (effect.amount / 100.0) + 1.0;
        }
    }
}
