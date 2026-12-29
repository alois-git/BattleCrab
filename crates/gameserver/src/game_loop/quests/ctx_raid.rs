//! The raid bosses that players summon in quests 604, 610, 616 and 625. A global variable
//! stores when each boss may be summoned again.

use super::QuestCtx;
use crate::game_loop::upkeep::global_vars;

const ALTAR_RETURN_MS: i64 = 36 * 60 * 60 * 1000;

impl<'w> QuestCtx<'w> {
    pub fn wall_clock_ms(&self) -> i64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or_default()
    }

    pub fn global_i64(&self, name: &str, default: i64) -> i64 {
        global_vars::get_i64(self.world, name, default)
    }

    /// Saves the value at once.
    pub fn set_global(&mut self, name: &str, value: impl ToString) {
        global_vars::set(self.world, name, value);
    }

    /// Whether the boss cannot be summoned now. That is so until its respawn time has
    /// passed, and while it is alive.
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

    /// How many quests the player has started.
    pub fn active_quest_count(&self) -> usize {
        super::dispatch::active_quest_count(self.world, self.player)
    }
}
