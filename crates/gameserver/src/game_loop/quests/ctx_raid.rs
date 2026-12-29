//! The quest-summoned raid bosses of Q604, Q610, Q616 and Q625: CT_0 keeps
//! each boss's next allowed summon time in `GlobalVariablesManager` and asks
//! whether the boss is already in the world before summoning another.

use super::QuestCtx;
use crate::game_loop::upkeep::global_vars;

const ALTAR_RETURN_MS: i64 = 36 * 60 * 60 * 1000;

impl<'w> QuestCtx<'w> {
    /// `System.currentTimeMillis()`.
    pub fn wall_clock_ms(&self) -> i64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or_default()
    }

    /// `GlobalVariablesManager.getLong(name, default)`.
    pub fn global_i64(&self, name: &str, default: i64) -> i64 {
        global_vars::get_i64(self.world, name, default)
    }

    /// `GlobalVariablesManager.set(name, value)`, persisted at once.
    pub fn set_global(&mut self, name: &str, value: impl ToString) {
        global_vars::set(self.world, name, value);
    }

    /// The quests' `isXSpawned()`: before the stored respawn time the boss
    /// counts as present (it was just killed); after it, only a live NPC
    /// with that id does (Java's `World.getVisibleObjects()` scan).
    pub fn quest_raid_present(&self, npc_id: i32, respawn_var: &str) -> bool {
        if self.wall_clock_ms() > self.global_i64(respawn_var, 0) {
            return !self.world.npcs_with_id(npc_id).is_empty();
        }
        true
    }

    /// The altar that called a raid boss leaves at once. It is back after the
    /// respawn time of its spawn line, whatever happens to the boss.
    pub fn altar_leaves_after_summon(&mut self, respawn_var: &str) {
        self.set_global(respawn_var, self.wall_clock_ms() + ALTAR_RETURN_MS);
        self.remove_npc_until_respawn();
    }

    /// `player.getAllActiveQuests().size()`: the player's started quests.
    pub fn active_quest_count(&self) -> usize {
        super::dispatch::active_quest_count(self.world, self.player)
    }
}
