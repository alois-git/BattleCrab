//! The third class sagas (Q070 to Q100). The 31 quests are the same but for
//! their NPCs, items and places, which are the [`SagaData`] of the
//! `q000NN_saga_*.rs` files.
//!
//! The rules follow aCis `ThirdClassQuest`. The state of a fight is kept on its
//! NPCs, never in the quest variables of the player: it is gone as soon as they
//! are, whatever happened to the player or to the server.

use std::sync::Arc;

use super::{
    q00070_saga_of_the_phoenix_knight,
    q00071_saga_of_evas_templar,
    q00072_saga_of_the_sword_muse,
    q00073_saga_of_the_duelist,
    q00074_saga_of_the_dreadnought,
    q00075_saga_of_the_titan,
    q00076_saga_of_the_grand_khavatari,
    q00077_saga_of_the_dominator,
    q00078_saga_of_the_doomcryer,
    q00079_saga_of_the_adventurer,
    q00080_saga_of_the_wind_rider,
    q00081_saga_of_the_ghost_hunter,
    q00082_saga_of_the_sagittarius,
    q00083_saga_of_the_moonlight_sentinel,
    q00084_saga_of_the_ghost_sentinel,
    q00085_saga_of_the_cardinal,
    q00086_saga_of_the_hierophant,
    q00087_saga_of_evas_saint,
    q00088_saga_of_the_archmage,
    q00089_saga_of_the_mystic_muse,
    q00090_saga_of_the_storm_screamer,
    q00091_saga_of_the_arcana_lord,
    q00092_saga_of_the_elemental_master,
    q00093_saga_of_the_spectral_master,
    q00094_saga_of_the_soultaker,
    q00095_saga_of_the_hell_knight,
    q00096_saga_of_the_spectral_dancer,
    q00097_saga_of_the_shillien_templar,
    q00098_saga_of_the_shillien_saint,
    q00099_saga_of_the_fortune_seeker,
    q00100_saga_of_the_maestro,
};
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::npc::Npc;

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
    /// The duelist of the 3rd tablet, the archon, the attacker of the last fight.
    pub mob: [i32; 3],
    /// The Guardian of Forbidden Knowledge that carries the second amulet.
    pub guardian: i32,
    /// `_classId[0]` (every CT_0 saga has one; `_classId[1]` is only read for
    /// class 0x81, which does not exist in this chronicle).
    pub class_id: i32,
    /// The second class the saga is for.
    pub prev_class: i32,
    /// Where the duelist, the attacker and the defender appear.
    pub x: [i32; 3],
    pub y: [i32; 3],
    pub z: [i32; 3],
    /// What the NPCs say, by [`line`]. `PLAYERNAME` is replaced by the player's name.
    pub text: [&'static str; 18],
}

/// Places in [`SagaData::text`].
mod line {
    pub const DUELIST_ARRIVES: usize = 0;
    pub const DUELIST_LEAVES: usize = 1;
    pub const DUELIST_DIES: usize = 2;
    pub const ARCHON_ARRIVES: usize = 3;
    pub const ARCHON_DIES: usize = 4;
    pub const ARCHON_KILLED_BY_ANOTHER: usize = 5;
    pub const ARCHON_LEAVES: usize = 6;
    pub const DEFENDER_ARRIVES: usize = 7;
    pub const DEFENDER_ASKS_FOR_HELP: usize = 8;
    pub const DEFENDER_WAITS: [usize; 2] = [9, 10];
    pub const DEFENDER_LEAVES_AFTER_WIN: usize = 11;
    pub const DEFENDER_LEAVES_AFTER_LOSS: usize = 12;
    pub const DEFENDER_SAYS_GOODBYE: usize = 13;
    pub const ATTACKER_ARRIVES: usize = 14;
    pub const ATTACKER_LEAVES: usize = 15;
    pub const ATTACKER_IS_HIT: usize = 16;
    pub const ATTACKER_IS_BEATEN: usize = 17;
}

