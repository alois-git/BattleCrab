//! `refreshAiParams` and `manageSkills`: Antharas and Baium pick the target of
//! their next skill from the three most dangerous attackers.

use crate::game_loop::combat::{COMBAT_STANCE_TICKS, has_attack_stance};
use crate::game_loop::helpers::is_dead;
use crate::game_loop::quests::QuestCtx;
use crate::geo::distance::within_3d;
use crate::world::World;

const MAX_TARGET_DISTANCE: f64 = 9000.0;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Threat {
    pub(crate) creature: i32,
    pub(crate) hate: i64,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Threats(pub(crate) [Threat; 3]);

impl Threats {
    /// A new creature takes the place of the least hated one. A known one gets
    /// the new hate only if its old hate is below `renewed_below`.
    pub(crate) fn remember(&mut self, creature: i32, hate: i64, renewed_below: i64) {
        if let Some(threat) = self.0.iter_mut().find(|t| t.creature == creature) {
            if threat.hate < renewed_below {
                threat.hate = hate;
            }
        } else if let Some(smallest) = self.0.iter_mut().min_by_key(|t| t.hate) {
            *smallest = Threat { creature, hate };
        }
    }

    pub(crate) fn forget_unreachable(&mut self, world: &World, boss: i32) {
        for threat in &mut self.0 {
            let is_reachable = threat.creature != 0
                && !is_dead(world, threat.creature)
                && within_3d(world, boss, threat.creature, MAX_TARGET_DISTANCE);
            if !is_reachable {
                threat.hate = 0;
            }
        }
    }

    /// The creature in this slot, if it is hated. Seven times in ten its hate
    /// then falls to 500, so that another one has its turn.
    pub(crate) fn take_target(&mut self, world: &World, slot: usize) -> Option<i32> {
        let threat = &mut self.0[slot];
        if threat.hate <= 0 {
            return None;
        }
        if world.roll(100) < 70 {
            threat.hate = 500;
        }
        Some(threat.creature)
    }
}

/// 0 from 75 % of the boss's health up, 3 below 25 %.
pub(crate) fn lost_quarters(ctx: &QuestCtx) -> usize {
    let (hp, max_hp) = (ctx.npc_current_hp(ctx.npc), ctx.npc_max_hp(ctx.npc));
    [0.75, 0.5, 0.25]
        .iter()
        .filter(|&&ratio| hp < max_hp * ratio)
        .count()
}

/// How dangerous the hit of this `onAttack` is.
pub(crate) fn weighted_damage(ctx: &QuestCtx) -> i64 {
    let damage = ctx.attack_damage() as i64;
    if ctx.attack_skill_id().is_none() {
        return damage * 1000;
    }
    match lost_quarters(ctx) {
        0 => damage / 3 * 20,
        1 => damage * 10,
        2 => damage * 20,
        _ => damage / 3 * 100,
    }
}

/// `isInCombat`: the boss was attacked in the last 15 seconds, or it fights.
pub(crate) fn is_in_combat(world: &World, boss: i32, last_attack_tick: u64) -> bool {
    world.tick - last_attack_tick < COMBAT_STANCE_TICKS || has_attack_stance(world, boss)
}
