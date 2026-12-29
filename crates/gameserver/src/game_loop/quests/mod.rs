//! The quest engine. It calls the scripts of `crate::scripts` when something happens to a
//! player or NPC.
//!
//! All scripts are registered at boot in a [`QuestRegistry`]. A script has no state of its
//! own. It gets a [`QuestCtx`] with the world and the involved player and NPC, and the
//! player's progress is in the `Quests` component, which is saved in `character_quests`.

/// A quest or NPC script. An `id()` above 0 is a real quest, which has a quest window and
/// is saved. Any other id is a script that only handles dialogs or NPC behaviour, for
/// example `ClanMaster`.
pub trait QuestScript: Send + Sync {
    fn id(&self) -> i32;
    /// The name used in the registry, in the database and in links.
    fn name(&self) -> &'static str;
    /// The title in the list of quests to choose from.
    fn description(&self) -> &'static str {
        self.name()
    }
    /// The folder under `data/scripts/` with the script's pages.
    fn html_dir(&self) -> &'static str;
    /// NPCs who start this quest.
    fn start_npcs(&self) -> &[i32];
    /// NPCs whose quest window lists this quest.
    fn talk_npcs(&self) -> &[i32];
    /// Monsters whose death is reported to this quest.
    fn kill_npcs(&self) -> &[i32] {
        &[]
    }
    /// Monsters whose damage is reported to this quest.
    fn attack_npcs(&self) -> &[i32] {
        &[]
    }
    /// NPCs whose spawn is reported to this quest.
    fn spawn_npcs(&self) -> &[i32] {
        &[]
    }
    /// NPCs that tell this quest when a player comes into their aggro range.
    fn aggro_enter_npcs(&self) -> &[i32] {
        &[]
    }

    /// NPCs that tell this script when they answer the call of a clan mate.
    fn faction_call_npcs(&self) -> &[i32] {
        &[]
    }

    fn spell_finished_npcs(&self) -> &[i32] {
        &[]
    }

    /// Monsters that ask this script before they attack a player on sight.
    fn npc_hate_npcs(&self) -> &[i32] {
        &[]
    }

    fn skill_see_npcs(&self) -> &[i32] {
        &[]
    }

    /// NPCs that watch for creatures. Once per second they look around within their aggro
    /// range, and [`on_creature_see`](Self::on_creature_see) runs once for each new
    /// creature.
    fn creature_see_npcs(&self) -> &[i32] {
        &[]
    }
    /// NPCs whose chat window this script replaces. Clicking one runs
    /// [`QuestScript::on_first_talk`], and the default page `data/html/default/<id>.htm` is
    /// not used.
    fn first_talk_npcs(&self) -> &[i32] {
        &[]
    }
    /// Items that are removed when the player leaves the quest.
    fn quest_items(&self) -> &[i32] {
        &[]
    }
    /// The page to show instead of `on_talk` if the player may not take the quest, `None`
    /// if they may.
    fn start_condition_html(&self, ctx: &mut QuestCtx) -> Option<String> {
        let _ = ctx;
        None
    }
    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String>;
    /// The chat window of an NPC in [`first_talk_npcs`](Self::first_talk_npcs). `None`
    /// shows nothing, for scripts that have already sent their own packet.
    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let _ = ctx;
        None
    }
    /// The player has clicked a link on a page (`Quest <Name> <event>`). Timers run
    /// [`QuestScript::on_timer`] instead.
    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let _ = (ctx, event);
        None
    }
    fn on_kill(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// A monster has taken damage from a player. The last hit runs this before `on_kill`.
    fn on_attack(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// An NPC has spawned. No player is involved, so `ctx.player` and `ctx.client_id` are
    /// 0, and methods that need a player must not be called.
    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// A timer has fired. For a timer from `start_script_timer`, `ctx.npc` and `ctx.player`
    /// are those it belongs to, 0 for none. No page is shown.
    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let _ = (ctx, name);
    }
    /// Runs once at boot after the static spawns, for example to spawn the script's own
    /// NPCs. `ctx.player` and `ctx.npc` are 0.
    fn on_load(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// A player has come into this monster's aggro range, and it has just noticed them.
    fn on_aggro_range_enter(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }

    /// The NPC answers the call of `caller`, which the player has attacked.
    fn on_faction_call(&self, ctx: &mut QuestCtx, caller: i32) {
        let _ = (ctx, caller);
    }

    /// Whether this monster may attack the player on sight.
    fn on_npc_hate(&self, ctx: &mut QuestCtx) -> bool {
        let _ = ctx;
        true
    }

    /// This NPC has finished casting the skill.
    fn on_spell_finished(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let _ = (ctx, skill_id);
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let _ = (ctx, skill_id);
    }

    /// A player or NPC came into this NPC's sight for the first time since it spawned.
    /// `ctx.player` is 0 unless the creature is a player.
    fn on_creature_see(&self, ctx: &mut QuestCtx, creature: i32) {
        let _ = (ctx, creature);
    }
    /// Whether the script wants to know when players log in, click a tutorial mark or pick
    /// up an item.
    fn handles_global_events(&self) -> bool {
        false
    }
    /// Called at the end of entering the world. `ctx.npc` is 0.
    fn on_login(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// The player clicked a question mark of the tutorial. All scripts share the mark ids.
    fn on_tutorial_mark(&self, ctx: &mut QuestCtx, mark_id: i32) {
        let _ = (ctx, mark_id);
    }
    /// The player picked up an item from the ground. `ctx.npc` is 0.
    fn on_item_pickup(&self, ctx: &mut QuestCtx, item_id: i32) {
        let _ = (ctx, item_id);
    }
    /// The player's level went up or down. `ctx.npc` is 0.
    fn on_level_changed(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// The class changed, by a class change or a switch of subclass. `ctx.npc` is 0.
    fn on_profession_change(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// Called for every link the player clicks in a chat or tutorial window, after the link
    /// itself was handled. `ctx.npc` is 0.
    fn on_player_bypass(&self, ctx: &mut QuestCtx, command: &str) {
        let _ = (ctx, command);
    }
    /// The castles whose sieges run [`on_castle_siege_start`](Self::on_castle_siege_start)
    /// and [`on_castle_siege_finish`](Self::on_castle_siege_finish).
    fn siege_castles(&self) -> &[i32] {
        &[]
    }
    /// `ON_CASTLE_SIEGE_START`. `ctx.player` and `ctx.npc` are 0.
    fn on_castle_siege_start(&self, ctx: &mut QuestCtx, castle_id: i32) {
        let _ = (ctx, castle_id);
    }
    /// `ON_CASTLE_SIEGE_FINISH`. `ctx.player` and `ctx.npc` are 0.
    fn on_castle_siege_finish(&self, ctx: &mut QuestCtx, castle_id: i32) {
        let _ = (ctx, castle_id);
    }
    /// The zones that call [`on_enter_zone`](Self::on_enter_zone).
    fn enter_zones(&self) -> &'static [i32] {
        &[]
    }
    /// A player has entered the script zone `zone_id`. `ctx.npc` is 0.
    fn on_enter_zone(&self, ctx: &mut QuestCtx, zone_id: i32) {
        let _ = (ctx, zone_id);
    }
    /// NPCs that call [`on_move_finished`](Self::on_move_finished) when they arrive.
    fn move_finished_npcs(&self) -> &[i32] {
        &[]
    }
    /// The NPC has reached the end of its move. `ctx.player` is 0.
    fn on_move_finished(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// NPCs that hear [`QuestCtx::broadcast_event`] from nearby NPCs.
    fn event_received_npcs(&self) -> &[i32] {
        &[]
    }
    /// This NPC has received an event from the NPC `sender`. `reference` is the object that
    /// the sender passed along, 0 for none. `ctx.player` is 0.
    fn on_event_received(&self, ctx: &mut QuestCtx, event: &str, sender: i32, reference: i32) {
        let _ = (ctx, event, sender, reference);
    }
}

mod ctx;
mod ctx_batch1;
mod ctx_batch2;
mod ctx_beginner;
mod ctx_clan;
mod ctx_ct0;
mod ctx_first_attacker;
mod ctx_items;
mod ctx_npc;
mod ctx_npc_ai;
mod ctx_party;
mod ctx_pets;
mod ctx_player;
mod ctx_q222;
mod ctx_raid;
mod ctx_relations;
mod ctx_timers;
mod ctx_ui;
pub(crate) mod dispatch;
mod registry;
mod render;
mod sound;

pub(crate) use ctx::{QuestCtx, add_quest_exp_and_sp};
pub(crate) use ctx_timers::handle_script_timer;
#[cfg(test)]
pub(crate) use dispatch::notify_attack;
pub(crate) use dispatch::{
    abandon_quest, active_quest_count, handle_creature_see_sweep, handle_quest_timer,
    handle_request_quest_abort, handle_request_quest_list, handle_tutorial_bypass,
    notify_aggro_range_enter, notify_attack_with_damage, notify_castle_siege_finish,
    notify_castle_siege_start, notify_enter_zone, notify_faction_call, notify_first_talk,
    notify_item_pickup, notify_kill, notify_level_changed, notify_load, notify_login,
    notify_move_finished, notify_player_bypass, notify_profession_change, notify_skill_see,
    notify_spawn, notify_spell_finished, notify_tutorial_event, notify_tutorial_mark,
    npc_hate_allows, quest_link,
};
pub(crate) use registry::QuestRegistry;
use render::{load_quest_html, no_quest_html, send_no_quest_html, show_result};
pub(crate) use sound::QuestSound;
