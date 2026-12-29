//! [`QuestCtx`] itself: construction, the `QuestState` reads and writes
//! (cond/var/state, start/exit), and the send primitives that respect the
//! simulated-probe rule.

use super::QuestScript;
use super::no_quest_html;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::npc::npc_id_of;
use crate::model::components::social::Quests;
use crate::model::quest;
use crate::model::quest::COND_VAR;
use crate::model::quest::FLAGS_VAR;
use crate::model::quest::QuestState;
use crate::model::quest::state;
use crate::network::enter_world as ew;
use crate::network::server_packets;
use crate::network::server_packets::quest_sounds;
use crate::world::World;
use std::sync::Arc;
/// What a script callback works with: the world, and the player and NPC that the event is
/// about.
pub struct QuestCtx<'w> {
    pub world: &'w mut World,
    pub client_id: u32,
    /// The player's object id (== char id).
    pub player: i32,
    /// Involved NPC's object id, 0 when there is none (some timers).
    pub npc: i32,
    /// Involved NPC's template id, 0 when there is none.
    pub npc_id: i32,
    pub(super) script: Arc<dyn QuestScript>,
    /// In `on_attack`: the skill that hit, `None` for a normal attack. `None` in every
    /// other callback.
    pub(super) attack_skill_id: Option<i32>,
    /// In `on_attack`: whether the player's summon or pet made the attack.
    pub(super) attack_is_summon: bool,
    /// In `on_attack`: the damage of the hit, which the NPC's HP already lacks. 0 in every
    /// other callback.
    pub(super) attack_damage: f64,
    /// In `on_skill_see`: whether the NPC was one of the skill's targets.
    pub(super) skill_see_targeted: bool,
    /// The callback only runs to find out what it would answer, so nothing it does may have
    /// an effect. See [`QuestCtx::new_simulated`].
    pub(super) simulated: bool,
}

/// Gives a quest's XP and SP with the premium and server rates, and the PC café points for
/// the XP.
///
/// It is a free function so that tests can reach it without a script. Quests call
/// [`QuestCtx::add_exp_and_sp`].
pub(crate) fn add_quest_exp_and_sp(world: &mut World, player: i32, exp: i64, sp: i64) {
    // The premium rates come before the server rates. The order matters for the rounding.
    let (mut exp, mut sp) = (exp as f64, sp as f64);
    if world.cfg.premium.enabled
        && crate::game_loop::admin::premium::has_premium_status(world, player)
    {
        exp *= world.cfg.premium.rate_quest_xp;
        sp *= world.cfg.premium.rate_quest_sp;
    }
    let exp = (exp * world.cfg.rates.rate_quest_reward_xp) as i64;
    let sp = (sp * world.cfg.rates.rate_quest_reward_sp) as i64;
    crate::game_loop::death::add_exp_and_sp(world, player, exp as f64, sp as f64);
    crate::game_loop::character::pc_cafe::give_point(world, player, exp as f64);
}

impl<'w> QuestCtx<'w> {
    /// For an event that is not tied to an NPC. `None` when the player is offline.
    pub(crate) fn for_player(world: &'w mut World, player: i32, quest: &str) -> Option<Self> {
        let client_id = crate::game_loop::helpers::client_for_player(world, player)?;
        let script = world.quests.by_name(quest)?;
        Some(Self::new(world, client_id, player, 0, script))
    }

    /// For what a script does on its own, without a player. `npc` may be 0.
    pub(crate) fn for_npc(world: &'w mut World, npc: i32, quest: &str) -> Option<Self> {
        let script = world.quests.by_name(quest)?;
        Some(Self::new(world, 0, 0, npc, script))
    }

    pub(super) fn new(
        world: &'w mut World,
        client_id: u32,
        player: i32,
        npc: i32,
        script: Arc<dyn QuestScript>,
    ) -> Self {
        let npc_id = npc_id_of(world, npc).unwrap_or(0);
        Self {
            world,
            client_id,
            player,
            npc,
            npc_id,
            script,
            attack_skill_id: None,
            attack_is_summon: false,
            attack_damage: 0.0,
            skill_see_targeted: false,
            simulated: false,
        }
    }

    /// A live context for tests that call quest helpers directly.
    #[cfg(test)]
    pub(crate) fn new_for_test(
        world: &'w mut World,
        client_id: u32,
        player: i32,
        npc: i32,
        script: Arc<dyn QuestScript>,
    ) -> Self {
        Self::new(world, client_id, player, npc, script)
    }

