//! What an NPC notices, and whom it wants to attack.

use super::movement_disabled;
use crate::game_loop::combat;
use crate::game_loop::combat::target;
use crate::game_loop::helpers::{instance_of, is_dead};
use crate::game_loop::npc::is_raid_npc;
use crate::game_loop::npc::npc_template;
use crate::game_loop::npc::ordinary::sight_range;
use crate::game_loop::servitor;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::position::region_cell_of;
use crate::game_loop::space::sight::can_see;
use crate::geo::distance::within_3d;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::npc::AggroList;
use crate::world::World;
/// Whether the target is still worth chasing: alive and attackable. An NPC that cannot move
/// also needs it in reach and in sight. One that can move may chase a target behind a
/// corner.
pub(super) fn check_target(world: &World, npc_oid: i32, target_oid: i32) -> bool {
    if is_dead(world, target_oid) {
        return false;
    }
    if movement_disabled(world, npc_oid) {
        let (Some(me), Some(target)) = (
            combat::combatant(world, npc_oid),
            combat::combatant(world, target_oid),
        ) else {
            return false;
        };
        let reach = me.atk_range as f64 + me.collision_radius + target.collision_radius;
        let (dx, dy) = ((target.x - me.x) as f64, (target.y - me.y) as f64);
        if dx * dx + dy * dy > reach * reach {
            return false;
        }
        if !world
            .geo
            .can_see_target(me.x, me.y, me.z, target.x, target.y, target.z)
        {
            return false;
        }
    }
    // A summon attacks whatever its owner ordered, even a player or a summon
    // that is not flagged. The order itself was checked by `summon_can_attack`.
    if crate::game_loop::servitor::owner_of(world, npc_oid).is_some() {
        return true;
    }
    !fools_monsters(world, target_oid) && target::is_auto_attackable(world, npc_oid, target_oid)
}

/// Whether monsters take this player for a corpse, raid bosses included.
pub(super) fn fools_monsters(world: &World, target_oid: i32) -> bool {
    use crate::model::skill::effect_flag;
    crate::game_loop::abnormal::flags_of(world, target_oid) & effect_flag::FOOLS_MONSTERS != 0
}

/// A new target when the current one can no longer be attacked: the most hated attacker
/// that passes [`check_target`]. If there is none, an aggressive monster takes anybody in
/// its aggro range.
pub(super) fn target_reconsider(world: &mut World, npc_oid: i32) -> Option<i32> {
    let candidates: Vec<(i32, f64)> = world
        .objects
        .get_component::<AggroList>(&npc_oid)
        .map(|a| a.0.iter().map(|(&oid, i)| (oid, i.hate)).collect())
        .unwrap_or_default();
    let best = candidates
        .iter()
        .filter(|&&(oid, _)| check_target(world, npc_oid, oid))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|&(oid, _)| oid);
    if best.is_some() {
        return best;
    }
    aggro_range_candidates(world, npc_oid)
        .into_iter()
        .find(|&oid| check_target(world, npc_oid, oid))
}

/// A random target among all attackers. An aggressive monster also considers everybody in
/// its aggro range.
pub(super) fn target_reconsider_random(world: &mut World, npc_oid: i32) -> Option<i32> {
    let mut valid: Vec<i32> = world
        .objects
        .get_component::<AggroList>(&npc_oid)
        .map(|a| a.0.keys().copied().collect())
        .unwrap_or_default();
    valid.extend(aggro_range_candidates(world, npc_oid));
    valid.retain(|&oid| check_target(world, npc_oid, oid));
    if valid.is_empty() {
        return None;
    }
    Some(valid[world.roll(valid.len() as i32) as usize])
}

/// Everybody in the aggro range of an aggressive monster. Empty for a peaceful one.
pub(super) fn aggro_range_candidates(world: &mut World, npc_oid: i32) -> Vec<i32> {
    let Some(template) = npc_template(world, npc_oid) else {
        return Vec::new();
    };
    if !template.is_aggressive {
        return Vec::new();
    }
    let range = sight_range(template) as f64;
    let (Some(pos), Some(region)) = (
        maybe_position(world, npc_oid),
        region_cell_of(world, npc_oid),
    ) else {
        return Vec::new();
    };
    // Sight and death are not checked here, because `target_reconsider` does it.
    let range_sq = range * range;
    let mut out = Vec::new();
    for pid in world.players_visible_from(region) {
        let Some(ppos) = world.objects.get_component::<Position>(&pid) else {
            continue;
        };
        let (dx, dy, dz) = (
            (ppos.x - pos.x) as f64,
            (ppos.y - pos.y) as f64,
            (ppos.z - pos.z) as f64,
        );
        if dx * dx + dy * dy + dz * dz <= range_sq {
            out.push(pid);
        }
    }
    out
}

