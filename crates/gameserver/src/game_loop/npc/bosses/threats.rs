//! `refreshAiParams` and `manageSkills`: Antharas, Baium and Valakas pick the target of
//! their next skill from the three most dangerous attackers.

use crate::game_loop::combat::{COMBAT_STANCE_TICKS, has_attack_stance};
use crate::game_loop::helpers::is_dead;
use crate::game_loop::quests::QuestCtx;
use crate::game_loop::skills::affect::heading_to_degree;
use crate::game_loop::space::position::maybe_position;
use crate::geo::distance::within_3d;
use crate::model::Player;
use crate::model::components::summons::ServitorOf;
use crate::world::World;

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

    pub(crate) fn forget_unreachable(&mut self, world: &World, boss: i32, max_distance: f64) {
        for threat in &mut self.0 {
            let is_reachable = threat.creature != 0
                && !is_dead(world, threat.creature)
                && within_3d(world, boss, threat.creature, max_distance);
            if !is_reachable {
                threat.hate = 0;
            }
        }
    }

    /// The most hated creature within `max_distance`.
    pub(crate) fn next_target(
        &mut self,
        world: &World,
        boss: i32,
        max_distance: f64,
    ) -> Option<i32> {
        self.forget_unreachable(world, boss, max_distance);
        let [first, second, third] = self.0;
        let mut most_hated = if first.hate > second.hate { 0 } else { 1 };
        if third.hate > self.0[most_hated].hate {
            most_hated = 2;
        }
        self.take_target(world, most_hated)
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

/// Where the target stands as the boss sees it: 0 is in front of him, 180 behind
/// him, and less than 180 is on his right side.
pub(crate) fn degrees_from_front(world: &World, boss: i32, target: i32) -> f64 {
    let (Some(from), Some(to)) = (maybe_position(world, boss), maybe_position(world, target))
    else {
        return 0.0;
    };
    let direction = f64::from(to.y - from.y).atan2(f64::from(to.x - from.x));
    (direction.to_degrees() - heading_to_degree(from.heading)).rem_euclid(360.0)
}

pub(crate) fn is_behind(world: &World, boss: i32, target: i32, max_degrees_off: f64) -> bool {
    (degrees_from_front(world, boss, target) - 180.0).abs() < max_degrees_off
}

/// In reach of a tail: right behind him, or a little beside that when nearer.
pub(crate) fn is_in_tail_reach(world: &World, boss: i32, target: i32) -> bool {
    (within_3d(world, boss, target, 1423.0) && is_behind(world, boss, target, 8.0))
        || (within_3d(world, boss, target, 802.0) && is_behind(world, boss, target, 14.0))
}

pub(crate) fn is_playable(world: &World, creature: i32) -> bool {
    world.objects.has_component::<Player>(&creature)
        || world.objects.has_component::<ServitorOf>(&creature)
}

/// How dangerous a creature is that the boss only sees.
pub(crate) fn danger_of_sight(ctx: &QuestCtx) -> i64 {
    let is_healer = ctx.player != 0 && ctx.is_in_category("CLERIC_GROUP");
    if is_healer {
        [2000, 3000, 6000, 10_000][lost_quarters(ctx)]
    } else {
        1000
    }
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
