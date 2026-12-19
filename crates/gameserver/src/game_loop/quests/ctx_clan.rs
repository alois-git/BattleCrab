//! `QuestCtx` clan helpers for the CT_0 clan quests (Q501–Q510).

use super::QuestCtx;
use crate::network::server_packets;

impl QuestCtx<'_> {
    /// The player's clan id, `None` without a clan.
    fn clan_id(&self) -> Option<i32> {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .map(|p| p.clan_id)
            .filter(|&c| c != 0)
    }

    /// `player.getClan().getLevel()`; 0 without a clan.
    pub fn clan_level(&self) -> i32 {
        self.clan_id()
            .and_then(|id| self.world.clans.get(&id))
            .map(|c| c.level)
            .unwrap_or(0)
    }

    /// `clan.getHideoutId() > 0 || clan.getCastleId() > 0`: the player's clan
    /// owns a clan hall or a castle.
    pub fn clan_owns_hall_or_castle(&self) -> bool {
        let Some(clan_id) = self.clan_id() else {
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
        let Some(clan_id) = self.clan_id() else {
            return;
        };
        crate::game_loop::clans::add_clan_reputation(self.world, clan_id, points);
        self.send(server_packets::system_message_with(
            server_packets::sm_ids::YOU_HAVE_SUCCESSFULLY_COMPLETED_A_CLAN_QUEST_S1_POINTS_HAVE_BEEN_ADDED_TO_YOUR_CLAN_S_REPUTATION_SCORE,
            &[server_packets::SmParam::Int(points)],
        ));
    }
}
