//! The 3rd-class sagas (Q070–Q100) — CT_0 port of
//! `dist/game/data/scripts/quests/AbstractSagaQuest.java`.
//!
//! Every `Q000NN_SagaOf*.java` only fills the `_npc`/`_items`/`_mob`/
//! `_classId`/`_prevClass`/`_x`/`_y`/`_z`/`_text` arrays and calls
//! `registerNPCs()`; those arrays are the [`SagaData`] of the
//! `q000NN_saga_*.rs` files, and this module is the abstract class.
//!
//! Java keeps the scripted spawns in a static `SPAWN_LIST` (`Npc` → owner's
//! object id). Here each saga keeps its own map: every lookup in Java goes
//! through `findRightState`, which reads the owner's state *of the calling
//! saga*, so another saga's spawns never matter to it.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::game_loop::quests::{QuestCtx, QuestScript};

/// The per-class arrays of one `Q000NN_SagaOf*` (Java field names).
pub struct SagaData {
    pub id: i32,
    pub name: &'static str,
    pub description: &'static str,
    pub html_dir: &'static str,
    /// `_npc`.
    pub npc: [i32; 12],
    /// `_items`.
    pub items: [i32; 12],
    /// `_mob`.
    pub mob: [i32; 3],
    /// `_classId[0]` (every CT_0 saga has one; `_classId[1]` is only read for
    /// class 0x81, which does not exist in this chronicle).
    pub class_id: i32,
    /// `_prevClass[0]` — also `QUEST_CLASSES[id - 67][0]`, the class
    /// `findQuest` checks.
    pub prev_class: i32,
    /// `_x`, `_y`, `_z`.
    pub x: [i32; 3],
    pub y: [i32; 3],
    pub z: [i32; 3],
    /// `_text` — `PLAYERNAME` is replaced by the player's name.
    pub text: [&'static str; 18],
}

const ARCHON_HALISHA_NORM: [i32; 5] = [18212, 18214, 18215, 18216, 18218];
const ARCHON_MINIONS: std::ops::Range<i32> = 21646..21652;
const GUARDIAN_ANGELS: std::ops::Range<i32> = 27214..27217;

pub struct SagaQuest {
    data: SagaData,
    kill_ids: Vec<i32>,
    attack_ids: [i32; 2],
    quest_items: Vec<i32>,
    /// `SPAWN_LIST`: spawned NPC oid → owner's object id.
    spawn_list: Mutex<HashMap<i32, i32>>,
}

impl SagaQuest {
    /// The constructor + `registerNPCs()`.
    pub fn new(data: SagaData) -> Self {
        // addKillId(_mob), the archon minions, ARCHON_HALISHA_NORM, the
        // guardian angels.
        let mut kill_ids: Vec<i32> = data.mob.to_vec();
        kill_ids.extend(ARCHON_MINIONS);
        kill_ids.extend(ARCHON_HALISHA_NORM);
        kill_ids.extend(GUARDIAN_ANGELS);
        // registerQuestItems(_items) with [0] and [2] zeroed (Ice Crystal and
        // Divine Stone of Wisdom stay).
        let quest_items = data
            .items
            .iter()
            .enumerate()
            .filter(|&(i, &id)| i != 0 && i != 2 && id != 0)
            .map(|(_, &id)| id)
            .collect();
        Self {
            attack_ids: [data.mob[2], data.mob[1]],
            data,
            kill_ids,
            quest_items,
            spawn_list: Mutex::new(HashMap::new()),
        }
    }

    fn spawns(&self) -> std::sync::MutexGuard<'_, HashMap<i32, i32>> {
        self.spawn_list.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn npc(&self, i: usize) -> i32 {
        self.data.npc[i]
    }

    fn item(&self, i: usize) -> i32 {
        self.data.items[i]
    }

    fn mob(&self, i: usize) -> i32 {
        self.data.mob[i]
    }

    fn text(&self, i: usize, player_name: &str) -> String {
        self.data.text[i].replace("PLAYERNAME", player_name)
    }

    /// `autoChat(npc, _text[i].replace("PLAYERNAME", <name of player>))`.
    fn auto_chat(&self, ctx: &QuestCtx, npc_oid: i32, i: usize, player: i32) {
        let name = crate::game_loop::helpers::player_name_or_empty(ctx.world, player);
        ctx.broadcast_npc_text(npc_oid, &self.text(i, &name));
    }

