//! Zones that affect the players in them: they cast skills or do damage. For example, the
//! Sea of Spores poisons, and the Hot Springs give Haste, Focus and Might.
//!
//! One check per second looks at all players and runs each zone whose own interval is over.

use crate::game_loop::siege::is_trap_on;
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::space::position::maybe_position;
use commons::util::rnd;

use crate::data::zone_data::ZoneKind;
use crate::game_loop::helpers::spend_mp;
use crate::game_loop::helpers::stat_add;
use crate::model::components::space::{Position, ZoneFlags};
use crate::model::components::stats::Vitals;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// How often all zones are checked, in ticks. No zone has a shorter interval.
pub(crate) const SWEEP_PERIOD: u64 = 10;

/// One pass: every player in an effect zone whose timer is due takes that
/// zone's skills.
pub(crate) fn effect_zone_tick(world: &mut World) {
    // Group living players by the effect zones they're standing in.
    let occupants = zone_occupants(world, ZoneKind::Effect);

    for (idx, players) in occupants {
        // Check the time first, because this is the cheapest test.
        let now = world.tick;
        if let Some(&due) = world.effect_zone_next_tick.get(&idx)
            && due > now
        {
            continue;
        }
        let Some(params) = world.data.zone_data.zones[idx].effect.clone() else {
            continue;
        };
        // Some zones only affect NPCs, which is not supported.
        if !params.enabled || !params.casts_on_players || params.skills.is_empty() {
            continue;
        }

        if !arm_timer(world, idx, now, params.initial_delay, params.reuse) {
            continue;
        }

        for oid in players {
            // One roll decides about all skills of the zone.
            if rnd::get(100) >= params.chance {
                continue;
            }
            for &(skill_id, skill_level) in &params.skills {
                let Some(skill) = skill_by_id(world, skill_id, skill_level) else {
                    continue;
                };
                // Do not cast a buff again that the player already has at this level or a
                // higher one.
                if already_affected_at_least(world, oid, skill_id, skill_level) {
                    continue;
                }
                // The player counts as the caster.
                crate::game_loop::skills::effects::apply_skill_effects(world, oid, oid, &skill);
            }
        }
    }
}

/// The living players in each zone of this kind. The stored zone flags sort out most
/// players quickly.
fn zone_occupants(world: &mut World, kind: ZoneKind) -> Vec<(usize, Vec<i32>)> {
    let mut occupants: Vec<(usize, Vec<i32>)> = Vec::new();
    let mut pairs: Vec<(usize, i32)> = Vec::new();
    let World { objects, data, .. } = &mut *world;
    objects.for_each_mut::<(&crate::model::Player, &Position, &Vitals, &ZoneFlags)>(
        |(p, pos, v, flags)| {
            if v.dead || flags.mask & kind.bit() == 0 {
                return;
            }
            for idx in data.zone_data.zone_indices_at(pos.x, pos.y, pos.z) {
                if data.zone_data.zones[idx].kind == kind {
                    pairs.push((idx, p.object_id));
                }
            }
        },
    );
    pairs.sort_unstable();
    for (idx, oid) in pairs {
        match occupants.last_mut() {
            Some((i, list)) if *i == idx => list.push(oid),
            _ => occupants.push((idx, vec![oid])),
        }
    }
    occupants
}

fn already_affected_at_least(world: &World, oid: i32, skill_id: i32, level: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::skills::Buffs>(&oid)
        .is_some_and(|b| {
            b.0.iter()
                .any(|e| e.skill_id == skill_id && e.skill_level >= level)
        })
}

/// Whether the zone may work now. If so, its next time is set. A zone starts after its
/// `initialDelay` when the first player is found in it.
fn arm_timer(world: &mut World, idx: usize, now: u64, initial_delay: i32, reuse: i32) -> bool {
    use std::collections::hash_map::Entry;
    match world.effect_zone_next_tick.entry(idx) {
        Entry::Occupied(mut e) => {
            e.insert(now + ms_to_ticks(reuse).max(1));
            true
        }
        Entry::Vacant(e) => {
            e.insert(now + ms_to_ticks(initial_delay.max(reuse)).max(1));
            false
        }
    }
}

/// Zones that take HP or MP, such as lava, acid and the traps of a castle. A trap only
/// works while it is switched on in a siege, and it does not hurt the defenders.
pub(crate) fn damage_zone_tick(world: &mut World) {
    let occupants = zone_occupants(world, ZoneKind::Damage);

    for (idx, players) in occupants {
        // Same order as the effect tick: hash probe before params clone.
        let now = world.tick;
        if let Some(&due) = world.effect_zone_next_tick.get(&idx)
            && due > now
        {
            continue;
        }
        let Some(params) = world.data.zone_data.zones[idx].damage.clone() else {
            continue;
        };
        let siege = params.castle_id > 0;
        let is_on = if siege {
            is_trap_on(world, params.castle_id, world.data.zone_data.zones[idx].id)
        } else {
            params.enabled
        };
        if !is_on {
            continue;
        }

        if !arm_timer(world, idx, now, params.initial_delay, params.reuse) {
            continue;
        }

        for oid in players {
            // During a siege the castle's defenders are immune to its traps.
            if siege && crate::game_loop::siege::is_siege_defender(world, params.castle_id, oid) {
                continue;
            }
            if params.hp_per_tick > 0 {
                // Some skills lower this damage, for example Iron Body (295) by 40 %. A
                // player whose HP cannot be reduced takes no damage.
                let vuln =
                    1.0 + stat_add(world, oid, crate::model::stats::Stat::DamageZoneVuln) / 100.0;
                crate::game_loop::combat::apply_physical_damage(
                    world,
                    oid,
                    oid,
                    params.hp_per_tick as f64 * vuln,
                    false,
                    false,
                );
            }
            if params.mp_per_tick > 0 {
                let vuln =
                    1.0 + stat_add(world, oid, crate::model::stats::Stat::DamageZoneVuln) / 100.0;
                spend_mp(world, oid, params.mp_per_tick as f64 * vuln);
            }
        }
    }
}

/// The `SwampZone` slowing `oid` where it stands, if any: its `move_bonus`
/// is `SpeedFinalizer`'s `baseValue *= zone.getMoveBonus()` for a playable
/// inside one.
pub(crate) fn active_swamp_at(
    world: &World,
    oid: i32,
) -> Option<&crate::data::zone_data::SwampZoneParams> {
    let pos = maybe_position(world, oid)?;
    for idx in world.data.zone_data.zone_indices_at(pos.x, pos.y, pos.z) {
        let zone = &world.data.zone_data.zones[idx];
        if zone.kind != ZoneKind::Swamp {
            continue;
        }
        let Some(p) = zone.swamp.as_ref() else {
            continue;
        };
        let slows_down = if p.castle_id > 0 {
            is_trap_on(world, p.castle_id, zone.id)
                && !crate::game_loop::siege::is_siege_defender(world, p.castle_id, oid)
        } else {
            p.enabled
        };
        if slows_down {
            return Some(p);
        }
    }
    None
}
