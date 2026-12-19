//! CT_0 script timers (`Quest.startScriptTimer` / `ScriptTimer` /
//! `onTimerEvent`).
//!
//! Java keys a timer by `(name, npc, player)` (either may be null) per
//! script, refuses to start a duplicate (`computeIfAbsent`), fires
//! `onTimerEvent(name, npc, player)` — never `onEvent`, and no html is shown
//! — and cancels it when its NPC decays (`Npc.onDecay → stopScriptTimers`) or
//! its player logs out. Here the live set is `World.script_timers` (`0` stands
//! for Java's null); the decay/logout cancellations are applied lazily at fire
//! time: a timer whose bound NPC is gone or whose bound player is offline is
//! dropped instead of fired.

use super::QuestCtx;
use crate::game_loop::helpers;
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

impl<'w> QuestCtx<'w> {
    /// CT_0 `startScriptTimer(name, delayMs, npc, player[, repeating])` — pass
    /// `0` for a null npc/player (`ctx.npc` / `ctx.player` for the usual
    /// "this NPC / this player"). A timer already live under the same key is
    /// left alone, like Java's `computeIfAbsent`. `repeating` fires every
    /// `delay_ms` until cancelled.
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

    /// CT_0 `startScriptTimer(name, delay, period, npc, player)`.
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

    /// CT_0 `hasScriptTimer(name, npc, player)`.
    pub fn has_script_timer(&self, name: &str, npc: i32, player: i32) -> bool {
        self.world
            .script_timers
            .contains_key(&(self.script.name(), name.to_string(), npc, player))
    }

    /// CT_0 `cancelScriptTimer(name, npc, player)`.
    pub fn cancel_script_timer(&mut self, name: &str, npc: i32, player: i32) {
        self.world
            .script_timers
            .remove(&(self.script.name(), name.to_string(), npc, player));
    }

    /// CT_0 `cancelScriptTimers(name)` — every key of that name.
    pub fn cancel_script_timers(&mut self, name: &str) {
        let quest = self.script.name();
        self.world
            .script_timers
            .retain(|(q, n, _, _), _| !(*q == quest && n == name));
    }
}

/// `ScheduledTask::ScriptTimer` firing: seq check, the lazy decay/logout
/// cancellation, `on_timer`, then the repeat re-arm.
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
    let npc_gone = npc != 0
        && !world
            .objects
            .has_component::<crate::model::npc::Npc>(&npc);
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
        // Java `ScriptTimer.run`: a one-shot releases itself *before* the
        // callback, so the script may restart the same timer from inside it.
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
