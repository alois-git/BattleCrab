//! `Player::apply_buff` / `remove_buff` — landing and clearing one buff's stat
//! modifiers, and the recalc each triggers.

use crate::data::GameData;

use super::Player;
use super::components::skills::Buffs;
use super::components::stats::{BaseStats, CombatStats, Speeds, StatModifiers};
use super::inventory::Inventory;
use super::skill::BuffSlot;
use super::skill::active_buff::ActiveBuff;
use super::stat_finalize::apply_modifier;
use super::stats::Stat;

/// How many buffs of `slot`'s pool a player can hold (`MaxBuffAmount` /
/// `MaxDanceAmount`), or `None` for an uncapped pool. `EnlargeAbnormalSlot`
/// (Divine Inspiration 1405) raises the *good buff* cap only — Java's
/// `setMaxBuffCount`, which `EffectList` reads for the buff pool and never for
/// dances (G34 S4).
pub fn buff_pool_cap(data: &GameData, mods: &StatModifiers, slot: BuffSlot) -> Option<i32> {
    let bonus_slots = mods.add.get(&Stat::MaxBuffSlots).copied().unwrap_or(0.0) as i32;
    match slot {
        BuffSlot::Buff => Some(data.combat_caps.max_buff_count + bonus_slots),
        BuffSlot::Dance => Some(data.combat_caps.max_dance_count),
        BuffSlot::Uncapped => None,
    }
}

impl Player {
    /// Land a buff, applying Java `EffectList.addActive`'s stacking and the
    /// `MaxBuffAmount`/`MaxDanceAmount` slot caps, then recompute. Returns
    /// whether the buff actually landed (`false` = refused because a same-type
    /// buff of equal/higher level is already active). Java
    /// `BuffInfo.initializeEffects` → `AbstractEffect.pump`.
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
        // Passive stat-pump markers aren't real buffs — they never stack-conflict
        // or count against the caps; fold and push as before.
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

        // Slot count cap: drop the oldest same-pool buff until this one fits
        // (Java removes the oldest in-use buff of the exceeding category).
        // `apply_continuous_effects` has already expired these through
        // `handle_buff_expire`, so their `onExit` side effects ran; this only
        // catches a caller that lands a buff directly.
        let pool_cap = buff_pool_cap(data, mods, buff.slot);
        for skill_id in buffs.displaced_by(buff.skill_id, &buff.abnormal_type, buff.slot, pool_cap)
        {
            buffs.0.retain(|b| b.skill_id != skill_id);
        }

        buffs.0.push(buff);
        // A removal/override means the maps must be rebuilt from the survivors
        // (can't just fold the new one in) — same as `remove_buff`.
        self.rebuild_modifiers(data, base, mods, inventory, buffs, speeds, combat);
        true
    }

    /// Remove an expired/replaced buff and recompute from scratch (Java just
    /// removes the `BuffInfo` and calls `resetStats()`, which rebuilds the
    /// maps from the remaining active buffs — do the same here rather than
    /// trying to subtract in place, which would drift under rounding).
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

    /// Java `resetStats()` — refold the modifier maps from whatever buffs are
    /// still up, then recompute. Both buff paths end here, and so does anything
    /// that edits a live buff's effects in place: the maps cannot be patched
    /// piecemeal without drifting under rounding.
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
