//! Gives access to all components of a creature that are needed to change its buffs. A buff
//! changes the stats, so the player, the base stats, the bonuses, the items, the buffs, the
//! speeds and the combat values are needed together.

use crate::data::GameData;
use crate::model::Player;
use crate::model::components;

use crate::model::inventory::Inventory;
use crate::model::skill::active_buff::ActiveBuff;
use crate::world::World;

/// A resolved buff-editing borrow. Obtain one with [`with_stat_ctx`].
pub(crate) struct StatCtx<'a> {
    data: &'a GameData,
    player: &'a Player,
    base: &'a components::stats::BaseStats,
    mods: &'a mut components::stats::StatModifiers,
    inventory: &'a Inventory,
    buffs: &'a mut components::skills::Buffs,
    speeds: &'a mut components::stats::Speeds,
    combat: &'a mut components::stats::CombatStats,
}

impl StatCtx<'_> {
    /// Adds a buff. Returns false if an equal or stronger one of the same type is active.
    pub(crate) fn apply(&mut self, buff: ActiveBuff) -> bool {
        self.player.apply_buff(
            self.data,
            self.base,
            self.mods,
            self.inventory,
            self.buffs,
            self.speeds,
            self.combat,
            buff,
        )
    }

    /// Computes the bonuses again after an active buff was changed.
    pub(crate) fn rebuild(&mut self) {
        self.player.rebuild_modifiers(
            self.data,
            self.base,
            self.mods,
            self.inventory,
            self.buffs,
            self.speeds,
            self.combat,
        );
    }

    /// Removes a buff. Does nothing if it is not active.
    pub(crate) fn remove(&mut self, skill_id: i32) {
        self.player.remove_buff(
            self.data,
            self.base,
            self.mods,
            self.inventory,
            self.buffs,
            self.speeds,
            self.combat,
            skill_id,
        );
    }
}

/// Runs `f` with the components needed to change buffs. Returns `None` without running it
/// if the object is gone or lacks one of them.
///
/// The world cannot be used inside `f`. Read from it before, and send packets after.
pub(crate) fn with_stat_ctx<R>(
    world: &mut World,
    object_id: i32,
    f: impl FnOnce(&mut StatCtx<'_>) -> R,
) -> Option<R> {
    let World { objects, data, .. } = world;
    let (player, base, mut mods, inventory, mut buffs, mut speeds, mut combat) = objects
        .get_many_mut::<(
            &Player,
            &components::stats::BaseStats,
            &mut components::stats::StatModifiers,
            &Inventory,
            &mut components::skills::Buffs,
            &mut components::stats::Speeds,
            &mut components::stats::CombatStats,
        )>(&object_id)?;
    let mut ctx = StatCtx {
        data,
        player,
        base,
        mods: &mut mods,
        inventory,
        buffs: &mut buffs,
        speeds: &mut speeds,
        combat: &mut combat,
    };
    Some(f(&mut ctx))
}
