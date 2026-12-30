//! The AI of monsters and guards.
//!
//! It thinks once a second ([`NPC_THINK_PERIOD`]) while players are near. It also thinks at
//! the end of each swing ([`on_npc_attack_ready`]) and when it arrives somewhere
//! ([`on_npc_arrived`]), so that a monster strikes as soon as it reaches its target.

use crate::game_loop::time::TICKS_PER_SECOND;
use std::collections::HashSet;

use commons::util::rnd;

use crate::model::components::combat::Casting;
use crate::model::components::space::Movement;
use crate::model::components::stats::{Speeds, Vitals};
use crate::model::npc::{NpcAi, NpcIntention};
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

use crate::game_loop::combat::ATTACK_TIMEOUT_TICKS;
use crate::game_loop::helpers::instance_of;
use crate::game_loop::npc::spawn_scripts;
use crate::game_loop::space::position::region_cell_of;

/// NPCs think once per second.
pub(crate) const NPC_THINK_PERIOD: u64 = 10;

/// The attack range of an archer, whatever its template says.
const NPC_BOW_RANGE: i32 = 850;

/// An idle monster has a 1 in 30 chance per think to walk to a new spot near its spawn.
const RANDOM_WALK_RATE: i32 = 30;

/// At least 6 seconds pass between two idle animations.
const SOCIAL_THROTTLE_TICKS: u64 = 60;

/// The map regions in which NPCs think. Regions without players sleep.
///
/// The region of a player wakes up at once, and its neighbours after
/// `GridNeighborTurnOnTime`. A region stays awake for `GridNeighborTurnOffTime` after the
/// last player has left. This gives a monster time to walk home instead of freezing on the
/// way. With `GridsAlwaysOn` every region stays awake.
pub(crate) fn refresh_active_regions(world: &mut World) -> HashSet<(i32, i32)> {
    let cfg = &world.cfg.general;
    if cfg.grids_always_on {
        return world.npc_regions.keys().copied().collect();
    }
    let now = world.tick;
    let turn_on = (cfg.grid_neighbor_turn_on_secs.max(0) as u64) * 10;
    let turn_off = (cfg.grid_neighbor_turn_off_secs.max(0) as u64) * 10;

    // A region with a player is awake at once, its neighbours after a delay. Both stay
    // awake for `turn_off` after the player has left.
    let player_cells: Vec<(i32, i32)> = world.occupied_player_cells().collect();
    for cell in player_cells {
        for dx in -1..=1 {
            for dy in -1..=1 {
                let key = (cell.0 + dx, cell.1 + dy);
                let own = dx == 0 && dy == 0;
                let entry =
                    world
                        .region_activation
                        .entry(key)
                        .or_insert(crate::world::RegionActivation {
                            activate_at: now + turn_on,
                            active_until: now,
                        });
                // The player's own region wakes up at once, even if it was still waiting.
                if own {
                    entry.activate_at = entry.activate_at.min(now);
                }
                entry.active_until = now + turn_off;
            }
        }
    }
    // Forgets regions that have fallen asleep, so the map does not keep growing.
    world.region_activation.retain(|_, a| a.active_until >= now);
    world
        .region_activation
        .iter()
        .filter(|(_, a)| now >= a.activate_at)
        .map(|(k, _)| *k)
        .collect()
}

/// Lets every living NPC in an awake region think once.
pub(crate) fn npc_ai_tick(world: &mut World) {
    let active = refresh_active_regions(world);
    if active.is_empty() {
        return;
    }

    let candidates: Vec<i32> = active
        .iter()
        .filter_map(|region| world.npc_regions.get(region))
        .flatten()
        .copied()
        .collect();
    for npc_oid in candidates {
        think(world, npc_oid);
        // Idle animations are for every NPC, not only for those with an AI.
        random_animation_think(world, npc_oid);
    }
}

