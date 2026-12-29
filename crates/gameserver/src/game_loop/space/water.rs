//! Drowning (`AllowWater`). The client shows how much breath is left. After that the player
//! loses 1 % of the maximum HP every second until leaving the water.
//!
//! A [`WaterTask`] component means that the player is under water and holds the tick of the
//! next loss.

use crate::data::zone_data::ZoneKind;
use crate::game_loop::helpers::is_dead;
use crate::model::Player;
use crate::model::components::space::WaterTask;
use crate::model::components::stats::Vitals;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

use crate::game_loop::helpers::{send_sm_to_player, send_to_player};

/// The color of the bar: 0 is blue, 1 red, 2 cyan and 3 green.
const GAUGE_CYAN: i32 = 2;

/// The breath of a character without any bonus, in milliseconds. See [`breath_ms`] for the
/// real value.
pub(crate) const BREATH_BASE_MS: u64 = 60_000;

/// How long the player can stay under water, in milliseconds. A bonus in percent only
/// applies to the base value: Eva's Kiss (1073) gives five times as much. A fixed bonus is
/// in seconds and is added afterwards: Boost Breath (195) adds 180 seconds at level 1.
pub(crate) fn breath_ms(world: &World, object_id: i32) -> u64 {
    use crate::model::stats::Stat;
    let Some(mods) = world
        .objects
        .get_component::<crate::model::components::stats::StatModifiers>(&object_id)
    else {
        return BREATH_BASE_MS;
    };
    let multiplier = mods.mul.get(&Stat::Breath).copied().unwrap_or(1.0);
    let extra_seconds = mods.add.get(&Stat::Breath).copied().unwrap_or(0.0);
    (BREATH_BASE_MS as f64 * multiplier + extra_seconds * 1000.0).max(0.0) as u64
}

const DAMAGE_PERIOD_TICKS: u64 = 10;

/// Whether the breath of the player is running out. This is not the same as being in water,
/// see [`crate::game_loop::space::position::is_in_water`].
pub(crate) fn is_drowning_task_active(world: &World, object_id: i32) -> bool {
    world.objects.has_component::<WaterTask>(&object_id)
}

/// Starts the breath when the player goes into the water, and stops it when the player
/// comes out.
pub(crate) fn check_water_state(world: &mut World, object_id: i32) {
    // The sole caller (`zones::revalidate_zone`) has just recomputed and
    // written the membership mask for this exact position, so read it back
    // instead of walking the zone grid a second time.
    let in_water_zone =
        crate::game_loop::space::zones::has_zone_flag(world, object_id, ZoneKind::Water);
    if in_water_zone {
        start_water_task(world, object_id);
    } else {
        stop_water_task(world, object_id);
    }
}

/// Does nothing if it already runs or the player is dead.
pub(crate) fn start_water_task(world: &mut World, object_id: i32) {
    if world.objects.has_component::<WaterTask>(&object_id) {
        return;
    }
    if is_dead(world, object_id) {
        return;
    }
    let breath = breath_ms(world, object_id);
    let next_damage_tick = world.tick + breath / 100;
    world
        .objects
        .add_components(&object_id, WaterTask { next_damage_tick });
    send_to_player(
        world,
        object_id,
        server_packets::setup_gauge(object_id, GAUGE_CYAN, breath as i32),
    );
}

/// Stops the drowning. The bar only disappears if the client gets one with a length of 0.
pub(crate) fn stop_water_task(world: &mut World, object_id: i32) {
    if !world.objects.has_component::<WaterTask>(&object_id) {
        return;
    }
    world.objects.remove_component::<WaterTask>(&object_id);
    send_to_player(
        world,
        object_id,
        server_packets::setup_gauge(object_id, GAUGE_CYAN, 0),
    );
}

/// Everyone who has no breath left loses 1 % of the maximum HP per second, but at least 1.
pub(crate) fn drown_tick(world: &mut World) {
    let now = world.tick;
    let mut due: Vec<i32> = Vec::new();
    world
        .objects
        .for_each_mut::<(&Player, &mut WaterTask)>(|(p, mut task)| {
            if task.next_damage_tick > now {
                return;
            }
            // Fixed-rate, like `scheduleAtFixedRate`: the next beat is one
            // period on from the one just due, not from now.
            task.next_damage_tick += DAMAGE_PERIOD_TICKS;
            due.push(p.object_id);
        });

    for oid in due {
        let Some(max_hp) = world
            .objects
            .get_component::<Vitals>(&oid)
            .filter(|v| !v.dead)
            .map(|v| v.max_hp)
        else {
            continue;
        };
        // `double reduceHp = getMaxHp() / 100.0; if (reduceHp < 1) reduceHp = 1;`
        let reduce_hp = (max_hp as f64 / 100.0).max(1.0);
        // Drowning takes HP directly. Otherwise a player with full CP would lose no HP at
        // first.
        crate::game_loop::combat::player_receive_damage_ex(world, oid, oid, reduce_hp, true);
        send_sm_to_player(
            world,
            oid,
            sm_ids::YOU_HAVE_TAKEN_S1_DAMAGE_BECAUSE_YOU_WERE_UNABLE_TO_BREATHE,
            &[SmParam::Int(reduce_hp as i32)],
        );
    }
}
