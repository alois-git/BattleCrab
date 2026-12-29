//! Questions about two players: same party, command channel, clan, alliance or siege side,
//! or at war. The answer is false if one of the objects is not a player.

use super::QuestCtx;
use crate::game_loop::clans;
use crate::game_loop::combat::pvp;
use crate::game_loop::party::command_channel::{cc_id_of_party, party_id_of};
use crate::model::Player;

impl QuestCtx<'_> {
    pub fn in_party_with(&self, player: i32, target: i32) -> bool {
        crate::game_loop::party::same_party(self.world, player, target)
    }

    /// Whether the parties of both are in the same command channel.
    pub fn in_command_channel_with(&self, player: i32, target: i32) -> bool {
        let channel =
            |oid: i32| party_id_of(self.world, oid).and_then(|pid| cc_id_of_party(self.world, pid));
        matches!((channel(player), channel(target)), (Some(a), Some(b)) if a == b)
    }

    pub fn in_clan_with(&self, player: i32, target: i32) -> bool {
        let clan = clans::clan_of_or_zero(self.world, player);
        clan != 0 && clan == clans::clan_of_or_zero(self.world, target)
    }

    pub fn in_ally_with(&self, player: i32, target: i32) -> bool {
        let ally_of = |oid: i32| {
            clans::clan_of(self.world, oid)
                .and_then(|clan| self.world.clans.get(&clan))
                .map_or(0, |c| c.ally_id)
        };
        let ally = ally_of(player);
        ally != 0 && ally == ally_of(target)
    }

    /// Whether both are on the same side of a siege. The player must also stand in an
    /// active siege zone.
    pub fn on_same_siege_side_with(&self, player: i32, target: i32) -> bool {
        let (Some(a), Some(b)) = (
            self.world.objects.get_component::<Player>(&player),
            self.world.objects.get_component::<Player>(&target),
        ) else {
            return false;
        };
        a.siege_state > 0
            && pvp::active_siege_castle(self.world, player).is_some()
            && a.siege_state == b.siege_state
            && a.siege_side == b.siege_side
    }

    /// Whether the player's clan has declared war on the target's clan. Members of an
    /// academy do not count.
    pub fn at_war_with(&self, player: i32, target: i32) -> bool {
        clans::wars::player_at_war_with(self.world, player, target)
    }

    pub fn is_pvp_flagged(&self, player: i32) -> bool {
        self.world
            .objects
            .get_component::<crate::model::components::combat::PvpState>(&player)
            .is_some_and(|s| s.flag != 0)
    }

    pub fn in_pvp_zone(&self, oid: i32) -> bool {
        pvp::in_pvp_zone(self.world, oid)
    }

    /// Flags the player for PvP because of a hostile act against the target.
    pub fn update_pvp_status_against(&mut self, player: i32, target: i32) {
        if self.simulated {
            return;
        }
        pvp::update_pvp_status_target(self.world, player, target);
    }
}