mod timer {
    pub const DUELIST_ARRIVES: &str = "duelist arrives";
    pub const DUELIST_LEAVES: &str = "duelist leaves";
    pub const ARCHON_LEAVES: &str = "archon leaves";
    pub const ATTACKER_ARRIVES: &str = "attacker arrives";
    pub const ATTACKER_LEAVES: &str = "attacker leaves";
    pub const DEFENDER_ARRIVES: &str = "defender arrives";
    pub const DEFENDER_ASKS_FOR_HELP: &str = "defender asks for help";
    pub const DEFENDER_WAITS: &str = "defender waits";
    pub const DEFENDER_LEAVES: &str = "defender leaves";
}

const FOUR_SEPULCHERS_ARCHONS: std::ops::RangeInclusive<i32> = 18212..=18219;
const SHRINE_OF_LOYALTY_MONSTERS: [i32; 6] = [21646, 21647, 21648, 21649, 21650, 21651];

const GUARDIANS_TO_KILL: i32 = 10;
const MARKS_TO_CALL_ARCHON: i64 = 700;
const MARKS_PAID_PER_ARCHON: i64 = 20;
const HITS_TO_BEAT_ATTACKER: i32 = 16;

const GREETING_DELAY_MS: u64 = 500;
const DUEL_MS: u64 = 300_000;
const ARCHON_LIFE_MS: u64 = 600_000;
const ATTACKER_LIFE_MS: u64 = 59_000;
const DEFENDER_LIFE_MS: u64 = 60_000;

/// Quest variable of the player.
const HITS_ON_ATTACKER: &str = "attacks";

/// Variable of a tablet: the object id of the duelist or defender it called.
const CALLED_FIGHTER: &str = "saga_called_fighter";
/// Variable of the attacker and of the defender: the object id of the other.
const OPPONENT: &str = "saga_opponent";

/// The player for whom an NPC of a fight was called.
fn owner_of(ctx: &QuestCtx, npc_oid: i32) -> i32 {
    ctx.world
        .objects
        .get_component::<Npc>(&npc_oid)
        .map_or(0, |npc| npc.script_value)
}

/// The NPC whose object id is stored on the in-context NPC, while it is alive.
fn living_npc_in_var(ctx: &QuestCtx, var: &str) -> Option<i32> {
    let npc_oid = ctx.npc_var_int(var);
    (npc_oid != 0 && !ctx.is_oid_dead(npc_oid)).then_some(npc_oid)
}

fn set_opponent(ctx: &mut QuestCtx, npc_oid: i32, opponent: i32) {
    if let Some(npc) = ctx.world.objects.get_component_mut::<Npc>(&npc_oid) {
        npc.vars.insert(OPPONENT.to_string(), opponent);
    }
}

/// The 31 sagas and the script that hands out their Halisha marks.
pub fn scripts() -> Vec<Arc<dyn QuestScript>> {
    let sagas: Vec<Arc<SagaQuest>> = [
        q00070_saga_of_the_phoenix_knight::saga(),
        q00071_saga_of_evas_templar::saga(),
        q00072_saga_of_the_sword_muse::saga(),
        q00073_saga_of_the_duelist::saga(),
        q00074_saga_of_the_dreadnought::saga(),
        q00075_saga_of_the_titan::saga(),
        q00076_saga_of_the_grand_khavatari::saga(),
        q00077_saga_of_the_dominator::saga(),
        q00078_saga_of_the_doomcryer::saga(),
        q00079_saga_of_the_adventurer::saga(),
        q00080_saga_of_the_wind_rider::saga(),
        q00081_saga_of_the_ghost_hunter::saga(),
        q00082_saga_of_the_sagittarius::saga(),
        q00083_saga_of_the_moonlight_sentinel::saga(),
        q00084_saga_of_the_ghost_sentinel::saga(),
        q00085_saga_of_the_cardinal::saga(),
        q00086_saga_of_the_hierophant::saga(),
        q00087_saga_of_evas_saint::saga(),
        q00088_saga_of_the_archmage::saga(),
        q00089_saga_of_the_mystic_muse::saga(),
        q00090_saga_of_the_storm_screamer::saga(),
        q00091_saga_of_the_arcana_lord::saga(),
        q00092_saga_of_the_elemental_master::saga(),
        q00093_saga_of_the_spectral_master::saga(),
        q00094_saga_of_the_soultaker::saga(),
        q00095_saga_of_the_hell_knight::saga(),
        q00096_saga_of_the_spectral_dancer::saga(),
        q00097_saga_of_the_shillien_templar::saga(),
        q00098_saga_of_the_shillien_saint::saga(),
        q00099_saga_of_the_fortune_seeker::saga(),
        q00100_saga_of_the_maestro::saga(),
    ]
    .into_iter()
    .map(|data| Arc::new(SagaQuest::new(data)))
    .collect();
    let mut scripts: Vec<Arc<dyn QuestScript>> = Vec::new();
    for saga in &sagas {
        scripts.push(saga.clone());
    }
    scripts.push(Arc::new(HalishaMarks { sagas }));
    scripts
}

