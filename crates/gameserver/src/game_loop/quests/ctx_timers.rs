//! The timers of scripts.
//!
//! A timer belongs to its name, an NPC and a player. Either of the two can be 0 for none. A
//! timer that is already running is not started again. When it fires, the script gets
//! `on_timer` and no page is shown.
//!
//! When a timer's NPC is gone or its player is offline, the timer is dropped at the moment
//! it should fire.

use super::QuestCtx;
use crate::game_loop::helpers;
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

impl<'w> QuestCtx<'w> {
    /// Starts a timer for an NPC and a player, 0 for none. Does nothing if the same timer
    /// is already running. A `repeating` timer fires every `delay_ms` until it is
    /// cancelled.
    pub fn start_script_timer(
        &mut self,
        name: &str,
        delay_ms: u64,
        npc: i32,
        player: i32,
        repeating: bool,
    ) {
        let period = if repeating { delay_ms } else { 0 };
        self.start_script_timer_periodic(name, delay_ms, period, npc, player);
    }

    pub fn start_script_timer_periodic(
        &mut self,
        name: &str,
        delay_ms: u64,
        period_ms: u64,
        npc: i32,
        player: i32,
    ) {
        if self.simulated {
            return;
        }
        let quest = self.script.name();
        let key = (quest, name.to_string(), npc, player);
        if self.world.script_timers.contains_key(&key) {
            return;
        }
        let seq = self.world.next_request_seq();
        self.world.script_timers.insert(key, seq);
        let at = self.world.tick + ms_to_ticks(delay_ms).max(1);
        self.world.scheduler.schedule(
            at,
            ScheduledTask::ScriptTimer {
                quest,
                name: name.to_string(),
                npc,
                player,
                seq,
                period_ms,
            },
        );
    }

    pub fn has_script_timer(&self, name: &str, npc: i32, player: i32) -> bool {
        self.world
            .script_timers
            .contains_key(&(self.script.name(), name.to_string(), npc, player))
    }

    pub fn cancel_script_timer(&mut self, name: &str, npc: i32, player: i32) {
        self.world
            .script_timers
            .remove(&(self.script.name(), name.to_string(), npc, player));
    }

    /// Cancels all timers with this name.
    pub fn cancel_script_timers(&mut self, name: &str) {
        let quest = self.script.name();
        self.world
            .script_timers
            .retain(|(q, n, _, _), _| !(*q == quest && n == name));
    }
}

/// Runs a script timer. It does nothing if the timer was cancelled or its NPC or player is
/// gone. A repeating timer starts again.
pub(crate) fn handle_script_timer(
    world: &mut World,
    quest: &'static str,
    name: String,
    npc: i32,
    player: i32,
    seq: u64,
    period_ms: u64,
) {
    let key = (quest, name, npc, player);
    if world.script_timers.get(&key) != Some(&seq) {
        return; // cancelled, or superseded by a newer start
    }
    let npc_gone = npc != 0 && !world.objects.has_component::<crate::model::npc::Npc>(&npc);
    let client_id = if player != 0 {
        helpers::client_for_player(world, player)
    } else {
        Some(0)
    };
    let (Some(client_id), false) = (client_id, npc_gone) else {
        world.script_timers.remove(&key);
        return;
    };
    if period_ms == 0 {
        // A timer that fires once is removed before the callback, so that the script can
        // start it again from there.
        world.script_timers.remove(&key);
    }
    let registry = world.quests.clone();
    let Some(script) = registry.by_name(quest) else {
        world.script_timers.remove(&key);
        return;
    };
    {
        let mut ctx = QuestCtx::new(world, client_id, player, npc, script.clone());
        script.on_timer(&mut ctx, &key.1);
    }
    if period_ms > 0 && world.script_timers.get(&key) == Some(&seq) {
        world.scheduler.schedule(
            world.tick + ms_to_ticks(period_ms).max(1),
            ScheduledTask::ScriptTimer {
                quest,
                name: key.1,
                npc,
                player,
                seq,
                period_ms,
            },
        );
    }
}
