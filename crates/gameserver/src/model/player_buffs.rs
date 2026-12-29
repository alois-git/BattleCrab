//! Adds and removes the buffs of a player.

use crate::data::GameData;

use super::Player;
use super::components::skills::Buffs;
use super::components::stats::{BaseStats, CombatStats, Speeds, StatModifiers};
use super::inventory::Inventory;
use super::skill::active_buff::ActiveBuff;
use super::stat_finalize::apply_modifier;
use super::stats::Stat;

/// How many buffs, songs and dances a creature can hold in all:
/// `MaxBuffAmount`, plus the slots of Divine Inspiration 1405.
pub fn max_held_buffs(data: &GameData, mods: Option<&StatModifiers>) -> usize {
    let bonus_slots = mods
        .and_then(|mods| mods.add.get(&Stat::MaxBuffSlots))
        .map_or(0, |bonus| *bonus as i32);
    (data.combat_caps.max_buff_count + bonus_slots).max(0) as usize
}

impl Player {
    /// Adds a buff and computes the stats again. Returns `false` if a stronger buff of the
    /// same type is already active. If `MaxBuffAmount` is reached, the oldest buff is
    /// removed.
    pub fn apply_buff(
        &self,
        data: &GameData,
        base: &BaseStats,
        mods: &mut StatModifiers,
        inventory: &Inventory,
        buffs: &mut Buffs,
        speeds: &mut Speeds,
        combat: &mut CombatStats,
        buff: ActiveBuff,
    ) -> bool {
        // Entries for passive skills are not real buffs. They never replace one and take no
        // place.
        if buff.passive {
            for effect in &buff.effects {
                apply_modifier(mods, effect);
            }
            buffs.0.push(buff);
            self.recalculate_stats(data, base, mods, inventory, speeds, combat);
            return true;
        }

        if !buffs.make_room_for(&buff) {
            return false;
        }

        // Normally these buffs were already removed by `apply_continuous_effects`, which
        // also ends their side effects. This covers callers that add a buff directly.
        let max_held = max_held_buffs(data, Some(mods));
        for skill_id in buffs.displaced_by(buff.skill_id, &buff.abnormal_type, buff.slot, max_held)
        {
            buffs.0.retain(|b| b.skill_id != skill_id);
        }

        buffs.0.push(buff);
        // Another buff was removed, so the stat changes are collected from scratch.
        self.rebuild_modifiers(data, base, mods, inventory, buffs, speeds, combat);
        true
    }

    /// Removes a buff and computes the stats again.
    pub fn remove_buff(
        &self,
        data: &GameData,
        base: &BaseStats,
        mods: &mut StatModifiers,
        inventory: &Inventory,
        buffs: &mut Buffs,
        speeds: &mut Speeds,
        combat: &mut CombatStats,
        skill_id: i32,
    ) {
        buffs.0.retain(|b| b.skill_id != skill_id);
        self.rebuild_modifiers(data, base, mods, inventory, buffs, speeds, combat);
    }

    /// Collects the stat changes of all active buffs from scratch and computes the stats.
    /// Subtracting a single buff would add up rounding errors.
    pub fn rebuild_modifiers(
        &self,
        data: &GameData,
        base: &BaseStats,
        mods: &mut StatModifiers,
        inventory: &Inventory,
        buffs: &Buffs,
        speeds: &mut Speeds,
        combat: &mut CombatStats,
    ) {
        mods.add.clear();
        mods.mul.clear();
        mods.by_move_type.clear();
        mods.by_position.clear();
        for buff in &buffs.0 {
            for effect in &buff.effects {
                apply_modifier(mods, effect);
            }
        }
        self.recalculate_stats(data, base, mods, inventory, speeds, combat);
    }
}