pub struct SagaQuest {
    data: SagaData,
    kill_ids: Vec<i32>,
    quest_items: Vec<i32>,
}

impl SagaQuest {
    pub fn new(data: SagaData) -> Self {
        let mut kill_ids = vec![data.guardian, data.mob[0], data.mob[1]];
        kill_ids.extend(FOUR_SEPULCHERS_ARCHONS);
        // The Ice Crystal and the Divine Stone of Wisdom stay with the player
        // when the quest ends.
        let quest_items = data
            .items
            .iter()
            .enumerate()
            .filter(|&(i, &id)| i != 0 && i != 2 && id != 0)
            .map(|(_, &id)| id)
            .collect();
        Self {
            data,
            kill_ids,
            quest_items,
        }
    }

    fn npc(&self, i: usize) -> i32 {
        self.data.npc[i]
    }

    fn item(&self, i: usize) -> i32 {
        self.data.items[i]
    }

    fn duelist(&self) -> i32 {
        self.data.mob[0]
    }

    fn archon(&self) -> i32 {
        self.data.mob[1]
    }

    fn attacker(&self) -> i32 {
        self.data.mob[2]
    }

    fn defender(&self) -> i32 {
        self.data.npc[4]
    }

    /// The NPC says `line` to the player for whom it was called.
    fn say(&self, ctx: &QuestCtx, npc_oid: i32, line: usize) {
        let owner = owner_of(ctx, npc_oid);
        let name = crate::game_loop::helpers::player_name_or_empty(ctx.world, owner);
        ctx.broadcast_npc_text(npc_oid, &self.data.text[line].replace("PLAYERNAME", &name));
    }

    /// Whether the in-context player has the saga's second class, is at step
    /// `cond` and stands close enough to the in-context NPC to get credit.
    fn is_at_step(&self, ctx: &QuestCtx, cond: i32) -> bool {
        ctx.is_cond(cond)
            && ctx.player_class_id() == self.data.prev_class
            && ctx.within_party_range_of_npc(ctx.player)
    }

    fn cast(ctx: &QuestCtx, skill_id: i32) {
        ctx.cast_visual(skill_id, 1);
    }

    /// The reward + class change shared by the `0-2` event and cond 20.
    fn reward_and_transfer(&self, ctx: &mut QuestCtx) {
        ctx.add_exp_and_sp(2_299_404, 0);
        ctx.give_adena(5_000_000, true);
        ctx.give_items(6622, 1);
        ctx.set_class_id(self.data.class_id);
        Self::cast(ctx, 4339);
    }

    /// The duelist or defender of the fight that keeps the in-context tablet
    /// busy, whichever player and saga it is for.
    fn fighter_called_by_tablet(&self, ctx: &QuestCtx) -> Option<i32> {
        living_npc_in_var(ctx, CALLED_FIGHTER)
    }

    /// Calls the NPC of `SagaData` place `place` for the in-context player.
    fn call_fighter(&self, ctx: &mut QuestCtx, npc_id: i32, place: usize) -> Option<i32> {
        let d = &self.data;
        let fighter = ctx.add_spawn(npc_id, d.x[place], d.y[place], d.z[place], -1, false, 0)?;
        ctx.set_script_value_of(fighter, ctx.player);
        Some(fighter)
    }

    fn start_first_duel(&self, ctx: &mut QuestCtx) {
        let Some(duelist) = self.call_fighter(ctx, self.duelist(), 0) else {
            return;
        };
        ctx.set_npc_var_int(CALLED_FIGHTER, duelist);
        ctx.start_script_timer(timer::DUELIST_ARRIVES, GREETING_DELAY_MS, duelist, 0, false);
        ctx.start_script_timer(timer::DUELIST_LEAVES, DUEL_MS, duelist, 0, false);
    }

