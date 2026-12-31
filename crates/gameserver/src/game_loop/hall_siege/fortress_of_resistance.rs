//! Fortress of Resistance, the clan hall of Bloody Lord Nurka.
//!
//! Nobody registers for this siege, and there is no preparation. While the hall is
//! free, Nurka defends it with his guards. Once a clan owns it, another Nurka
//! comes with his own followers, and the owner has to win its hall again. In both
//! cases the hall goes to the clan that hurt Nurka most when he dies. If he
//! survives, nobody has the hall.
//!
//! The attacking Nurka waits half an hour. Then he marches to the fortress, and half an hour
//! later into the hall, as in C4 (`ai_agit01_bloody_lord_nurka2`) and aCis.

use super::HallSiegeStep;
use crate::data::spawn_data::{Territory, ZoneForm};
use crate::game_loop::npc::{despawn_npc_by_oid, introduce_npc, spawn_unseen_npc_at};
use crate::model::components::space::{Movement, Position};
use crate::model::hall_siege::{FORTRESS_OF_RESISTANCE, HallGuardSpawn, HallSiegeStatus};
use crate::model::npc::{Npc, NpcAi, NpcIntention};
use crate::scheduler::ScheduledTask;
use crate::world::World;

pub(crate) const DEFENDING_NURKA: i32 = 35368;
pub(crate) const ATTACKING_NURKA: i32 = 35375;

/// Where the attacking Nurka appears, with the chance in percent.
const NURKA_ARRIVALS: [((i32, i32, i32), i32); 3] = [
    ((45109, 112124, -1900), 30),
    ((47653, 110816, -2110), 40),
    ((47247, 109396, -2000), 30),
];

const FIRST_MARCH_MS: i64 = 30 * 60_000;
const SECOND_MARCH_MS: i64 = 60 * 60_000;
const OUTSIDE_THE_FORTRESS: (i32, i32, i32) = (45802, 109981, -1970);
const INSIDE_THE_HALL: (i32, i32, i32) = (44525, 108867, -2020);
/// Until he arrives, Nurka is sent on again whenever a fight has stopped him.
const MARCH_CHECK_MS: i64 = 10_000;
const ARRIVED_WITHIN: f64 = 200.0;

/// The guards that stand anywhere in the hall.
const PATROL: i32 = 35372;
const PATROL_COUNT: usize = 15;
const PATROL_RESPAWN_SECONDS: i32 = 60;
const HALL_CORNERS: [(i32, i32); 5] = [
    (44368, 107440),
    (46080, 108968),
    (44400, 110644),
    (42988, 109652),
    (43004, 108928),
];
const HALL_LOWEST_Z: i32 = -2032;
const HALL_HIGHEST_Z: i32 = -1032;

pub(super) fn start_siege(world: &mut World) {
    let has_owner = super::owner_of(world, FORTRESS_OF_RESISTANCE) != 0;
    let Some(siege) = world.hall_sieges.get_mut(&FORTRESS_OF_RESISTANCE) else {
        return;
    };
    siege.boss_damage.clear();
    siege.zone_active = true;
    siege.status = HallSiegeStatus::Running;
    let length_ms = siege.siege_length_ms;
    let started_ms = siege.next_siege_ms;
    if has_owner {
        spawn_attacking_nurka(world);
    } else {
        scatter_patrol(world);
        super::spawn_guards(world, FORTRESS_OF_RESISTANCE);
    }
    super::schedule_step(world, FORTRESS_OF_RESISTANCE, HallSiegeStep::End, length_ms);
    if has_owner {
        let until_first_march_ms = started_ms + FIRST_MARCH_MS - commons::util::now_millis();
        schedule_march(world, until_first_march_ms.max(0));
    }
}

fn schedule_march(world: &mut World, delay_ms: i64) {
    let siege = world.hall_sieges.get(&FORTRESS_OF_RESISTANCE);
    let generation = siege.map_or(0, |s| s.timer_generation);
    crate::game_loop::time::schedule_in_ms(
        world,
        delay_ms,
        ScheduledTask::NurkaMarch { generation },
    );
}

