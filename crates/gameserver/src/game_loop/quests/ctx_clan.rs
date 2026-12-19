//! `QuestCtx` helpers for the CT_0 clan quests (Q501–Q510).

use super::QuestCtx;
use crate::network::server_packets;

impl QuestCtx<'_> {
    /// `player.getClan().getId()`; `None` without a clan.
    pub fn player_clan_id(&self) -> Option<i32> {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .map(|p| p.clan_id)
            .filter(|&c| c != 0)
    }

    /// `player.getClan().getLevel()`; 0 without a clan.
    pub fn clan_level(&self) -> i32 {
        self.player_clan_id()
            .and_then(|id| self.world.clans.get(&id))
            .map(|c| c.level)
            .unwrap_or(0)
    }

    /// `clan.getHideoutId() > 0 || clan.getCastleId() > 0`: the player's clan
    /// owns a clan hall or a castle.
    pub fn clan_owns_hall_or_castle(&self) -> bool {
        let Some(clan_id) = self.player_clan_id() else {
            return false;
        };
        let owns_castle = self.world.clans.get(&clan_id).is_some_and(|c| c.castle_id > 0);
        owns_castle || self.world.clan_halls.values().any(|h| h.owner_id == clan_id)
    }

    /// The clan-quest reward (Q508–Q510): `clan.addReputationScore(points)`,
    /// `YOU_HAVE_SUCCESSFULLY_COMPLETED_A_CLAN_QUEST_S1_POINTS...` with the
    /// points, and `PledgeShowInfoUpdate` to the clan's online members.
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

    /// Q501's own `getClanLeaderQuestState`: the player's clan leader when
    /// online, at any distance and dead or alive. Whether that leader has a
    /// state for the quest is the caller's check, after a
    /// [`retarget`](Self::retarget).
    pub fn online_clan_leader(&self) -> Option<i32> {
        let leader = self.world.clans.get(&self.player_clan_id()?)?.leader_id;
        crate::game_loop::helpers::client_for_player(self.world, leader)?;
        Some(leader)
    }

    /// `SkillData.getInstance().getSkill(id, level).applyEffects(caster,
    /// target)`: the skill's effects land on `target` with no cast.
    pub fn apply_skill_effects(&mut self, caster_oid: i32, target_oid: i32, skill_id: i32, level: i32) {
        if self.simulated {
            return;
        }
        let Some(skill) = crate::game_loop::skills::skill_by_id(self.world, skill_id, level) else {
            return;
        };
        crate::game_loop::skills::effects::apply_skill_effects(self.world, caster_oid, target_oid, &skill);
    }

    /// `getEffectList().getFirstBuffInfoByAbnormalType(type) != null`.
    pub fn has_abnormal_type(&self, oid: i32, abnormal_type: &str) -> bool {
        self.world
            .objects
            .get_component::<crate::model::components::skills::Buffs>(&oid)
            .is_some_and(|b| b.0.iter().any(|e| e.abnormal_type == abnormal_type))
    }
}
