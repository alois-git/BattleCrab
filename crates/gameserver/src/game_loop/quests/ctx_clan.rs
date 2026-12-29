//! `QuestCtx` helpers for the clan quests (501 to 510).

use super::QuestCtx;
use crate::model::components::social::Quests;
use crate::network::server_packets;

impl QuestCtx<'_> {
    pub fn player_clan_id(&self) -> Option<i32> {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .map(|p| p.clan_id)
            .filter(|&c| c != 0)
    }

    /// How many `npc_id` are alive, anywhere in the world.
    pub fn living_npc_count(&self, npc_id: i32) -> usize {
        self.world
            .npcs_with_id(npc_id)
            .iter()
            .filter(|&&npc| !crate::game_loop::helpers::is_dead(self.world, npc))
            .count()
    }

    /// 0 without a clan.
    pub fn clan_level(&self) -> i32 {
        self.player_clan_id()
            .and_then(|id| self.world.clans.get(&id))
            .map(|c| c.level)
            .unwrap_or(0)
    }

    pub fn clan_owns_hall(&self) -> bool {
        self.player_clan_id().is_some_and(|clan_id| {
            self.world
                .clan_halls
                .values()
                .any(|h| h.owner_id == clan_id)
        })
    }

    /// The reward of the clan quests Q508 to Q510. The clan gets reputation points, and its
    /// members who are online see the new score.
    pub fn add_clan_quest_reputation(&mut self, points: i32) {
        if self.simulated {
            return;
        }
        let Some(clan_id) = self.player_clan_id() else {
            return;
        };
        crate::game_loop::clans::add_clan_reputation(self.world, clan_id, points);
        self.send(server_packets::system_message_with(
            server_packets::sm_ids::YOU_HAVE_SUCCESSFULLY_COMPLETED_A_CLAN_QUEST_S1_POINTS_HAVE_BEEN_ADDED_TO_YOUR_CLAN_S_REPUTATION_SCORE,
            &[server_packets::SmParam::Int(points)],
        ));
    }

    /// The player's clan leader if online, at any distance, dead or alive. The caller must
    /// [`retarget`](Self::retarget) and check whether the leader has the quest.
    pub fn online_clan_leader(&self) -> Option<i32> {
        let leader = self.world.clans.get(&self.player_clan_id()?)?.leader_id;
        crate::game_loop::helpers::client_for_player(self.world, leader)?;
        Some(leader)
    }

    /// The effects of the skill apply at once, without a cast.
    pub fn apply_skill_effects(
        &mut self,
        caster_oid: i32,
        target_oid: i32,
        skill_id: i32,
        level: i32,
    ) {
        if self.simulated {
            return;
        }
        let Some(skill) = crate::game_loop::skills::skill_by_id(self.world, skill_id, level) else {
            return;
        };
        crate::game_loop::skills::effects::apply_skill_effects(
            self.world, caster_oid, target_oid, &skill,
        );
    }

    /// Whether an effect of the skill is on the creature.
    pub fn is_affected_by_skill(&self, oid: i32, skill_id: i32) -> bool {
        self.world
            .objects
            .get_component::<crate::model::components::skills::Buffs>(&oid)
            .is_some_and(|b| b.0.iter().any(|e| e.skill_id == skill_id))
    }

    /// Whether the creature has an effect of this abnormal type.
    pub fn has_abnormal_type(&self, oid: i32, abnormal_type: &str) -> bool {
        self.world
            .objects
            .get_component::<crate::model::components::skills::Buffs>(&oid)
            .is_some_and(|b| b.0.iter().any(|e| e.abnormal_type == abnormal_type))
    }

    /// The player's clan members other than `self.player`, split into
    /// (online, offline) character ids.
    fn other_clan_members(&self) -> (Vec<i32>, Vec<i32>) {
        let me = self.player;
        let Some(clan) = self
            .player_clan_id()
            .and_then(|id| self.world.clans.get(&id))
        else {
            return (Vec::new(), Vec::new());
        };
        clan.members
            .iter()
            .map(|m| m.char_id)
            .filter(|&oid| oid != me)
            .partition(|&oid| {
                crate::game_loop::helpers::client_for_player(self.world, oid).is_some()
            })
    }

    /// If the player leads their clan, gives every other member a copy of the leader's
    /// quest state. Offline members get a `<state>` row in the database.
    pub fn set_quest_to_clan_members(&mut self) {
        if self.simulated || !self.is_clan_leader() {
            return;
        }
        let Some(leader_qs) = self.qs().cloned() else {
            return;
        };
        let (online, offline) = self.other_clan_members();
        let name = self.script.name();
        for member in online {
            if let Some(quests) = self.world.objects.get_component_mut::<Quests>(&member) {
                quests.0.insert(name.to_string(), leader_qs.clone());
            }
        }
        if !offline.is_empty() {
            let _ = self
                .world
                .db
                .send(crate::db::DbCommand::InsertStartedQuestState {
                    char_ids: offline,
                    quest_name: name.to_string(),
                });
        }
    }

    /// If the player leads their clan, removes the quest from every other member, online or
    /// not.
    pub fn finish_quest_to_clan(&mut self) {
        if self.simulated || !self.is_clan_leader() {
            return;
        }
        let (online, offline) = self.other_clan_members();
        let name = self.script.name();
        for member in online {
            if let Some(quests) = self.world.objects.get_component_mut::<Quests>(&member) {
                quests.0.remove(name);
            }
        }
        for char_id in offline {
            let _ = self.world.db.send(crate::db::DbCommand::DeleteQuestRows {
                char_id,
                quest_names: vec![name.to_string()],
            });
        }
    }

    /// Moves the NPC to a point at once.
    pub fn npc_teleport(&mut self, npc_oid: i32, x: i32, y: i32, z: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::teleport_in_view(self.world, npc_oid, (x, y, z));
    }

    pub fn set_npc_can_return_to_spawn_point(&mut self, npc_oid: i32, value: bool) {
        if let Some(npc) = self
            .world
            .objects
            .get_component_mut::<crate::model::npc::Npc>(&npc_oid)
        {
            npc.can_return_to_spawn_point = value;
        }
    }

    /// 0 if the NPC is gone.
    pub fn npc_heading(&self, npc_oid: i32) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::components::space::Position>(&npc_oid)
            .map_or(0, |p| p.heading)
    }

    pub fn npc_is_dead(&self) -> bool {
        crate::game_loop::helpers::is_dead(self.world, self.npc)
    }

    /// The game clock in ticks of 100 ms.
    pub fn world_tick(&self) -> u64 {
        self.world.tick
    }

    pub fn npc_xyz(&self, npc_oid: i32) -> Option<(i32, i32, i32)> {
        self.world
            .objects
            .get_component::<crate::model::components::space::Position>(&npc_oid)
            .map(|p| (p.x, p.y, p.z))
    }
}