    /// A context in which nothing has an effect: no quest changes, items, XP, packets,
    /// spawns or teleports. It is used to find out which page a script would answer with.
    ///
    /// Without this, just opening a quest window could take items from the player.
    pub(super) fn new_simulated(
        world: &'w mut World,
        client_id: u32,
        player: i32,
        npc: i32,
        script: Arc<dyn QuestScript>,
    ) -> Self {
        Self {
            simulated: true,
            ..Self::new(world, client_id, player, npc, script)
        }
    }

    /// The skill that hit, `None` for a normal attack. Only set inside
    /// [`QuestScript::on_attack`].
    pub fn attack_skill_id(&self) -> Option<i32> {
        self.attack_skill_id
    }

    /// Whether the player's summon or pet made the attack. Only set inside
    /// [`QuestScript::on_attack`].
    pub fn attack_is_summon(&self) -> bool {
        self.attack_is_summon
    }

    /// Whether the NPC is one of the skill's targets. Only set inside
    /// [`QuestScript::on_skill_see`].
    pub fn skill_see_targeted(&self) -> bool {
        self.skill_see_targeted
    }

    /// The damage of the hit. Add it to the NPC's HP to get the HP before the hit.
    pub fn attack_damage(&self) -> f64 {
        self.attack_damage
    }

    pub fn quest_id(&self) -> i32 {
        self.script.id()
    }