    /// `addSpawn(st, mob)` — `SPAWN_LIST.put(mob, st.getPlayer().getObjectId())`.
    fn track_spawn(&self, npc_oid: i32, player: i32) {
        self.spawns().insert(npc_oid, player);
    }

    /// `findSpawn(player, npc)`.
    fn find_spawn(&self, player: i32, npc_oid: i32) -> Option<i32> {
        (self.spawns().get(&npc_oid) == Some(&player)).then_some(npc_oid)
    }

    /// `deleteSpawn(npc)`.
    fn delete_spawn(&self, ctx: &mut QuestCtx, npc_oid: i32) {
        let removed = self.spawns().remove(&npc_oid).is_some();
        if removed {
            ctx.delete_npc_oid(npc_oid);
        }
    }

    /// `findRightState(npc)` — the owner of a scripted spawn, when online and
    /// holding this quest. The caller `retarget`s to it to use the state.
    fn find_right_state(&self, ctx: &mut QuestCtx, npc_oid: i32) -> Option<i32> {
        let owner = *self.spawns().get(&npc_oid)?;
        if !ctx.player_online(owner) {
            return None;
        }
        let prev = ctx.retarget(owner);
        let has = ctx.has_qs();
        ctx.retarget(prev);
        has.then_some(owner)
    }

    /// `findQuest(player)` for the ctx player: the state, when the player is
    /// still the saga's 2nd class.
    fn find_quest(&self, ctx: &QuestCtx) -> bool {
        ctx.has_qs() && ctx.player_class_id() == self.data.prev_class
    }

    /// `getPrevClass(player)`.
    fn prev_class(&self) -> i32 {
        self.data.prev_class
    }

    /// `cast(npc, player, skillId, level)`: the visual self-cast on both.
    fn cast(ctx: &QuestCtx, skill_id: i32) {
        ctx.cast_visual(skill_id, 1);
    }

    /// The reward + class change shared by the `0-2` event and cond 20.
    fn reward_and_transfer(&self, ctx: &mut QuestCtx) {
        ctx.add_exp_and_sp(2_299_404, 0);
        ctx.give_adena(5_000_000, true);
        ctx.give_items(6622, 1);
        // player.setPlayerClass(playerClass); if (!isSubClassActive &&
        // baseClass == prevClass) setBaseClass(playerClass) — `set_class_id`
        // moves the active slot, the base class only when the player is on it.
        ctx.set_class_id(self.data.class_id);
        Self::cast(ctx, 4339);
    }

    /// `giveHalishaMark(st)` for the ctx player.
    fn give_halisha_mark(&self, ctx: &mut QuestCtx) {
        if ctx.get_int("spawned") != 0 {
            return;
        }
        if ctx.quest_items_count(self.item(3)) >= 700 {
            ctx.take_items(self.item(3), 20);
            let player = ctx.player;
            let Some((x, y, z)) = ctx.object_pos(player) else {
                return;
            };
            let Some(archon) = ctx.add_spawn(self.mob(1), x, y, z, -1, false, 0) else {
                return;
            };
            self.track_spawn(archon, player);
            ctx.set_var("spawned", "1");
            ctx.start_script_timer("Archon Hellisha has despawned", 600_000, archon, player, false);
            self.auto_chat(ctx, archon, 13, player);
            ctx.npc_attack(archon, player);
        } else {
            let n = ctx.roll_range(1, 4) as i64;
            ctx.give_items(self.item(3), n);
        }
    }
}

impl QuestScript for SagaQuest {
    fn id(&self) -> i32 {
        self.data.id
    }

    fn name(&self) -> &'static str {
        self.data.name
    }