/// Sends Nurka to the place where he should be by now.
pub(crate) fn march(world: &mut World, generation: u64) {
    let now = commons::util::now_millis();
    let Some(siege) = world
        .hall_sieges
        .get(&FORTRESS_OF_RESISTANCE)
        .filter(|s| s.is_in_siege() && s.timer_generation == generation)
    else {
        return;
    };
    let until_second_march_ms = siege.next_siege_ms + SECOND_MARCH_MS - now;
    let is_second_march = until_second_march_ms <= 0;
    let Some(&nurka) = siege.boss_oids.first() else {
        return;
    };
    if crate::game_loop::helpers::is_dead(world, nurka) {
        return;
    }
    let (x, y, z) = if is_second_march {
        INSIDE_THE_HALL
    } else {
        OUTSIDE_THE_FORTRESS
    };
    let has_arrived = world
        .objects
        .get_component::<Position>(&nurka)
        .is_some_and(|p| f64::from(p.x - x).hypot(f64::from(p.y - y)) <= ARRIVED_WITHIN);
    if has_arrived {
        end_walk(world, nurka);
        if !is_second_march {
            schedule_march(world, until_second_march_ms);
        }
        return;
    }
    schedule_march(world, MARCH_CHECK_MS);
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&nurka) {
        npc.can_return_to_spawn_point = false;
    }
    crate::game_loop::npc::ai::set_move_to_intention(world, nurka, x, y, z);
}

/// While an NPC walks to a place, it does not fight.
fn end_walk(world: &mut World, nurka: i32) {
    let is_walking = world.objects.has_component::<Movement>(&nurka);
    let was_sent = world
        .objects
        .get_component::<NpcAi>(&nurka)
        .is_some_and(|ai| ai.intention == NpcIntention::MoveTo);
    if was_sent && !is_walking {
        crate::game_loop::npc::ai::set_active_intention(world, nurka);
    }
}

fn spawn_attacking_nurka(world: &mut World) {
    let mut roll = world.roll(100);
    let arrival = NURKA_ARRIVALS.iter().find(|(_, chance)| {
        roll -= chance;
        roll < 0
    });
    let Some(&((x, y, z), _)) = arrival else {
        return;
    };
    let Some(nurka) = spawn_unseen_npc_at(world, ATTACKING_NURKA, x, y, z, 0) else {
        return;
    };
    introduce_npc(world, nurka);
    if let Some(siege) = world.hall_sieges.get_mut(&FORTRESS_OF_RESISTANCE) {
        siege.boss_oids.push(nurka);
    }
}

/// Gives the patrol new places for this battle.
fn scatter_patrol(world: &mut World) {
    let (xs, ys) = HALL_CORNERS.into_iter().unzip();
    let hall = Territory {
        form: ZoneForm::NPoly { xs, ys },
        min_z: HALL_LOWEST_Z,
        max_z: HALL_HIGHEST_Z,
    };
    let patrol: Vec<HallGuardSpawn> = std::iter::repeat_with(|| random_place(world, &hall))
        .take(PATROL_COUNT)
        .collect();
    if let Some(siege) = world.hall_sieges.get_mut(&FORTRESS_OF_RESISTANCE) {
        siege.guards.retain(|guard| guard.npc_id != PATROL);
        siege.guards.extend(patrol);
    }
}

fn random_place(world: &World, hall: &Territory) -> HallGuardSpawn {
    let (lowest_x, highest_x, lowest_y, highest_y) = hall.bounds();
    let (x, y) = loop {
        let x = lowest_x + world.roll(highest_x - lowest_x + 1);
        let y = lowest_y + world.roll(highest_y - lowest_y + 1);
        if hall.contains_2d(x, y) {
            break (x, y);
        }
    };
    HallGuardSpawn {
        npc_id: PATROL,
        x,
        y,
        z: world.geo.get_height(x, y, hall.mid_z()),
        heading: 0,
        respawn_delay_seconds: PATROL_RESPAWN_SECONDS,
    }
}

pub(super) fn remove_nurka(world: &mut World) {
    let siege = world.hall_sieges.get_mut(&FORTRESS_OF_RESISTANCE);
    let bosses = siege.map(|s| std::mem::take(&mut s.boss_oids));
    for nurka in bosses.unwrap_or_default() {
        crate::game_loop::npc::minions::despawn_pack(world, nurka);
        despawn_npc_by_oid(world, nurka);
    }
}