/// Whether the NPC notices this creature at all. It does not see:
///
/// - somebody with Silent Move (221) or a similar skill, unless the NPC is a raid boss or
///   can see through it;
/// - a player who pretends to be dead, see [`fools_monsters`].
pub(crate) fn notices_target(world: &World, npc_oid: i32, target_oid: i32) -> bool {
    use crate::game_loop::abnormal;
    use crate::model::skill::effect_flag;
    // Nobody notices an invisible GM, not even a raid boss.
    if world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&target_oid)
        .is_some_and(|f| f.hidden)
    {
        return false;
    }
    // Monsters ignore a player who has just entered the world.
    if crate::game_loop::combat::spawn_protection::is_protected(world, target_oid) {
        return false;
    }
    if fools_monsters(world, target_oid)
        || crate::game_loop::skills::effects::has_just_stood_up(world, target_oid)
    {
        return false;
    }
    let flags = abnormal::flags_of(world, target_oid);
    if flags & effect_flag::SILENT_MOVE != 0 {
        let is_raid = is_raid_npc(world, npc_oid);
        let sees_through = world
            .objects
            .get_component::<crate::model::npc::Npc>(&npc_oid)
            .is_some_and(|n| n.see_through_silent_move);
        if !is_raid && !sees_through {
            return false;
        }
    }
    true
}

/// The live players within `range` of (nx, ny, nz), walls or not. The distance is
/// 3D: a player a floor above is outside a ground monster's aggro sphere.
/// Unattended shops are included.
pub(super) fn players_in_range(
    world: &World,
    region: (i32, i32),
    nx: i32,
    ny: i32,
    nz: i32,
    range: f64,
) -> Vec<i32> {
    let range_sq = range * range;
    let mut out = Vec::new();
    for pid in world.players_visible_from(region) {
        let (Some(pos), Some(v)) = (
            world.objects.get_component::<Position>(&pid),
            world.objects.get_component::<Vitals>(&pid),
        ) else {
            continue;
        };
        if !v.dead
            && ((pos.x - nx) as f64).powi(2)
                + ((pos.y - ny) as f64).powi(2)
                + ((pos.z - nz) as f64).powi(2)
                <= range_sq
        {
            out.push(pid);
        }
    }
    out
}

/// The pets and servitors of the players around, as in [`players_in_range`].
pub(super) fn summons_in_range(
    world: &World,
    region: (i32, i32),
    npc_oid: i32,
    range: f64,
) -> Vec<i32> {
    world
        .players_visible_from(region)
        .filter_map(|player| servitor::servitor_of(world, player))
        .filter(|&summon| {
            !is_dead(world, summon)
                && within_3d(world, npc_oid, summon, range)
                && instance_of(world, npc_oid) == instance_of(world, summon)
        })
        .collect()
}

/// Guards attack players with karma. Both numbers come from the C4 script `guard`.
const GUARD_AGGRO_RANGE: f64 = 450.0;
const GUARD_HATE_ON_SIGHT: f64 = 1500.0;

pub(super) fn set_hate_for(world: &mut World, npc_oid: i32, in_range: Vec<i32>) {
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
        for player_oid in in_range {
            let entry = aggro.0.entry(player_oid).or_default();
            if entry.hate == 0.0 {
                entry.hate = GUARD_HATE_ON_SIGHT;
            }
        }
    }
}
pub(super) fn guard_aggro_scan(world: &mut World, npc_oid: i32, region: (i32, i32)) {
    let (nx, ny, nz) = {
        let Some(pos) = maybe_position(world, npc_oid) else {
            return;
        };
        (pos.x, pos.y, pos.z)
    };
    let mut pks = players_in_range(world, region, nx, ny, nz, GUARD_AGGRO_RANGE);
    // Unlike a monster, a guard does not notice anybody through a wall.
    pks.retain(|&pid| can_see(world, npc_oid, pid));
    // A guard ignores a player without karma, however close.
    pks.retain(|&pid| {
        world
            .objects
            .get_component::<crate::model::Player>(&pid)
            .is_some_and(|p| p.karma > 0)
    });
    // Silent Move and fake death also work against guards.
    pks.retain(|&pid| notices_target(world, npc_oid, pid));
    set_hate_for(world, npc_oid, pks);
}
