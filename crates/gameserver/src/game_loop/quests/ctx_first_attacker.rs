//! Kill credit by first hit: the monster pays the first holder of the quest who
//! hit it, whoever lands the last blow. As soon as a second holder hits it, it
//! pays nobody. aCis: `markFirstAttacker` and `getFirstAttackerState`.
//!
//! A quest opts in: it marks the monster in `on_attack`, then calls
//! [`QuestCtx::retarget_to_first_attacker`] in `on_kill`. All other quests keep
//! paying the killer.

use super::QuestCtx;
use crate::game_loop::helpers::client_for_player;
use crate::model::npc::{FirstAttackerMark, KillCredit, Npc};

impl QuestCtx<'_> {
    /// Counts this hit on the shared mark. A hit of a pet counts as a hit of its owner.
    /// Returns whether it is the first hit of a quest holder.
    pub fn mark_first_attacker(&mut self) -> bool {
        self.mark_quest_holder_hit(FirstAttackerMark::Shared, true)
    }

    /// As [`Self::mark_first_attacker`], for the quests that want a certain weapon at
    /// every hit: a single hit with another weapon spoils the monster. The hits of
    /// pets do not count.
    pub fn mark_first_attacker_with_weapon(&mut self, mark: FirstAttackerMark, is_weapon_allowed: bool) -> bool {
        !self.attack_is_summon() && self.mark_quest_holder_hit(mark, is_weapon_allowed)
    }

    fn mark_quest_holder_hit(&mut self, mark: FirstAttackerMark, is_valid_hit: bool) -> bool {
        if !self.is_started() {
            return false;
        }
        let before = self.kill_credit(mark);
        let after = match before {
            KillCredit::Open if is_valid_hit => KillCredit::To(self.player),
            KillCredit::To(first) if is_valid_hit && first == self.player => before,
            _ => KillCredit::Lost,
        };
        self.set_kill_credit(mark, after);
        before == KillCredit::Open && is_valid_hit
    }

    /// Q417: the very first hit decides, also when it comes from a player without the
    /// quest or from a pet. Nobody is paid then. Later hits change nothing.
    pub fn mark_first_attacker_of_all(&mut self) {
        if self.kill_credit(FirstAttackerMark::Shared) != KillCredit::Open {
            return;
        }
        let credit = if self.attack_is_summon() { KillCredit::Lost } else { KillCredit::To(self.player) };
        self.set_kill_credit(FirstAttackerMark::Shared, credit);
    }

    /// For `on_kill`: turns the ctx to the player the monster pays, wherever they are.
    /// `false` when it pays nobody, or when the killer is too far from the monster.
    pub fn retarget_to_first_attacker(&mut self, mark: FirstAttackerMark) -> bool {
        let KillCredit::To(first_attacker) = self.kill_credit(mark) else {
            return false;
        };
        if !self.within_party_range_of_npc(self.killing_playable())
            || client_for_player(self.world, first_attacker).is_none()
        {
            return false;
        }
        self.retarget(first_attacker);
        self.is_started()
    }

    fn kill_credit(&self, mark: FirstAttackerMark) -> KillCredit {
        self.world
            .objects
            .get_component::<Npc>(&self.npc)
            .map_or(KillCredit::Lost, |npc| npc.kill_credits[mark as usize])
    }

    fn set_kill_credit(&mut self, mark: FirstAttackerMark, credit: KillCredit) {
        if let Some(npc) = self.world.objects.get_component_mut::<Npc>(&self.npc) {
            npc.kill_credits[mark as usize] = credit;
        }
    }
}
