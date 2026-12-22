//! CT_0 `Player` relation tests (`isInPartyWith`, `isInCommandChannelWith`,
//! `isInClanWith`, `isInAllyWith`, `isOnSameSiegeSideWith`, `isAtWarWith`)
//! for scripts, first used by `ai/others/NpcBuffers`. Each takes two player
//! object ids and answers false for anything that is not a player.

use super::QuestCtx;
use crate::game_loop::clans;
use crate::game_loop::combat::pvp;
use crate::game_loop::party::command_channel::{cc_id_of_party, party_id_of};
use crate::model::Player;

impl QuestCtx<'_> {
    /// `player.isInPartyWith(target)`.
    pub fn in_party_with(&self, player: i32, target: i32) -> bool {
        crate::game_loop::party::same_party(self.world, player, target)
    }

    /// `player.isInCommandChannelWith(target)`: both parties in the same
    /// command channel.
    pub fn in_command_channel_with(&self, player: i32, target: i32) -> bool {
        let channel =
            |oid: i32| party_id_of(self.world, oid).and_then(|pid| cc_id_of_party(self.world, pid));
        matches!((channel(player), channel(target)), (Some(a), Some(b)) if a == b)
    }

    /// `player.isInClanWith(target)`.
    pub fn in_clan_with(&self, player: i32, target: i32) -> bool {
        let clan = clans::clan_of_or_zero(self.world, player);
        clan != 0 && clan == clans::clan_of_or_zero(self.world, target)
    }

    /// `player.isInAllyWith(target)`.
    pub fn in_ally_with(&self, player: i32, target: i32) -> bool {
        let ally_of = |oid: i32| {
            clans::clan_of(self.world, oid)
                .and_then(|clan| self.world.clans.get(&clan))
                .map_or(0, |c| c.ally_id)
        };
        let ally = ally_of(player);
        ally != 0 && ally == ally_of(target)
    }

    /// `player.isOnSameSiegeSideWith(target)`: `player` takes part in a
    /// siege and stands in an active siege zone, and `target` has the same
    /// siege state and side.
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

    /// `player.isAtWarWith(target)`: `player`'s clan declared war on
    /// `target`'s, neither of them an academy member.
    pub fn at_war_with(&self, player: i32, target: i32) -> bool {
        let clan = |oid: i32| {
            self.world
                .objects
                .get_component::<Player>(&oid)
                .filter(|p| p.pledge_type != -1)
                .map_or(0, |p| p.clan_id)
        };
        clans::wars::has_declared_war_on(self.world, clan(player), clan(target))
    }

    /// `targetPlayer.getPvpFlag() != 0`.
    pub fn is_pvp_flagged(&self, player: i32) -> bool {
        self.world
            .objects
            .get_component::<crate::model::components::combat::PvpState>(&player)
            .is_some_and(|s| s.flag != 0)
    }

    /// `target.isInsideZone(ZoneId.PVP)`.
    pub fn in_pvp_zone(&self, oid: i32) -> bool {
        pvp::in_pvp_zone(self.world, oid)
    }

    /// `player.updatePvPStatus(target)`: flag `player` for a hostile act on
    /// `target`.
    pub fn update_pvp_status_against(&mut self, player: i32, target: i32) {
        if self.simulated {
            return;
        }
        pvp::update_pvp_status_target(self.world, player, target);
    }
}