/// Lets an idle NPC play an animation now and then, every 5 to 60 seconds.
///
/// It uses its own random numbers and not `world.roll`, so that it does not disturb tests
/// with fixed rolls.
fn random_animation_think(world: &mut World, npc_oid: i32) {
    let Some(npc) = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
    else {
        return;
    };
    let attackable = npc.attackable(world);
    let enabled =
        spawn_scripts::random_animation_enabled(world, npc_oid, npc.random_animation(world));
    let (min_s, max_s) = if attackable {
        (
            world.cfg.npc.min_monster_animation,
            world.cfg.npc.max_monster_animation,
        )
    } else {
        (
            world.cfg.npc.min_npc_animation,
            world.cfg.npc.max_npc_animation,
        )
    };
    if !enabled || max_s <= 0 {
        return;
    }

    let now = world.tick;
    // The first time only chooses when to start.
    let Some(next) = world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .and_then(|ai| ai.next_animation_tick)
    else {
        let delay = animation_delay_ticks(world, min_s, max_s);
        if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
            ai.next_animation_tick = Some(now + delay);
        }
        return;
    };
    if now <= next {
        return;
    }

    // An NPC that is alive, does not fight and stands still plays its animation, at most
    // every 6 seconds. The next one is planned in any case.
    let idle = world
        .objects
        .get_component::<Vitals>(&npc_oid)
        .is_some_and(|v| !v.dead)
        && world
            .objects
            .get_component::<NpcAi>(&npc_oid)
            .is_some_and(|ai| ai.intention != NpcIntention::Attack)
        && !world.objects.has_component::<Movement>(&npc_oid);
    if idle {
        let throttled = world
            .objects
            .get_component::<NpcAi>(&npc_oid)
            .is_some_and(|ai| now.saturating_sub(ai.last_social_tick) <= SOCIAL_THROTTLE_TICKS);
        if !throttled {
            let action_id = rnd::get_range(2, 3); // Rnd.get(2, 3)
            if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
                ai.last_social_tick = now;
            }
            if let Some(region) = region_cell_of(world, npc_oid) {
                broadcast_near_region_in(
                    world,
                    region,
                    instance_of(world, npc_oid),
                    &server_packets::social_action(npc_oid, action_id),
                );
            }
        }
    }
    let delay = animation_delay_ticks(world, min_s, max_s);
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) {
        ai.next_animation_tick = Some(now + delay);
    }
}

/// A random delay in ticks. `max_s` is included.
fn animation_delay_ticks(_world: &mut World, min_s: i32, max_s: i32) -> u64 {
    let secs = rnd::get_range(min_s.max(0), max_s.max(min_s).max(0));
    secs as u64 * TICKS_PER_SECOND
}

/// The NPC's swing is over. It thinks at once, so that it attacks as fast as its weapon
/// allows and not only once a second.
pub(crate) fn on_npc_attack_ready(world: &mut World, npc_oid: i32) {
    // A pet or a servitor charges its soulshot again.
    if !crate::game_loop::helpers::is_dead(world, npc_oid) {
        crate::game_loop::servitor::recharge_shots(world, npc_oid, true);
    }
    keep_fight_alive(world, npc_oid);
    think(world, npc_oid);
}

/// The cast of an NPC is over.
pub(crate) fn on_npc_cast_finished(world: &mut World, npc_oid: i32) {
    keep_fight_alive(world, npc_oid);
    let is_fighting = world
        .objects
        .get_component::<NpcAi>(&npc_oid)
        .is_some_and(|ai| ai.intention == NpcIntention::Attack);
    if is_fighting && crate::game_loop::npc::ordinary::is_ordinary_monster(world, npc_oid) {
        schedule_think(world, npc_oid);
    }
}

/// An idle monster or guard answers an attack at once.
pub(crate) fn answer_attack_soon(world: &mut World, npc_oid: i32) {
    let decides_itself = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
        .is_some_and(|npc| npc.attackable_ai(world))
        && crate::game_loop::servitor::owner_of(world, npc_oid).is_none();
    if decides_itself {
        schedule_think(world, npc_oid);
    }
}

/// Lets the NPC decide right after the current event, instead of at its next
/// one-second turn.
fn schedule_think(world: &mut World, npc_oid: i32) {
    world.scheduler.schedule(
        world.tick + 1,
        ScheduledTask::NpcThink {
            npc_object_id: npc_oid,
        },
    );
}

/// A swing or a cast keeps the fight going: only a target that the monster
/// cannot reach runs into the attack timeout.
fn keep_fight_alive(world: &mut World, npc_oid: i32) {
    let deadline = world.tick + ATTACK_TIMEOUT_TICKS;
    if let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid)
        && ai.intention == NpcIntention::Attack
    {
        ai.attack_timeout_tick = ai.attack_timeout_tick.max(deadline);
    }
}

