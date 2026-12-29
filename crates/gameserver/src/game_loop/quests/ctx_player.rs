//! `QuestCtx` player-side predicates and state: clan/race/class checks,
//! player variables, memo state, radar and teleports.

use super::QuestCtx;
use crate::network::server_packets;
impl<'w> QuestCtx<'w> {
    /// Whether the player's clan owns the residence. An `owner_id` of 0 means that nobody
    /// owns it.
    pub fn is_owning_clan(&self, owner_id: i32) -> bool {
        owner_id != 0
            && self
                .world
                .objects
                .get_component::<crate::model::Player>(&self.player)
                .is_some_and(|p| p.clan_id == owner_id)
    }

    /// Whether the player has this clan privilege. The leader has all of them. False for a
    /// player without a clan.
    pub fn has_clan_privilege(&self, privilege: i32) -> bool {
        let Some(p) = self
            .world
            .objects
            .get_component::<crate::model::Player>(&self.player)
        else {
            return false;
        };
        self.world
            .clans
            .get(&p.clan_id)
            .is_some_and(|c| c.has_privilege(self.player, p.clan_privs, privilege))
    }

    /// 0 if unknown.
    pub fn npc_level(&self) -> i32 {
        self.world
            .data
            .npc_data
            .get(self.npc_id)
            .map(|t| t.level)
            .unwrap_or(0)
    }