    pub fn quest_name(&self) -> &'static str {
        self.script.name()
    }

    // Quest state

    pub(super) fn qs(&self) -> Option<&QuestState> {
        self.world
            .objects
            .get_component::<Quests>(&self.player)?
            .0
            .get(self.script.name())
    }

    /// The state of the quest. A player who does not have the quest yet counts as CREATED.
    /// The first change creates the quest state.
    pub fn state(&self) -> u8 {
        self.qs().map(|qs| qs.state).unwrap_or(state::CREATED)
    }

    pub fn is_created(&self) -> bool {
        self.state() == state::CREATED
    }

    pub fn is_started(&self) -> bool {
        self.state() == state::STARTED
    }

    pub fn is_completed(&self) -> bool {
        self.state() == state::COMPLETED
    }

    /// The quest's condition, 0 unless the quest is started.
    pub fn cond(&self) -> i32 {
        self.qs().map(|qs| qs.cond()).unwrap_or(0)
    }

    /// The condition of another quest of this player, 0 if it was not started. The Formal
    /// Wear quests 33 to 36 need condition 6 or 7 of `Q037_MakeFormalWear`.
    pub fn other_quest_cond(&self, quest_name: &str) -> i32 {
        self.world
            .objects
            .get_component::<Quests>(&self.player)
            .and_then(|q| q.0.get(quest_name))
            .map(|qs| qs.cond())
            .unwrap_or(0)
    }

    /// Whether a *different* quest is COMPLETED for this player. Q641 (Attack
    /// Sailren) only opens once `Q00126_TheNameOfEvil2` is finished.
    pub fn other_quest_completed(&self, quest_name: &str) -> bool {
        self.world
            .objects
            .get_component::<Quests>(&self.player)
            .and_then(|q| q.0.get(quest_name))
            .is_some_and(|qs| qs.state == state::COMPLETED)
    }

    pub fn is_cond(&self, cond: i32) -> bool {
        self.cond() == cond
    }

    /// True also for an empty value.
    pub fn is_set(&self, var: &str) -> bool {
        self.qs().is_some_and(|qs| qs.vars.contains_key(var))
    }

    pub fn set_int(&mut self, var: &str, value: i32) {
        self.set_var(var, value.to_string());
    }

    pub fn get_var(&self, var: &str) -> Option<String> {
        self.qs()?.vars.get(var).cloned()
    }

    /// Whether the player has a state for this quest. Scripts use it to refuse events of
    /// quests the player has never talked about.
    pub fn has_qs(&self) -> bool {
        self.qs().is_some()
    }

    /// Creates the quest state if the player has none. Nothing is saved until a variable is
    /// set.
    pub fn ensure_qs(&mut self) {
        self.with_qs_mut(|_| ());
    }

    /// The general page that says that the NPC has no quest for the player.
    pub fn no_quest_html(&self) -> String {
        no_quest_html(self.world, self.player)
    }

    pub fn get_int(&self, var: &str) -> i32 {
        self.qs().map(|qs| qs.get_int(var)).unwrap_or(0)
    }

    fn with_qs_mut<R>(&mut self, f: impl FnOnce(&mut QuestState) -> R) -> R {
        // Changes a copy, so that the quest stays as it is and the caller still gets its
        // return value.
        if self.simulated {
            let mut scratch = self.qs().cloned().unwrap_or_default();
            return f(&mut scratch);
        }
        let quests = self
            .world
            .objects
            .get_component_mut::<Quests>(&self.player)
            .expect("in-game player always carries Quests");
        f(quests.0.entry(self.script.name().to_string()).or_default())
    }

    /// Sets a quest variable. It is saved at the next flush. Setting `cond` also updates
    /// the flags for skipped steps and shows the change in the client's quest list.
    pub fn set_var(&mut self, var: &str, value: impl Into<String>) {
        let value: String = value.into();
        let old = self.with_qs_mut(|qs| qs.vars.insert(var.to_string(), value.clone()));
        if var != COND_VAR {
            return;
        }
        let old_cond: i32 = old.as_deref().and_then(|s| s.parse().ok()).unwrap_or(0);
        let new_cond: i32 = value.parse().unwrap_or(0);
        if new_cond == old_cond {
            return;
        }
        let stored = self
            .qs()
            .and_then(|qs| qs.vars.get(FLAGS_VAR).and_then(|v| v.parse::<i32>().ok()));
        let updated = quest::updated_cond_flags(new_cond, old_cond, stored);
        if updated != stored {
            match updated {
                Some(flags) => {
                    let s = flags.to_string();
                    self.with_qs_mut(|qs| qs.vars.insert(FLAGS_VAR.to_string(), s.clone()));
                }
                None => self.unset(FLAGS_VAR),
            }
        }
        self.send_quest_list();
        if self.script.id() > 0 && new_cond > 0 {
            let mark = server_packets::ex_show_quest_mark(self.script.id());
            self.send(mark);
        }
    }

    pub fn set_cond(&mut self, value: i32, play_quest_middle: bool) {
        if !self.is_started() {
            return;
        }
        self.set_var(COND_VAR, value.to_string());
        if play_quest_middle {
            self.play_sound(quest_sounds::MIDDLE);
        }
    }

    /// The database changes when the character is saved next.
    pub fn unset(&mut self, var: &str) {
        self.with_qs_mut(|qs| qs.vars.remove(var));
    }

    /// Also sends the quest list. The database changes when the character is saved next.
    pub fn set_state(&mut self, new_state: u8) {
        self.with_qs_mut(|qs| qs.state = new_state);
        self.send_quest_list();
    }

    /// Starts the quest at condition 1 with the accept sound. Does nothing if the quest is
    /// already started or completed.
    pub fn start_quest(&mut self) {
        if !self.is_created() {
            return;
        }
        self.set_var(COND_VAR, "1");
        self.set_state(state::STARTED);
        self.play_sound(quest_sounds::ACCEPT);
    }

    /// Ends the quest and removes its registered quest items. A repeatable quest is
    /// forgotten, any other is marked as completed.
    pub fn exit_quest(&mut self, repeatable: bool, play_exit_quest: bool) {
        if self.simulated {
            return;
        }
        // Only a started quest can end, but the finish sound plays in any case.
        if !self.is_started() {
            if play_exit_quest {
                self.play_sound(quest_sounds::FINISH);
            }
            return;
        }
        let quest_items: Vec<i32> = self.script.quest_items().to_vec();
        for item_id in quest_items {
            self.take_items(item_id, -1);
        }
        // This only changes memory. The next flush updates the `character_quests` rows: all
        // are deleted, or all but `<state>`.
        if repeatable {
            if let Some(quests) = self.world.objects.get_component_mut::<Quests>(&self.player) {
                quests.0.remove(self.script.name());
            }
            self.send_quest_list();
        } else {
            self.with_qs_mut(|qs| qs.vars.clear());
            self.set_state(state::COMPLETED);
        }
        if play_exit_quest {
            self.play_sound(quest_sounds::FINISH);
        }
    }

    pub(super) fn send(&self, pkt: Vec<u8>) {
        // The client must not notice a simulated callback.
        if self.simulated {
            return;
        }
        send_to_client(self.world, self.client_id, pkt);
    }

    /// Sends the quest list. The client needs it after every change of a quest's state or
    /// condition.
    pub fn send_quest_list(&self) {
        let Some(quests) = self.world.objects.get_component::<Quests>(&self.player) else {
            return;
        };
        let pkt = ew::quest_list(quests, &self.world.quests);
        self.send(pkt);
    }
}