    fn start_last_fight(&self, ctx: &mut QuestCtx) {
        ctx.unset(HITS_ON_ATTACKER);
        let Some(defender) = self.call_fighter(ctx, self.defender(), 2) else {
            return;
        };
        ctx.set_npc_var_int(CALLED_FIGHTER, defender);
        ctx.start_script_timer(timer::DEFENDER_ARRIVES, GREETING_DELAY_MS, defender, 0, false);
        ctx.start_script_timer(timer::DEFENDER_LEAVES, DEFENDER_LIFE_MS, defender, 0, false);
        let Some(attacker) = self.call_fighter(ctx, self.attacker(), 1) else {
            return;
        };
        set_opponent(ctx, defender, attacker);
        set_opponent(ctx, attacker, defender);
        ctx.start_script_timer(timer::ATTACKER_ARRIVES, GREETING_DELAY_MS, attacker, 0, false);
        ctx.start_script_timer(timer::ATTACKER_LEAVES, ATTACKER_LIFE_MS, attacker, 0, false);
    }

    fn finish_last_fight(&self, ctx: &mut QuestCtx) {
        ctx.unset(HITS_ON_ATTACKER);
        ctx.give_items(self.item(9), 1);
        ctx.set_cond(18, true);
    }

    fn has_beaten_attacker(ctx: &QuestCtx) -> bool {
        ctx.get_int(HITS_ON_ATTACKER) >= HITS_TO_BEAT_ATTACKER
    }

    /// The step that both the saga's own archon and those of the Four
    /// Sepulchers complete.
    fn give_fifth_amulet(&self, ctx: &mut QuestCtx) {
        ctx.give_items(self.item(8), 1);
        ctx.take_items(self.item(3), -1);
        ctx.set_cond(16, true);
    }

    /// One mark for the in-context player, or the archon when he has enough.
    /// The in-context NPC is the dead monster.
    fn give_halisha_mark(&self, ctx: &mut QuestCtx) {
        if ctx.quest_items_count(self.item(3)) < MARKS_TO_CALL_ARCHON {
            ctx.give_items(self.item(3), 1);
            return;
        }
        ctx.take_items(self.item(3), MARKS_PAID_PER_ARCHON);
        let player = ctx.player;
        let Some(archon) = ctx.add_spawn_at_object(self.archon(), ctx.npc, false, 0) else {
            return;
        };
        ctx.set_script_value_of(archon, player);
        ctx.start_script_timer(timer::ARCHON_LEAVES, ARCHON_LIFE_MS, archon, 0, false);
        ctx.npc_attack(archon, player);
        self.say(ctx, archon, line::ARCHON_ARRIVES);
    }

    fn on_guardian_killed(&self, ctx: &mut QuestCtx) {
        if !self.is_at_step(ctx, 6) {
            return;
        }
        let kills = ctx.get_int("kills") + 1;
        if kills < GUARDIANS_TO_KILL {
            ctx.set_int("kills", kills);
        } else {
            ctx.unset("kills");
            ctx.give_items(self.item(5), 1);
            ctx.set_cond(7, true);
        }
    }

    fn on_duelist_killed(&self, ctx: &mut QuestCtx) {
        if owner_of(ctx, ctx.npc) == ctx.player && self.is_at_step(ctx, 8) {
            ctx.give_items(self.item(6), 1);
            ctx.set_cond(9, true);
            self.say(ctx, ctx.npc, line::DUELIST_DIES);
        }
    }

    fn on_archon_killed(&self, ctx: &mut QuestCtx) {
        if owner_of(ctx, ctx.npc) != ctx.player {
            self.say(ctx, ctx.npc, line::ARCHON_KILLED_BY_ANOTHER);
        } else if self.is_at_step(ctx, 15) {
            self.give_fifth_amulet(ctx);
            self.say(ctx, ctx.npc, line::ARCHON_DIES);
        }
    }