    fn description(&self) -> &'static str {
        self.data.description
    }

    fn html_dir(&self) -> &'static str {
        self.data.html_dir
    }

    fn start_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.data.npc[0])
    }

    fn talk_npcs(&self) -> &[i32] {
        &self.data.npc
    }

    fn kill_npcs(&self) -> &[i32] {
        &self.kill_ids
    }

    fn attack_npcs(&self) -> &[i32] {
        &self.attack_ids
    }

    fn skill_see_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.data.mob[1])
    }

    fn first_talk_npcs(&self) -> &[i32] {
        std::slice::from_ref(&self.data.npc[4])
    }

    fn quest_items(&self) -> &[i32] {
        &self.quest_items
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        let (npc, player) = (ctx.npc, ctx.player);
        let htmltext: Option<&str> = match event {
            "0-011.htm" | "0-012.htm" | "0-013.htm" | "0-014.htm" | "0-015.htm" => Some(event),
            "accept" => {
                ctx.start_quest();
                ctx.give_items(self.item(10), 1);
                Some("0-03.htm")
            }
            "0-1" => {
                if ctx.player_level() < 76 {
                    if ctx.is_created() {
                        ctx.exit_quest(true, false);
                    }
                    Some("0-02.htm")
                } else {
                    Some("0-05.htm")
                }
            }
            "0-2" => {
                if !ctx.is_started() {
                    None
                } else if ctx.player_level() < 76 {
                    ctx.take_items(self.item(10), -1);
                    ctx.set_cond(20, true);
                    Some("0-08.htm")
                } else {
                    ctx.take_items(self.item(10), -1);
                    self.reward_and_transfer(ctx);
                    ctx.exit_quest(false, false);
                    Some("0-07.htm")
                }
            }
            "1-3" => {
                ctx.set_cond(3, false);
                Some("1-05.htm")
            }
            "1-4" => {
                ctx.set_cond(4, false);
                ctx.take_items(self.item(0), 1);
                if self.item(11) != 0 {
                    ctx.take_items(self.item(11), 1);
                }
                ctx.give_items(self.item(1), 1);
                Some("1-06.htm")
            }
            "2-1" => {
                ctx.set_cond(2, false);
                Some("2-05.htm")
            }
            "2-2" => {
                ctx.set_cond(5, false);
                ctx.take_items(self.item(1), 1);
                ctx.give_items(self.item(4), 1);
                Some("2-06.htm")
            }
            "3-5" => Some("3-07.htm"),
            "3-6" => {
                ctx.set_cond(11, false);
                Some("3-02.htm")
            }
            "3-7" => {
                ctx.set_cond(12, false);
                Some("3-03.htm")
            }
            "3-8" => {
                ctx.set_cond(13, false);
                ctx.take_items(self.item(2), 1);
                ctx.give_items(self.item(7), 1);
                Some("3-08.htm")
            }
            "4-1" => Some("4-010.htm"),
            "4-2" => {
                ctx.give_items(self.item(9), 1);
                ctx.set_cond(18, true);
                Some("4-011.htm")
            }
            "4-3" => {
                ctx.give_items(self.item(9), 1);
                ctx.set_cond(18, true);
                self.auto_chat(ctx, npc, 13, player);
                ctx.set_var("Quest0", "0");
                ctx.cancel_script_timer("Mob_2 has despawned", npc, player);
                self.delete_spawn(ctx, npc);
                return None;
            }
            "5-1" => {
                ctx.set_cond(6, true);
                ctx.take_items(self.item(4), 1);
                Self::cast(ctx, 4546);
                Some("5-02.htm")
            }
            "6-1" => {
                ctx.set_cond(8, true);
                ctx.set_var("spawned", "0");
                ctx.take_items(self.item(5), 1);
                Self::cast(ctx, 4546);
                Some("6-03.htm")
            }
            "7-1" => {
                let spawned = ctx.get_int("spawned");
                if spawned == 1 {
                    Some("7-03.htm")
                } else if spawned == 0 {
                    let d = &self.data;
                    let mob1 = ctx.add_spawn(d.mob[0], d.x[0], d.y[0], d.z[0], -1, false, 0);
                    ctx.set_var("spawned", "1");
                    if let Some(mob1) = mob1 {
                        ctx.start_script_timer("Mob_1 Timer 1", 500, mob1, player, false);
                        ctx.start_script_timer("Mob_1 has despawned", 300_000, mob1, player, false);
                        self.track_spawn(mob1, player);
                    }
                    Some("7-02.htm")
                } else {
                    Some("7-04.htm")
                }
            }
            "7-2" => {
                ctx.set_cond(10, true);
                ctx.take_items(self.item(6), 1);
                Self::cast(ctx, 4546);
                Some("7-06.htm")
            }
            "8-1" => {
                ctx.set_cond(14, true);
                ctx.take_items(self.item(7), 1);
                Self::cast(ctx, 4546);
                Some("8-02.htm")
            }
            "9-1" => {
                ctx.set_cond(17, true);
                ctx.set_var("Quest0", "0");
                ctx.set_var("Tab", "0");
                ctx.take_items(self.item(8), 1);
                Self::cast(ctx, 4546);
                Some("9-03.htm")
            }
            "10-1" => {
                if ctx.get_int("Quest0") == 0 {
                    let d = &self.data;
                    let mob3 = ctx.add_spawn(d.mob[2], d.x[1], d.y[1], d.z[1], -1, false, 0);
                    let mob2 = ctx.add_spawn(d.npc[4], d.x[2], d.y[2], d.z[2], -1, false, 0);
                    if let Some(mob3) = mob3 {
                        self.track_spawn(mob3, player);
                    }
                    if let Some(mob2) = mob2 {
                        self.track_spawn(mob2, player);
                        ctx.set_var("Mob_2", mob2.to_string());
                    }
                    ctx.set_var("Quest0", "1");
                    ctx.set_var("Quest1", "45");
                    if let Some(mob3) = mob3 {
                        ctx.start_script_timer("Mob_3 Timer 1", 500, mob3, player, true);
                        ctx.start_script_timer("Mob_3 has despawned", 59_000, mob3, player, false);
                    }
                    if let Some(mob2) = mob2 {
                        ctx.start_script_timer("Mob_2 Timer 1", 500, mob2, player, false);
                        ctx.start_script_timer("Mob_2 has despawned", 60_000, mob2, player, false);
                    }
                    Some("10-02.htm")
                } else if ctx.get_int("Quest1") == 45 {
                    Some("10-03.htm")
                } else {
                    Some("10-04.htm")
                }
            }
            "10-2" => {
                ctx.set_cond(19, true);
                ctx.take_items(self.item(9), 1);
                Self::cast(ctx, 4546);
                Some("10-06.htm")
            }
            "11-9" => {
                ctx.set_cond(15, false);
                Some("11-03.htm")
            }
            _ => None,
        };
        htmltext.map(str::to_string)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if !ctx.has_qs() {
            return;
        }
        let (npc, player) = (ctx.npc, ctx.player);
        match name {
            "Mob_1 Timer 1" => self.auto_chat(ctx, npc, 0, player),
            "Mob_1 has despawned" => {
                self.auto_chat(ctx, npc, 1, player);
                ctx.set_var("spawned", "0");
                self.delete_spawn(ctx, npc);
            }
            "Archon Hellisha has despawned" => {
                self.auto_chat(ctx, npc, 6, player);
                ctx.set_var("spawned", "0");
                self.delete_spawn(ctx, npc);
            }
            "Mob_3 Timer 1" => {
                // findSpawn(player, World.findObject(st.getInt("Mob_2"))) and
                // World.getFirstVisibleObject(npc, Npc.class, it -> it == mob2).
                let Some(mob2) = self.find_spawn(player, ctx.get_int("Mob_2")) else {
                    return;
                };
                if ctx.is_visible_from(npc, mob2) {
                    ctx.npc_attack(npc, mob2);
                    ctx.npc_attack(mob2, npc);
                    self.auto_chat(ctx, npc, 14, player);
                    ctx.cancel_script_timer("Mob_3 Timer 1", npc, player);
                }
            }
            "Mob_3 has despawned" => {
                self.auto_chat(ctx, npc, 15, player);
                ctx.set_var("Quest0", "2");
                self.delete_spawn(ctx, npc);
            }
            "Mob_2 Timer 1" => {
                self.auto_chat(ctx, npc, 7, player);
                ctx.start_script_timer("Mob_2 Timer 2", 1500, npc, player, false);
                if ctx.get_int("Quest1") == 45 {
                    ctx.set_var("Quest1", "0");
                }
            }
            "Mob_2 Timer 2" => {
                self.auto_chat(ctx, npc, 8, player);
                ctx.start_script_timer("Mob_2 Timer 3", 10_000, npc, player, false);
            }
            "Mob_2 Timer 3" => {
                if ctx.get_int("Quest0") == 0 {
                    ctx.start_script_timer("Mob_2 Timer 3", 13_000, npc, player, false);
                    if ctx.roll_bool() {
                        self.auto_chat(ctx, npc, 9, player);
                    } else {
                        self.auto_chat(ctx, npc, 10, player);
                    }
                }
            }
            "Mob_2 has despawned" => {
                let quest1 = ctx.get_int("Quest1") + 1;
                ctx.set_var("Quest1", quest1.to_string());
                let quest0 = ctx.get_int("Quest0");
                if quest0 == 1 || quest0 == 2 || quest1 > 3 {
                    ctx.set_var("Quest0", "0");
                    // Java's `if (st.getInt("Quest0") == 1)` right after
                    // setting it to 0 never holds: always _text[12].
                    self.auto_chat(ctx, npc, 12, player);
                    self.delete_spawn(ctx, npc);
                } else {
                    ctx.start_script_timer("Mob_2 has despawned", 1000, npc, player, false);
                }
            }
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let Some(owner) = self.find_right_state(ctx, npc) else {
            return;
        };
        let player = ctx.player;
        let cond = {
            let prev = ctx.retarget(owner);
            let c = ctx.cond();
            ctx.retarget(prev);
            c
        };
        // st == st2: the attacker is the owner (findRightState found a state).
        let same = player == owner;
        if ctx.npc_id == self.mob(2) && same && cond == 17 {
            let mut quest0 = ctx.get_int("Quest0") + 1;
            if quest0 == 1 {
                self.auto_chat(ctx, npc, 16, player);
            }
            if quest0 > 15 {
                quest0 = 1;
                self.auto_chat(ctx, npc, 17, player);
                ctx.cancel_script_timer("Mob_3 has despawned", npc, owner);
                ctx.set_var("Tab", "1");
                self.delete_spawn(ctx, npc);
            }
            ctx.set_var("Quest0", quest0.to_string());
        } else if ctx.npc_id == self.mob(1) && cond == 15 && (!same || ctx.is_in_party()) {
            self.auto_chat(ctx, npc, 5, player);
            ctx.cancel_script_timer("Archon Hellisha has despawned", npc, owner);
            let prev = ctx.retarget(owner);
            ctx.set_var("spawned", "0");
            ctx.retarget(prev);
            self.delete_spawn(ctx, npc);
        }
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = "";
        if ctx.has_qs() && ctx.npc_id == self.npc(4) {
            let cond = ctx.cond();
            if cond == 17 {
                let npc = ctx.npc;
                if let Some(owner) = self.find_right_state(ctx, npc) {
                    let tab = ctx.get_int("Tab");
                    let quest0 = ctx.get_int("Quest0");
                    if ctx.player == owner {
                        if tab == 1 {
                            if quest0 == 0 {
                                htmltext = "4-04.htm";
                            } else if quest0 == 1 {
                                htmltext = "4-06.htm";
                            }
                        } else if quest0 == 0 {
                            htmltext = "4-01.htm";
                        } else if quest0 == 1 {
                            htmltext = "4-03.htm";
                        }
                    } else if tab == 1 {
                        if quest0 == 0 {
                            htmltext = "4-05.htm";
                        } else if quest0 == 1 {
                            htmltext = "4-07.htm";
                        }
                    } else if quest0 == 0 {
                        htmltext = "4-02.htm";
                    }
                }
            } else if cond == 18 {
                htmltext = "4-08.htm";
            }
        }
        if htmltext.is_empty() {
            ctx.show_npc_chat_window();
            return None;
        }
        Some(htmltext.to_string())
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        let npc_id = ctx.npc_id;
        let killer = ctx.player;

        if ARCHON_MINIONS.contains(&npc_id) {
            let members = ctx.party_member_oids();
            if !members.is_empty() {
                let range = ctx.world.cfg.character.alt_party_range;
                let mut party_quest_members = Vec::new();
                for m in members {
                    let prev = ctx.retarget(m);
                    let ok = self.find_quest(ctx) && ctx.is_cond(15);
                    ctx.retarget(prev);
                    if ok && ctx.inside_radius_2d(m, killer, range) {
                        party_quest_members.push(m);
                    }
                }
                if !party_quest_members.is_empty() {
                    let pick = ctx.roll(party_quest_members.len() as i32) as usize;
                    let prev = ctx.retarget(party_quest_members[pick]);
                    self.give_halisha_mark(ctx);
                    ctx.retarget(prev);
                }
            } else if self.find_quest(ctx) && ctx.is_cond(15) {
                self.give_halisha_mark(ctx);
            }
            return;
        }

        if ARCHON_HALISHA_NORM.contains(&npc_id) {
            if self.find_quest(ctx) && ctx.is_cond(15) {
                // "This is just a guess....not really sure what it actually
                // says, if anything"
                self.auto_chat(ctx, npc, 4, killer);
                ctx.give_items(self.item(8), 1);
                ctx.take_items(self.item(3), -1);
                ctx.set_cond(16, true);
            }
            return;
        }

        if GUARDIAN_ANGELS.contains(&npc_id) {
            if self.find_quest(ctx) && ctx.is_cond(6) {
                let kills = ctx.get_int("kills");
                if kills < 9 {
                    ctx.set_var("kills", (kills + 1).to_string());
                } else {
                    ctx.give_items(self.item(5), 1);
                    ctx.set_cond(7, true);
                }
            }
            return;
        }

        if ctx.has_qs() && npc_id != self.mob(2) {
            let Some(owner) = self.find_right_state(ctx, npc) else {
                return;
            };
            let cond = ctx.cond();
            let same = killer == owner;
            if npc_id == self.mob(0) && cond == 8 {
                if !ctx.is_in_party() && same {
                    self.auto_chat(ctx, npc, 12, killer);
                    ctx.give_items(self.item(6), 1);
                    ctx.set_cond(9, true);
                }
                ctx.cancel_script_timer("Mob_1 has despawned", npc, owner);
                let prev = ctx.retarget(owner);
                ctx.set_var("spawned", "0");
                ctx.retarget(prev);
                self.delete_spawn(ctx, npc);
            } else if npc_id == self.mob(1) && cond == 15 {
                if !ctx.is_in_party() {
                    if same {
                        self.auto_chat(ctx, npc, 4, killer);
                        ctx.give_items(self.item(8), 1);
                        ctx.take_items(self.item(3), -1);
                        ctx.set_cond(16, true);
                    } else {
                        self.auto_chat(ctx, npc, 5, killer);
                    }
                }
                ctx.cancel_script_timer("Archon Hellisha has despawned", npc, owner);
                let prev = ctx.retarget(owner);
                ctx.set_var("spawned", "0");
                ctx.retarget(prev);
                self.delete_spawn(ctx, npc);
            }
        } else if npc_id == self.mob(0) {
            if let Some(owner) = self.find_right_state(ctx, npc) {
                ctx.cancel_script_timer("Mob_1 has despawned", npc, owner);
                let prev = ctx.retarget(owner);
                ctx.set_var("spawned", "0");
                ctx.retarget(prev);
                self.delete_spawn(ctx, npc);
            }
        } else if npc_id == self.mob(1) {
            if let Some(owner) = self.find_right_state(ctx, npc) {
                ctx.cancel_script_timer("Archon Hellisha has despawned", npc, owner);
                let prev = ctx.retarget(owner);
                ctx.set_var("spawned", "0");
                ctx.retarget(prev);
                self.delete_spawn(ctx, npc);
            }
        } else if npc_id == self.mob(2)
            && let Some(owner) = self.find_right_state(ctx, npc)
        {
            let prev = ctx.retarget(owner);
            ctx.set_cond(18, true);
            ctx.retarget(prev);
            self.auto_chat(ctx, npc, 13, killer);
            let prev = ctx.retarget(owner);
            ctx.set_var("Quest0", "0");
            ctx.retarget(prev);
            ctx.cancel_script_timer("Mob_2 has despawned", npc, killer);
            self.delete_spawn(ctx, npc);
        }
    }

    /// `onSkillSee` on Archon Hellisha: someone other than its owner casting
    /// at the owner or at the archon drives it off. The engine only reports
    /// skills whose targets include the NPC itself (`obj == npc`); a skill
    /// aimed at the owner alone (`obj == questPlayer`) is not seen.
    fn on_skill_see(&self, ctx: &mut QuestCtx, _skill_id: i32) {
        let npc = ctx.npc;
        let Some(owner) = self.spawns().get(&npc).copied() else {
            return;
        };
        if owner == ctx.player || !ctx.player_online(owner) {
            return;
        }
        let Some(owner) = self.find_right_state(ctx, npc) else {
            return;
        };
        let caster = ctx.player;
        self.auto_chat(ctx, npc, 5, caster);
        ctx.cancel_script_timer("Archon Hellisha has despawned", npc, owner);
        let prev = ctx.retarget(owner);
        ctx.set_var("spawned", "0");
        ctx.retarget(prev);
        self.delete_spawn(ctx, npc);
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        let npc_id = ctx.npc_id;
        let n = |i: usize| self.npc(i);
        if npc_id == n(0) && ctx.is_completed() {
            htmltext = ctx.already_completed_html();
        } else if ctx.player_class_id() == self.prev_class() {
            let page: Option<&str> = match ctx.cond() {
                0 => (npc_id == n(0)).then_some("0-01.htm"),
                1 => {
                    if npc_id == n(0) {
                        Some("0-04.htm")
                    } else if npc_id == n(2) {
                        Some("2-01.htm")
                    } else {
                        None
                    }
                }
                2 => {
                    if npc_id == n(2) {
                        Some("2-02.htm")
                    } else if npc_id == n(1) {
                        Some("1-01.htm")
                    } else {
                        None
                    }
                }
                3 => {
                    if npc_id == n(1) && ctx.has_quest_items(&[self.item(0)]) {
                        if self.item(11) == 0 || ctx.has_quest_items(&[self.item(11)]) {
                            Some("1-03.htm")
                        } else {
                            Some("1-02.htm")
                        }
                    } else {
                        None
                    }
                }
                4 => {
                    if npc_id == n(1) {
                        Some("1-04.htm")
                    } else if npc_id == n(2) {
                        Some("2-03.htm")
                    } else {
                        None
                    }
                }
                5 => {
                    if npc_id == n(2) {
                        Some("2-04.htm")
                    } else if npc_id == n(5) {
                        Some("5-01.htm")
                    } else {
                        None
                    }
                }
                6 => {
                    if npc_id == n(5) {
                        Some("5-03.htm")
                    } else if npc_id == n(6) {
                        Some("6-01.htm")
                    } else {
                        None
                    }
                }
                7 => (npc_id == n(6)).then_some("6-02.htm"),
                8 => {
                    if npc_id == n(6) {
                        Some("6-04.htm")
                    } else if npc_id == n(7) {
                        Some("7-01.htm")
                    } else {
                        None
                    }
                }
                9 => (npc_id == n(7)).then_some("7-05.htm"),
                10 => {
                    if npc_id == n(7) {
                        Some("7-07.htm")
                    } else if npc_id == n(3) {
                        Some("3-01.htm")
                    } else {
                        None
                    }
                }
                11 | 12 => {
                    if npc_id == n(3) {
                        if ctx.has_quest_items(&[self.item(2)]) {
                            Some("3-05.htm")
                        } else {
                            Some("3-04.htm")
                        }
                    } else {
                        None
                    }
                }
                13 => {
                    if npc_id == n(3) {
                        Some("3-06.htm")
                    } else if npc_id == n(8) {
                        Some("8-01.htm")
                    } else {
                        None
                    }
                }
                14 => {
                    if npc_id == n(8) {
                        Some("8-03.htm")
                    } else if npc_id == n(11) {
                        Some("11-01.htm")
                    } else {
                        None
                    }
                }
                15 => {
                    if npc_id == n(11) {
                        Some("11-02.htm")
                    } else if npc_id == n(9) {
                        Some("9-01.htm")
                    } else {
                        None
                    }
                }
                16 => (npc_id == n(9)).then_some("9-02.htm"),
                17 => {
                    if npc_id == n(9) {
                        Some("9-04.htm")
                    } else if npc_id == n(10) {
                        Some("10-01.htm")
                    } else {
                        None
                    }
                }
                18 => (npc_id == n(10)).then_some("10-05.htm"),
                19 => {
                    if npc_id == n(10) {
                        Some("10-07.htm")
                    } else if npc_id == n(0) {
                        Some("0-06.htm")
                    } else {
                        None
                    }
                }
                20 => {
                    if npc_id == n(0) {
                        if ctx.player_level() >= 76 {
                            ctx.exit_quest(false, false);
                            self.reward_and_transfer(ctx);
                            Some("0-09.htm")
                        } else {
                            Some("0-010.htm")
                        }
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if let Some(page) = page {
                htmltext = page.to_string();
            }
        }
        Some(htmltext)
    }
}
