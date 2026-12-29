//! `QuestCtx` tutorial-window and screen helpers (Q255), plus
//! ground-item drops near the NPC.

use super::QuestCtx;
use super::load_quest_html;
use crate::model::components::social::Quests;
use crate::model::quest;
use crate::network::server_packets;
impl<'w> QuestCtx<'w> {
    // Tutorial window and events (Q255)

    /// Whether the memo state has this value. Unlike [`memo_state`](Self::memo_state), it
    /// does not matter whether the quest is started.
    pub fn is_memo_state(&self, value: i32) -> bool {
        self.get_int(crate::model::quest::MEMO_VAR) == value
    }

    /// The memo state of another quest, 0 unless that quest is started.
    pub fn other_quest_memo_state(&self, quest_name: &str) -> i32 {
        self.world
            .objects
            .get_component::<Quests>(&self.player)
            .and_then(|q| q.0.get(quest_name))
            .map(|qs| {
                if qs.is_started() {
                    qs.get_int(quest::MEMO_VAR)
                } else {
                    0
                }
            })
            .unwrap_or(0)
    }

    /// A variable of another quest, whatever its state. 0 if the player does not have the
    /// quest.
    pub fn other_quest_int(&self, quest_name: &str, var: &str) -> i32 {
        self.world
            .objects
            .get_component::<Quests>(&self.player)
            .and_then(|q| q.0.get(quest_name))
            .map_or(0, |qs| qs.get_int(var))
    }

    /// Another quest's `get(var)`: its text, `None` when unset. Bandit
    /// Stronghold compares Q504's "siege" with the next battle's date.
    pub fn other_quest_var(&self, quest_name: &str, var: &str) -> Option<String> {
        self.world
            .objects
            .get_component::<Quests>(&self.player)
            .and_then(|q| q.0.get(quest_name))
            .and_then(|qs| qs.vars.get(var).cloned())
    }

    /// Sets the condition of another quest, if it is started.
    pub fn set_other_quest_cond(&mut self, quest_name: &str, cond: i32, play_quest_middle: bool) {
        let started = self
            .world
            .objects
            .get_component::<Quests>(&self.player)
            .and_then(|q| q.0.get(quest_name))
            .is_some_and(|qs| qs.is_started());
        if !started {
            return;
        }
        self.set_other_quest_var(quest_name, quest::COND_VAR, cond.to_string());
        if play_quest_middle {
            self.play_sound(crate::network::server_packets::quest_sounds::MIDDLE);
        }
        self.send_quest_list();
    }

    pub fn has_other_quest_state(&self, quest_name: &str) -> bool {
        self.world
            .objects
            .get_component::<Quests>(&self.player)
            .is_some_and(|q| q.0.contains_key(quest_name))
    }

    /// Sets a variable of another quest. Does nothing if the player does not have the
    /// quest.
    pub fn set_other_quest_var(&mut self, quest_name: &str, var: &str, value: impl Into<String>) {
        if let Some(qs) = self
            .world
            .objects
            .get_component_mut::<Quests>(&self.player)
            .and_then(|q| q.0.get_mut(quest_name))
        {
            qs.vars.insert(var.to_string(), value.into());
        }
    }

    /// Starts another quest at this condition. Does nothing if the player does not have a
    /// state for it.
    pub fn start_other_quest_at_cond(&mut self, quest_name: &str, cond: i32) {
        if self.simulated {
            return;
        }
        let Some(qs) = self
            .world
            .objects
            .get_component_mut::<Quests>(&self.player)
            .and_then(|q| q.0.get_mut(quest_name))
        else {
            return;
        };
        qs.state = quest::state::STARTED;
        qs.vars
            .insert(quest::COND_VAR.to_string(), cond.to_string());
        self.send_quest_list();
    }

