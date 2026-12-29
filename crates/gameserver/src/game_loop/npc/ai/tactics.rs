//! What monsters do during a fight besides attacking. Each function returns whether the
//! think ends there.

use super::move_npc_to;
use super::target_reconsider_random;
use crate::data::npc_data::AiType;
use crate::game_loop::abnormal;
use crate::game_loop::combat;
use crate::game_loop::helpers::hp_fraction;
use crate::game_loop::npc::npc_template;
use crate::game_loop::space::position::region_cell_of;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::npc::AggroList;
use crate::model::npc::NpcAi;
use crate::world::World;
pub(super) fn ai_type_of(world: &World, npc_oid: i32) -> AiType {
    npc_template(world, npc_oid)
        .map(|t| t.ai_type)
        .unwrap_or(AiType::Fighter)
}

/// Whether a monster cannot move, because of an effect or because its template never moves.
pub(in crate::game_loop::npc) fn movement_disabled(world: &World, npc_oid: i32) -> bool {
    abnormal::is_movement_disabled(world, npc_oid)
        || !npc_template(world, npc_oid).is_some_and(|t| t.can_move)
}

/// Sometimes moves a monster a bit around its target when another one stands in the same
/// place. It keeps a pack from standing on one spot. Returns whether the think ends here,
/// which is also the case when the new spot was not usable.
pub(super) fn shuffle_off_a_stacked_mob(world: &mut World, npc_oid: i32, target_oid: i32) -> bool {
    if movement_disabled(world, npc_oid) || world.roll(100) > 3 {
        return false;
    }
    let (Some(me), Some(target)) = (
        combat::combatant(world, npc_oid),
        combat::combatant(world, target_oid),
    ) else {
        return false;
    };
    let collision = me.collision_radius;
    let combined = collision + target.collision_radius;

    let Some(region) = region_cell_of(world, npc_oid) else {
        return false;
    };
    let crowder = world
        .npcs_visible_from(region)
        .into_iter()
        .filter(|&other| other != npc_oid && other != target_oid)
        .filter(|&other| {
            world
                .objects
                .get_component::<Vitals>(&other)
                .is_some_and(|v| !v.dead)
        })
        .find(|&other| {
            world
                .objects
                .get_component::<Position>(&other)
                .is_some_and(|p| {
                    let (dx, dy) = ((p.x - me.x) as f64, (p.y - me.y) as f64);
                    dx * dx + dy * dy <= collision * collision
                })
        });
    if crowder.is_none() {
        return false;
    }

    // The direction is random for x and y, so the monster can end up on any side of its
    // target.
    let (dx_step, dy_step) = (
        combined as i32 + world.roll(40),
        combined as i32 + world.roll(40),
    );
    let (flip_x, flip_y) = (world.roll(2) == 0, world.roll(2) == 0);
    let new_x = if flip_x {
        target.x + dx_step
    } else {
        target.x - dx_step
    };
    let new_y = if flip_y {
        target.y + dy_step
    } else {
        target.y - dy_step
    };
    // Do not move to the place where the monster already is.
    let (dx, dy) = ((new_x - me.x) as f64, (new_y - me.y) as f64);
    if dx * dx + dy * dy > collision * collision {
        let new_z = me.z + 30;
        let (vx, vy, vz) = world
            .geo
            .get_valid_location(me.x, me.y, me.z, new_x, new_y, new_z);
        move_npc_to(world, npc_oid, vx, vy, vz);
    }
    true
}

/// An archer whose target has come too close sometimes steps back 300 units, if the way is
/// free. Returns whether the think ends here. That is so for every target that is too
/// close, even if the archer stays.
pub(super) fn archer_backs_off(world: &mut World, npc_oid: i32, target_oid: i32) -> bool {
    if movement_disabled(world, npc_oid)
        || ai_type_of(world, npc_oid) != AiType::Archer
        || world.roll(100) >= 15
    {
        return false;
    }
    let (Some(me), Some(target)) = (
        combat::combatant(world, npc_oid),
        combat::combatant(world, target_oid),
    ) else {
        return false;
    };
    let combined = me.collision_radius + target.collision_radius;
    let (dx, dy) = ((target.x - me.x) as f64, (target.y - me.y) as f64);
    if dx * dx + dy * dy > (60.0 + combined) * (60.0 + combined) {
        return false;
    }

    // Straight away from the target on each axis, 300 units.
    let pos_x = if target.x < me.x {
        me.x + 300
    } else {
        me.x - 300
    };
    let pos_y = if target.y < me.y {
        me.y + 300
    } else {
        me.y - 300
    };
    let pos_z = me.z + 30;
    if world
        .geo
        .can_move_to_target(me.x, me.y, me.z, pos_x, pos_y, pos_z)
    {
        move_npc_to(world, npc_oid, pos_x, pos_y, pos_z);
    }
    true
}

/// Makes bosses change their target now and then, so that they do not only attack the tank.
/// A grand boss does it more often the fewer HP it has, once `GrandChaosTime` thinks have
/// passed. The minion of a raid boss checks every `MinionChaosTime` seconds and changes one
/// time in three. Raid bosses themselves and ordinary monsters do not.
///
/// Returns whether the think ends here.
pub(crate) fn raid_target_chaos(world: &mut World, npc_oid: i32) -> bool {
    let Some(template) = npc_template(world, npc_oid) else {
        return false;
    };
    let is_grand = template.type_name == "GrandBoss";
    let is_raid_minion = world
        .objects
        .has_component::<crate::game_loop::npc::minions::RaidMinion>(&npc_oid);
    if !is_grand && !is_raid_minion {
        return false;
    }

    let now = world.now_millis();
    let hp_fraction = hp_fraction(world, npc_oid).unwrap_or(1.0);
    let cfg = &world.cfg.npc;
    let (grand_chaos_time, minion_chaos_millis) = (
        cfg.grand_chaos_time,
        i64::from(cfg.minion_chaos_time) * 1000,
    );
    let Some((chaos_time, next_chaos_millis)) = world
        .objects
        .get_component_mut::<NpcAi>(&npc_oid)
        .map(|ai| {
            ai.chaos_time += 1;
            (ai.chaos_time, ai.next_chaos_millis)
        })
    else {
        return false;
    };
    let change = if is_grand {
        if chaos_time > grand_chaos_time {
            let chaos_rate = 100.0 - hp_fraction * 300.0;
            (chaos_rate <= 10.0 && world.roll(100) <= 10)
                || (chaos_rate > 10.0 && (world.roll(100) as f64) <= chaos_rate)
        } else {
            false
        }
    } else if now >= next_chaos_millis {
        let change = next_chaos_millis > 0 && world.roll(3) == 0;
        if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
            ai.next_chaos_millis = now + minion_chaos_millis;
        }
        change
    } else {
        false
    };
    if !change {
        return false;
    }

    // The new target is random and not the one hated most.
    let Some(new_target) = target_reconsider_random(world, npc_oid) else {
        return false;
    };
    // The new target becomes the one that is hated most.
    let top = world
        .objects
        .get_component::<AggroList>(&npc_oid)
        .and_then(|a| {
            a.0.values()
                .map(|i| i.hate)
                .fold(None, |m: Option<f64>, h| Some(m.map_or(h, |m| m.max(h))))
        })
        .unwrap_or(0.0);
    if let Some(aggro) = world.objects.get_component_mut::<AggroList>(&npc_oid) {
        aggro.0.entry(new_target).or_default().hate = top + 1.0;
    }
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
        ai.chaos_time = 0;
    }
    true
}