/// The NPC has arrived where it was going and thinks at once. A chase ends in attack range,
/// so the monster strikes immediately.
pub(crate) fn on_npc_arrived(world: &mut World, npc_oid: i32) {
    think_now(world, npc_oid);
}

/// Makes an NPC think at once instead of at its next tick.
pub(crate) fn think_now(world: &mut World, npc_oid: i32) {
    // A casting NPC thinks again when the cast is over.
    if world.objects.has_component::<Casting>(&npc_oid) {
        return;
    }
    // The tick only lets NPCs think that have players nearby, so this must be checked here
    // too.
    if !region_active(world, npc_oid) {
        return;
    }
    think(world, npc_oid);
}

/// Whether a player is near enough for this region to be awake.
pub(crate) fn region_active(world: &World, npc_oid: i32) -> bool {
    let Some(region) = region_cell_of(world, npc_oid) else {
        return false;
    };
    // Only NPCs with a player nearby think.
    world.in_game_players_visible_from(region).next().is_some()
}

pub(crate) mod archer;
mod faction;
mod hate;
pub(crate) mod hit_response;
mod intentions;
mod movement;
mod pack;
pub(crate) mod perception;
pub(crate) mod spells;
pub(super) mod tactics;
mod target_choice;
mod think;

use crate::game_loop::net::broadcast::broadcast_near_region_in;
use faction::faction_call;
pub(crate) use faction::faction_call_on_kill;
use hate::check_hate;
pub(crate) use hate::{
    clear_aggro, forget_hate_of_everyone, on_forget_object, stop_hating, stop_npc,
};
pub(crate) use intentions::{
    force_attack_target, set_active_intention, set_attack_intention, set_move_to_intention,
};
pub(crate) use movement::move_npc_to;
use movement::{chase, npc_leash_return_home};
pub(crate) use perception::notices_target;
use perception::{
    check_target, guard_aggro_scan, players_in_range, summons_in_range, target_reconsider,
    target_reconsider_random,
};
pub(crate) use tactics::raid_target_chaos;
use tactics::{ai_type_of, archer_backs_off, movement_disabled, shuffle_off_a_stacked_mob};
pub(crate) use target_choice::swap_top_hate_with_random_enemy;
pub(crate) use think::seed_attack;
use think::think;

/// Makes an NPC run and tells everyone nearby. Every way into a fight must call this.
/// Otherwise the monster chases its target at walking speed.
pub(crate) fn set_running(world: &mut World, npc_oid: i32) {
    let flipped = match world.objects.get_component_mut::<Speeds>(&npc_oid) {
        Some(speeds) if !speeds.running => {
            speeds.running = true;
            true
        }
        _ => false,
    };
    if !flipped {
        return;
    }
    let Some(region) = region_cell_of(world, npc_oid) else {
        return;
    };
    broadcast_near_region_in(
        world,
        region,
        instance_of(world, npc_oid),
        &server_packets::change_move_type(npc_oid, true),
    );
}

pub(crate) fn set_walking(world: &mut World, npc_oid: i32) {
    let Some(speeds) = world.objects.get_component_mut::<Speeds>(&npc_oid) else {
        return;
    };
    if !std::mem::replace(&mut speeds.running, false) {
        return;
    }
    if let Some(region) = region_cell_of(world, npc_oid) {
        broadcast_near_region_in(
            world,
            region,
            instance_of(world, npc_oid),
            &server_packets::change_move_type(npc_oid, false),
        );
    }
}

/// The NPC stops fighting, walks again and looks around.
pub(crate) fn set_active(world: &mut World, npc_oid: i32) {
    let was_running = {
        let Some(ai) = world.objects.get_component_mut::<NpcAi>(&npc_oid) else {
            return;
        };
        ai.intention = NpcIntention::Active;
        ai.failed_path_searches = 0;
        let Some(speeds) = world.objects.get_component_mut::<Speeds>(&npc_oid) else {
            return;
        };
        let was = speeds.running;
        speeds.running = false;
        was
    };
    let Some(region) = region_cell_of(world, npc_oid) else {
        return;
    };
    if was_running {
        broadcast_near_region_in(
            world,
            region,
            instance_of(world, npc_oid),
            &server_packets::change_move_type(npc_oid, false),
        );
    }
}