    /// Removes a variable of another quest. Does nothing if the player does not have the
    /// quest.
    pub fn unset_other_quest_var(&mut self, quest_name: &str, var: &str) {
        if self.simulated {
            return;
        }
        if let Some(qs) = self
            .world
            .objects
            .get_component_mut::<Quests>(&self.player)
            .and_then(|q| q.0.get_mut(quest_name))
        {
            qs.vars.remove(var);
        }
    }

    /// Ends another quest without a sound and removes its registered quest items. Does
    /// nothing unless that quest is started.
    pub fn exit_other_quest(&mut self, quest_name: &str, repeatable: bool) {
        let Some(other) = self.world.quests.by_name(quest_name) else {
            return;
        };
        let own = std::mem::replace(&mut self.script, other);
        if self.is_started() {
            self.exit_quest(repeatable, false);
        }
        self.script = own;
    }

    /// Shows one of the script's pages in the tutorial window.
    pub fn tutorial_show_html_file(&mut self, filename: &str) {
        let html = load_quest_html(self.world, self.player, &self.script, filename)
            .unwrap_or_else(|| format!("<html><body>File {filename} not found.</body></html>"));
        if !self.simulated {
            crate::game_loop::helpers::send_tutorial_html(self.world, self.client_id, &html);
        }
    }

    pub fn tutorial_show_question_mark(&mut self, mark_id: i32) {
        self.send(server_packets::tutorial_show_question_mark(mark_id));
    }

    pub fn tutorial_close_html(&mut self) {
        if !self.simulated {
            crate::game_loop::helpers::send_tutorial_close(self.world, self.client_id);
        }
    }

    /// Plays the voice at the player's position.
    pub fn play_tutorial_voice(&mut self, voice: &str) {
        let Some(pos) = self
            .world
            .objects
            .get_component::<crate::model::components::space::Position>(&self.player)
            .copied()
        else {
            return;
        };
        self.send(server_packets::play_tutorial_voice(
            voice, pos.x, pos.y, pos.z,
        ));
    }

    /// `ExShowScreenMessage` (the tutorial uses TOP_CENTER = 2).
    pub fn show_screen_message(&mut self, text: &str, position: i32, time_ms: i32) {
        self.send(server_packets::ex_show_screen_message(
            text, position, time_ms,
        ));
    }

    /// The NPC id of the player's target, 0 if the target is no NPC.
    pub fn player_target_npc_id(&self) -> i32 {
        crate::game_loop::combat::target::current(self.world, self.player)
            .and_then(|oid| {
                self.world
                    .objects
                    .get_component::<crate::model::npc::Npc>(&oid)
            })
            .map(|n| n.npc_id)
            .unwrap_or(0)
    }

    /// Drops an item on the ground at the NPC, for example the Blue Gemstone of the
    /// tutorial gremlins.
    pub fn drop_item_from_npc(&mut self, item_id: i32, count: i64) {
        let Some(pos) = self
            .world
            .objects
            .get_component::<crate::model::components::space::Position>(&self.npc)
            .copied()
        else {
            return;
        };
        let npc = self.npc;
        crate::game_loop::items::ground_items::spawn_ground_item(
            self.world,
            item_id,
            count,
            0,
            pos.x,
            pos.y,
            pos.z,
            npc,
            crate::game_loop::items::ground_items::DropSource::Npc,
        );
    }

    /// How many items of this kind lie on the ground within `radius` (2D) of the NPC.
    pub fn count_ground_items_near_npc(&self, item_id: i32, radius: f64) -> usize {
        let Some(npos) = self
            .world
            .objects
            .get_component::<crate::model::components::space::Position>(&self.npc)
        else {
            return 0;
        };
        self.world
            .ground_item_regions
            .values()
            .flat_map(|v| v.iter())
            .filter(|oid| {
                self.world
                    .objects
                    .get_component::<crate::model::components::commerce::GroundItem>(oid)
                    .is_some_and(|g| g.item_id == item_id)
                    && self
                        .world
                        .objects
                        .get_component::<crate::model::components::space::Position>(oid)
                        .is_some_and(|p| npos.distance_2d(p) <= radius)
            })
            .count()
    }
}
