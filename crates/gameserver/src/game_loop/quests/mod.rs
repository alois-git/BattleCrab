//! The quest engine — the Rust counterpart of Java's script framework
//! (`Quest`/`AbstractScript` dispatch, the `QuestLink` bypass handler,
//! `QuestManager`). Scripts are compiled-in trait objects (see
//! `crate::scripts`) registered once at boot in a [`QuestRegistry`]; the
//! per-player progress they mutate is the `Quests` component
//! (`model/quest.rs`), mirrored row-per-var to `character_quests`.
//!
//! Borrow shape: the registry lives behind `World.quests: Arc<…>` (the
//! `World.geo` pattern) — entry points clone the script handle out of it,
//! then build a [`QuestCtx`] around `&mut World` and hand that to the
//! script. Scripts are stateless; all state flows through the ctx.

/// One compiled-in script (Java: a `Quest` subclass). Implementations are
/// stateless — everything they touch goes through the [`QuestCtx`]. `id() >
/// 0` = a real quest (QuestList/quest window/DB rows); `id() <= 0` = a
/// utility script (dialog-only, e.g. `ClanMaster`).
pub trait QuestScript: Send + Sync {
    fn id(&self) -> i32;
    /// Registry/DB/bypass key (Java: the class simple name).
    fn name(&self) -> &'static str;
    /// CT_0 `Quest.getDescription()` — the title passed to `super(id,
    /// "…")`, shown by the multi-quest chooser (`[Letters of Love (In
    /// Progress)]`). Defaults to [`name`](Self::name) for scripts that predate
    /// the CT_0 ports.
    fn description(&self) -> &'static str {
        self.name()
    }
    /// Directory under `data/scripts/` holding this script's htmls
    /// (Java `Quest.getPath()`).
    fn html_dir(&self) -> &'static str;
    /// NPCs this quest can be started at (`addStartNpc`).
    fn start_npcs(&self) -> &[i32];
    /// NPCs whose quest window lists this quest (`addTalkId`).
    fn talk_npcs(&self) -> &[i32];
    /// Monsters whose death notifies this quest (`addKillId`).
    fn kill_npcs(&self) -> &[i32] {
        &[]
    }
    /// Monsters whose taking damage notifies this quest (`addAttackId`).
    fn attack_npcs(&self) -> &[i32] {
        &[]
    }
    /// NPCs whose (re)spawn notifies this quest (`addSpawnId`).
    fn spawn_npcs(&self) -> &[i32] {
        &[]
    }
    /// NPCs that notify this quest when they *witness* a skill (`addSkillSeeId`)
    /// — quest 350's Soul Crystal absorb.
    fn aggro_enter_npcs(&self) -> &[i32] {
        &[]
    }

    /// NPCs that tell this script when they answer the call of a clan mate
    /// (`addFactionCallId`).
    fn faction_call_npcs(&self) -> &[i32] {
        &[]
    }

    fn spell_finished_npcs(&self) -> &[i32] {
        &[]
    }

    /// Monsters that ask this script before they aggro a player
    /// (`addNpcHateId`).
    fn npc_hate_npcs(&self) -> &[i32] {
        &[]
    }

    fn skill_see_npcs(&self) -> &[i32] {
        &[]
    }

    /// NPCs that watch for creatures entering their sight (`addCreatureSeeId`;
    /// Java's `CreatureSeeTaskManager` scans once per second over the
    /// template's aggro range and fires once per newly-seen creature).
    fn creature_see_npcs(&self) -> &[i32] {
        &[]
    }
    /// NPCs whose chat window this script *replaces* (`addFirstTalkId`).
    /// Java's `NpcAction`: when an NPC carries an `ON_NPC_FIRST_TALK`
    /// listener, clicking it fires [`QuestScript::on_first_talk`] **instead
    /// of** `Npc.showChatWindow` — the default `data/html/default/<id>.htm`
    /// is never consulted for that NPC.
    fn first_talk_npcs(&self) -> &[i32] {
        &[]
    }
    /// Items removed from the inventory when the quest exits
    /// (`registerQuestItems`).
    fn quest_items(&self) -> &[i32] {
        &[]
    }
    /// The `addCondMinLevel`-family gate: the html shown instead of
    /// `on_talk` while the player can't take the quest, `None` when
    /// eligible (Java `getStartConditionHtml`).
    fn start_condition_html(&self, ctx: &mut QuestCtx) -> Option<String> {
        let _ = ctx;
        None
    }
    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String>;
    /// `onFirstTalk` — the whole chat window for a [`first_talk_npcs`] NPC.
    /// Returning `None` sends nothing (Java's null return, used by scripts
    /// that already pushed their own packet).
    ///
    /// [`first_talk_npcs`]: QuestScript::first_talk_npcs
    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let _ = ctx;
        None
    }
    /// HTML-button events (`Quest <Name> <event>` bypasses) and quest-timer
    /// names (Java routes both through `onEvent`; timers arrive via
    /// [`QuestScript::on_timer`] here for the trait's clarity).
    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let _ = (ctx, event);
        None
    }
    fn on_kill(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// A registered monster took damage from a player (`onAttack`). Fired
    /// per damage application, including the killing blow (before
    /// `on_kill`).
    fn on_attack(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// A registered NPC (re)spawned (`onSpawn`). **No player is involved**:
    /// `ctx.player`/`ctx.client_id` are 0 and the player-touching ctx
    /// methods must not be called.
    fn on_spawn(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// A timer fired. Classic `start_quest_timer` timers and CT_0
    /// `start_script_timer` timers (`onTimerEvent(event, npc, player)`) both
    /// land here; for the CT_0 kind `ctx.npc` / `ctx.player` are the timer's
    /// bound npc / player (0 = Java's null). Nothing is rendered.
    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let _ = (ctx, name);
    }
    /// Runs once at boot after the world spawns (the script constructor's
    /// side effects in Java, e.g. Q652's `addSpawn(TANTAN, …)`). `ctx.player`
    /// and `ctx.npc` are 0.
    fn on_load(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// A registered NPC witnessed `skill_id` being cast (`onSkillSee`).
    /// `ctx.npc` is the witnessing NPC and `ctx.player` the caster.
    /// `onAggroRangeEnter` — a player walked into this monster's aggro
    /// range and the scan just noticed them (first hate seeded).
    fn on_aggro_range_enter(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }

    /// `onFactionCall`: the in-context NPC answers the call of `caller`, which
    /// the in-context player attacked.
    fn on_faction_call(&self, ctx: &mut QuestCtx, caller: i32) {
        let _ = (ctx, caller);
    }

    /// `onNpcHate`: whether this monster may aggro the in-context player
    /// (`false` keeps it calm towards them).
    fn on_npc_hate(&self, ctx: &mut QuestCtx) -> bool {
        let _ = ctx;
        true
    }

    /// `onSpellFinished` — this NPC finished casting `skill_id` (fires at
    /// Java's `EVT_FINISH_CASTING`, after the cast bar completes).
    fn on_spell_finished(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let _ = (ctx, skill_id);
    }

    fn on_skill_see(&self, ctx: &mut QuestCtx, skill_id: i32) {
        let _ = (ctx, skill_id);
    }

    /// `onCreatureSee` — `creature` (a player or another NPC) entered this
    /// NPC's sight for the first time since spawn. `ctx.player` carries the
    /// creature when it is a player, else 0.
    fn on_creature_see(&self, ctx: &mut QuestCtx, creature: i32) {
        let _ = (ctx, creature);
    }
    /// Whether this script subscribes to the GLOBAL_PLAYERS event stream
    /// (Java's `@RegisterEvent` login / tutorial-mark / item-pickup
    /// listeners). Opt-in so the enter-world path only builds a ctx for
    /// scripts that care.
    fn handles_global_events(&self) -> bool {
        false
    }
    /// `ON_PLAYER_LOGIN` — fired at the end of the enter-world burst.
    /// `ctx.npc` is 0.
    fn on_login(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// `ON_PLAYER_PRESS_TUTORIAL_MARK` — the player clicked a shown tutorial
    /// question mark. The mark-id namespace is global across scripts.
    fn on_tutorial_mark(&self, ctx: &mut QuestCtx, mark_id: i32) {
        let _ = (ctx, mark_id);
    }
    /// `ON_PLAYER_ITEM_PICKUP` — the player picked `item_id` up off the
    /// ground. `ctx.npc` is 0.
    fn on_item_pickup(&self, ctx: &mut QuestCtx, item_id: i32) {
        let _ = (ctx, item_id);
    }
    /// `ON_PLAYER_LEVEL_CHANGED` — the player's level went up or down.
    /// `ctx.npc` is 0.
    fn on_level_changed(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// `ON_PLAYER_PROFESSION_CHANGE` — the active class changed (a class
    /// transfer or a subclass switch). `ctx.npc` is 0.
    fn on_profession_change(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// `ON_PLAYER_BYPASS` — any bypass the player sent, from an html window or
    /// the tutorial window, after its own handler ran. `ctx.npc` is 0.
    fn on_player_bypass(&self, ctx: &mut QuestCtx, command: &str) {
        let _ = (ctx, command);
    }
    /// `setCastleSiegeStartId` / `setCastleSiegeFinishId`: the castles whose
    /// sieges fire [`on_castle_siege_start`](Self::on_castle_siege_start) and
    /// [`on_castle_siege_finish`](Self::on_castle_siege_finish).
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
    /// `addEnterZoneId`: the script zones whose entry fires
    /// [`on_enter_zone`](Self::on_enter_zone).
    fn enter_zones(&self) -> &'static [i32] {
        &[]
    }
    /// `onEnterZone` for a player: they just stepped into script zone
    /// `zone_id`. `ctx.npc` is 0.
    fn on_enter_zone(&self, ctx: &mut QuestCtx, zone_id: i32) {
        let _ = (ctx, zone_id);
    }
    /// NPCs whose arrival at a move destination fires
    /// [`on_move_finished`](Self::on_move_finished) (`addMoveFinishedId`).
    fn move_finished_npcs(&self) -> &[i32] {
        &[]
    }
    /// `onMoveFinished` — the in-context NPC reached the end of its move
    /// (`CreatureAI.notifyActionArrived`). `ctx.player` is 0.
    fn on_move_finished(&self, ctx: &mut QuestCtx) {
        let _ = ctx;
    }
    /// NPCs that hear [`QuestCtx::broadcast_event`] from nearby NPCs
    /// (`addEventReceivedId`).
    fn event_received_npcs(&self) -> &[i32] {
        &[]
    }
    /// `onEventReceived(eventName, sender, receiver, reference)`: `ctx.npc` is
    /// the receiver; `reference` is the object the sender passed (0 for
    /// Java's null). `ctx.player` is 0. The return value is ignored, as the
    /// dispatcher ignores it in Java.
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
    abandon_quest, active_quest_count, handle_creature_see_sweep, handle_quest_timer, handle_request_quest_abort,
    handle_request_quest_list, handle_tutorial_bypass, notify_aggro_range_enter, notify_faction_call,
    notify_attack_with_damage, notify_castle_siege_finish, notify_castle_siege_start,
    notify_enter_zone, notify_first_talk, notify_item_pickup, notify_kill, notify_level_changed,
    notify_load, notify_login, notify_move_finished, notify_player_bypass,
    notify_profession_change, notify_skill_see, notify_spawn, notify_spell_finished,
    notify_tutorial_event, notify_tutorial_mark, npc_hate_allows, quest_link,
};
pub(crate) use registry::QuestRegistry;
use render::{load_quest_html, no_quest_html, send_no_quest_html, show_result};
pub(crate) use sound::QuestSound;