    /// 0 Human, 1 Elf, 2 Dark Elf, 3 Orc, 4 Dwarf.
    pub fn player_race(&self) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .map(|p| p.race)
            .unwrap_or(0)
    }

    /// The NPC's race with the numbers of [`player_race`](QuestCtx::player_race). `None` if
    /// players cannot have that race.
    pub fn npc_race(&self) -> Option<i32> {
        self.world
            .objects
            .get_component::<crate::model::npc::Npc>(&self.npc)
            .and_then(|n| n.template(self.world))
            .and_then(|t| t.race)
    }

    /// Puts a red flag on the player's map. For the target of a quest, use
    /// [`add_quest_radar`](Self::add_quest_radar).
    ///
    /// The first packet removes a flag that is already there. Without it, the client would
    /// stack them.
    pub fn add_radar(&mut self, x: i32, y: i32, z: i32) {
        let clear = server_packets::radar_control(2, 2, x, y, z);
        self.send(clear);
        let pkt = server_packets::radar_control(0, 1, x, y, z);
        self.send(pkt);
    }

    /// Shows a message on the player's screen. The text is a string id of the client.
    pub fn send_screen_message_npc_string(&self, npc_string_id: i32, position: i32, time: i32) {
        self.send(server_packets::ex_show_screen_message_npc_string(
            npc_string_id,
            position,
            time,
            &[],
        ));
    }

    /// Sends a system message without parameters. Unlike a direct send, it respects
    /// simulated callbacks.
    pub fn send_sm(&self, message_id: i16) {
        self.send(server_packets::system_message_with(message_id, &[]));
    }

    /// `SystemMessage(id).addInt(value)` to the player.
    pub fn send_sm_int(&self, message_id: i16, value: i32) {
        self.send(server_packets::system_message_with(
            message_id,
            &[server_packets::SmParam::Int(value)],
        ));
    }

    /// Puts a quest marker on the player's map, which looks different from the flag of
    /// [`add_radar`](Self::add_radar).
    pub fn add_quest_radar(&mut self, x: i32, y: i32, z: i32) {
        let pkt = server_packets::radar_control(0, 2, x, y, z);
        self.send(pkt);
    }

    /// Removes every marker from the player's map. The client cannot remove a single quest
    /// marker.
    pub fn clear_radar(&mut self) {
        let pkt = server_packets::radar_control(2, 2, 0, 0, 0);
        self.send(pkt);
    }

    /// The spawn point of any living NPC with this id, `None` if there is none in the
    /// world.
    pub fn any_spawn_location(&mut self, npc_id: i32) -> Option<(i32, i32, i32)> {
        let oid = *self.world.npcs_with_id(npc_id).first()?;
        self.world
            .objects
            .get_component::<crate::model::npc::Npc>(&oid)
            .map(|npc| npc.spawn_loc)
    }

    /// Clan id 0 means no clan.
    pub fn has_clan(&self) -> bool {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .is_some_and(|p| p.clan_id != 0)
    }

    pub fn is_gm(&self) -> bool {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .is_some_and(|p| p.is_gm(&self.world.data))
    }

    /// 0 without a clan or a castle.
    pub fn clan_castle_id(&self) -> i32 {
        self.player_clan_id()
            .and_then(|clan_id| self.world.clans.get(&clan_id))
            .map_or(0, |clan| clan.castle_id)
    }

    pub fn is_clan_leader(&self) -> bool {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .is_some_and(|p| p.clan_leader)
    }

    pub fn player_class_id(&self) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .map(|p| p.class_id)
            .unwrap_or(-1)
    }

    /// Whether the player is on a subclass. Several village masters refuse to talk then.
    pub fn is_subclass_active(&self) -> bool {
        self.has_active_subclass(self.player)
    }

    pub(super) fn has_active_subclass(&self, player: i32) -> bool {
        self.world
            .objects
            .get_component::<crate::model::Player>(&player)
            .is_some_and(|p| p.class_index != 0)
    }

    /// Categories come from `CategoryData.xml`.
    pub fn is_in_category(&self, category: &str) -> bool {
        self.world
            .data
            .categories
            .contains(category, self.player_class_id())
    }

    /// Changes the player's active class and saves the character at once. The base class
    /// only changes if the player is on it.
    pub fn set_class_id(&mut self, class_id: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::character::subclass::set_class_id(self.world, self.player, class_id);
        crate::game_loop::net::store_player_now(self.world, self.player);
    }

    /// Whether the NPC teaches the player's class (`SkillLearn.xml`). A third class counts
    /// as its second class.
    pub fn npc_can_teach_player(&self) -> bool {
        use crate::model::player_class;
        let class_id = self.player_class_id();
        let taught = if player_class::level(class_id) == 3 {
            player_class::parent(class_id).unwrap_or(-1)
        } else {
            class_id
        };
        self.world.data.skill_learn.can_teach(self.npc_id, taught)
    }

    /// Teaches every skill that the player's level allows.
    pub fn give_all_available_skills(&mut self) {
        if self.simulated {
            return;
        }
        crate::game_loop::death::give_all_available_skills(self.world, self.player);
    }

    pub fn teleport_to(&mut self, x: i32, y: i32, z: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::death::teleport_player(self.world, self.player, x, y, z);
    }

    /// Like `teleport_to`, but moved by a small random distance.
    pub fn teleport_to_scattered(&mut self, x: i32, y: i32, z: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::death::teleport_player_scattered(self.world, self.player, x, y, z);
    }

    pub fn npc_stop_hating_player(&mut self) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::ai::stop_hating(self.world, self.npc, self.player);
    }

    pub fn set_in_seven_signs_dungeon(&mut self, inside: bool) {
        if self.simulated {
            return;
        }
        crate::game_loop::seven_signs::dungeons::set_in_dungeon(self.world, self.player, inside);
    }

    /// A character variable, which is stored in `character_variables`. Unlike a quest
    /// variable, it stays when the quest ends.
    pub fn player_var_int(&self, key: &str, default: i32) -> i32 {
        crate::game_loop::helpers::player_var_int(self.world, self.player, key, default)
    }

    /// A character variable as text, `None` if it is not set.
    /// [`player_var_int`](Self::player_var_int) cannot tell a missing value from a stored
    /// 0.
    pub fn player_var(&self, key: &str) -> Option<String> {
        crate::game_loop::helpers::player_var(self.world, self.player, key).map(str::to_string)
    }

    /// Saved together with the character.
    pub fn set_player_var_int(&mut self, key: &str, value: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::helpers::set_player_var_int(self.world, self.player, key, value);
    }

    pub fn unset_player_var(&mut self, key: &str) {
        if self.simulated {
            return;
        }
        crate::game_loop::helpers::unset_player_var(self.world, self.player, key);
    }

    /// A number that a script can store on the NPC. A respawned NPC starts at 0.
    pub fn npc_script_value(&self) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::npc::Npc>(&self.npc)
            .map(|n| n.script_value)
            .unwrap_or(0)
    }

    pub fn set_npc_script_value(&mut self, value: i32) {
        if self.simulated {
            return;
        }
        if let Some(n) = self
            .world
            .objects
            .get_component_mut::<crate::model::npc::Npc>(&self.npc)
        {
            n.script_value = value;
        }
    }

    /// The script's own progress counter. The client never sees it, unlike the condition.
    ///
    /// It is 0 unless the quest is started. [`is_memo_state`](Self::is_memo_state) does not
    /// check that.
    pub fn memo_state(&self) -> i32 {
        if !self.is_started() {
            return 0;
        }
        self.get_int("memoState")
    }

    pub fn set_memo_state(&mut self, value: i32) {
        self.set_var("memoState", value.to_string());
    }

    /// A second memo value with its own slots, separate from `memoState`. Quest 417 keeps
    /// two counters in one slot, in the tens and the ones.
    pub fn memo_state_ex(&self, slot: i32) -> i32 {
        if !self.is_started() {
            return 0;
        }
        self.get_int(&format!("memoStateEx{slot}"))
    }

    pub fn is_memo_state_ex(&self, slot: i32, value: i32) -> bool {
        self.memo_state_ex(slot) == value
    }

    pub fn set_memo_state_ex(&mut self, slot: i32, value: i32) {
        self.set_var(&format!("memoStateEx{slot}"), value.to_string());
    }
}