    fn on_four_sepulchers_archon_killed(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        for member in ctx.party_or_self() {
            ctx.retarget(member);
            if self.is_at_step(ctx, 15) {
                self.give_fifth_amulet(ctx);
            }
        }
        ctx.retarget(killer);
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
        std::slice::from_ref(&self.data.mob[2])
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
                self.finish_last_fight(ctx);
                Some("4-011.htm")
            }
            "4-3" => {
                self.finish_last_fight(ctx);
                self.say(ctx, npc, line::DEFENDER_SAYS_GOODBYE);
                ctx.delete_npc_oid(npc);
                None
            }
            "5-1" => {
                ctx.set_cond(6, true);
                ctx.take_items(self.item(4), 1);
                Self::cast(ctx, 4546);
                Some("5-02.htm")
            }
            "6-1" => {
                ctx.set_cond(8, true);
                ctx.take_items(self.item(5), 1);
                Self::cast(ctx, 4546);
                Some("6-03.htm")
            }
            "7-1" => match self.fighter_called_by_tablet(ctx) {
                Some(fighter) if owner_of(ctx, fighter) == player => Some("7-03.htm"),
                Some(_) => Some("7-04.htm"),
                None => {
                    self.start_first_duel(ctx);
                    Some("7-02.htm")
                }
            },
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
                ctx.unset(HITS_ON_ATTACKER);
                ctx.take_items(self.item(8), 1);
                Self::cast(ctx, 4546);
                Some("9-03.htm")
            }
            "10-1" => match self.fighter_called_by_tablet(ctx) {
                Some(defender) if owner_of(ctx, defender) == player => Some("10-03.htm"),
                Some(_) => Some("10-04.htm"),
                None => {
                    self.start_last_fight(ctx);
                    Some("10-02.htm")
                }
            },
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

    /// Every timer belongs to an NPC alone, so that it also fires when the player
    /// is offline.
    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let npc = ctx.npc;
        if ctx.is_oid_dead(npc) {
            return;
        }
        ctx.retarget(owner_of(ctx, npc));
        match name {
            timer::DUELIST_ARRIVES => self.say(ctx, npc, line::DUELIST_ARRIVES),
            timer::DUELIST_LEAVES => {
                self.say(ctx, npc, line::DUELIST_LEAVES);
                ctx.delete_npc_oid(npc);
            }
            timer::ARCHON_LEAVES => {
                self.say(ctx, npc, line::ARCHON_LEAVES);
                ctx.delete_npc_oid(npc);
            }
            timer::ATTACKER_ARRIVES => {
                if let Some(defender) = living_npc_in_var(ctx, OPPONENT) {
                    ctx.npc_attack(npc, defender);
                    ctx.npc_attack(defender, npc);
                }
                self.say(ctx, npc, line::ATTACKER_ARRIVES);
            }
            timer::ATTACKER_LEAVES => {
                self.say(ctx, npc, line::ATTACKER_LEAVES);
                ctx.delete_npc_oid(npc);
            }
            timer::DEFENDER_ARRIVES => {
                self.say(ctx, npc, line::DEFENDER_ARRIVES);
                ctx.start_script_timer(timer::DEFENDER_ASKS_FOR_HELP, 1500, npc, 0, false);
            }
            timer::DEFENDER_ASKS_FOR_HELP => {
                self.say(ctx, npc, line::DEFENDER_ASKS_FOR_HELP);
                ctx.start_script_timer(timer::DEFENDER_WAITS, 10_000, npc, 0, false);
            }
            timer::DEFENDER_WAITS => {
                if ctx.is_cond(17) && living_npc_in_var(ctx, OPPONENT).is_some() {
                    let words = line::DEFENDER_WAITS[ctx.roll(2) as usize];
                    self.say(ctx, npc, words);
                    ctx.start_script_timer(timer::DEFENDER_WAITS, 13_000, npc, 0, false);
                }
            }
            timer::DEFENDER_LEAVES => {
                if ctx.is_cond(17) && Self::has_beaten_attacker(ctx) {
                    self.say(ctx, npc, line::DEFENDER_LEAVES_AFTER_WIN);
                } else if !ctx.is_cond(18) {
                    self.say(ctx, npc, line::DEFENDER_LEAVES_AFTER_LOSS);
                }
                ctx.delete_npc_oid(npc);
            }
            _ => {}
        }
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let attacker = ctx.npc;
        if owner_of(ctx, attacker) != ctx.player || !self.is_at_step(ctx, 17) {
            return;
        }
        let hits = ctx.get_int(HITS_ON_ATTACKER) + 1;
        ctx.set_int(HITS_ON_ATTACKER, hits);
        if hits == 1 {
            self.say(ctx, attacker, line::ATTACKER_IS_HIT);
        } else if hits >= HITS_TO_BEAT_ATTACKER {
            self.say(ctx, attacker, line::ATTACKER_IS_BEATEN);
            ctx.delete_npc_oid(attacker);
        }
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let is_fighting = living_npc_in_var(ctx, OPPONENT).is_some();
        let is_owner = owner_of(ctx, ctx.npc) == ctx.player;
        let has_won = Self::has_beaten_attacker(ctx);
        let page = match ctx.cond() {
            17 => match (is_fighting, has_won, is_owner) {
                (true, false, true) => "4-01.htm",
                (true, false, false) => "4-02.htm",
                (true, true, true) => "4-04.htm",
                (true, true, false) => "4-05.htm",
                (false, false, _) => "4-03.htm",
                (false, true, true) => "4-06.htm",
                (false, true, false) => "4-07.htm",
            },
            18 if is_fighting => "4-08.htm",
            18 => "4-09.htm",
            _ => {
                ctx.show_npc_chat_window();
                return None;
            }
        };
        Some(page.to_string())
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_id = ctx.npc_id;
        if npc_id == self.data.guardian {
            self.on_guardian_killed(ctx);
        } else if npc_id == self.duelist() {
            self.on_duelist_killed(ctx);
        } else if npc_id == self.archon() {
            self.on_archon_killed(ctx);
        } else {
            self.on_four_sepulchers_archon_killed(ctx);
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        let npc_id = ctx.npc_id;
        let n = |i: usize| self.npc(i);
        if npc_id == n(0) && ctx.is_completed() {
            htmltext = ctx.already_completed_html();
        } else if ctx.player_class_id() == self.data.prev_class {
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
                    if npc_id == n(1) {
                        let has_all = ctx.has_quest_items(&[self.item(0)])
                            && (self.item(11) == 0 || ctx.has_quest_items(&[self.item(11)]));
                        Some(if has_all { "1-03.htm" } else { "1-02.htm" })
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

/// The monsters of the Shrine of Loyalty give one Halisha mark per kill for the
/// whole party, whatever sagas its members are on. The sagas share this script
/// because each of them would give a mark of its own.
pub struct HalishaMarks {
    sagas: Vec<Arc<SagaQuest>>,
}

impl HalishaMarks {
    /// The saga of the in-context player's class, when he collects marks for it.
    fn saga_collecting_marks(&self, ctx: &QuestCtx) -> Option<Arc<SagaQuest>> {
        let class_id = ctx.player_class_id();
        let saga = self.sagas.iter().find(|saga| saga.data.prev_class == class_id)?;
        let can_get_mark =
            ctx.other_quest_cond(saga.name()) == 15 && ctx.within_party_range_of_npc(ctx.player);
        can_get_mark.then(|| saga.clone())
    }
}

impl QuestScript for HalishaMarks {
    fn id(&self) -> i32 {
        -1
    }

    fn name(&self) -> &'static str {
        "HalishaMarks"
    }

    fn html_dir(&self) -> &'static str {
        ""
    }

    fn start_npcs(&self) -> &[i32] {
        &[]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[]
    }

    fn kill_npcs(&self) -> &[i32] {
        &SHRINE_OF_LOYALTY_MONSTERS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        let mut collectors = Vec::new();
        for member in ctx.party_or_self() {
            ctx.retarget(member);
            if let Some(saga) = self.saga_collecting_marks(ctx) {
                collectors.push((member, saga));
            }
        }
        ctx.retarget(killer);
        if collectors.is_empty() {
            return;
        }
        let picked = ctx.roll(collectors.len() as i32) as usize;
        let (member, saga) = collectors.swap_remove(picked);
        let dead_monster = ctx.npc;
        if let Some(mut saga_ctx) = QuestCtx::for_player(ctx.world, member, saga.name()) {
            saga_ctx.npc = dead_monster;
            saga.give_halisha_mark(&mut saga_ctx);
        }
    }
}
