//! Fortress of Resistance, the clan hall of Bloody Lord Nurka.
//!
//! Nobody registers for this siege, and there is no preparation. While the hall is
//! free, Nurka defends it with his guards. Once a clan owns it, another Nurka
//! comes with his own followers, and the owner has to win its hall again. In both
//! cases the hall goes to the clan that hurt Nurka most when he dies. If he
//! survives, nobody has the hall.

use super::{HallSiegeStep, nurka_march};
use crate::data::spawn_data::{Territory, ZoneForm};
use crate::game_loop::npc::{despawn_npc_by_oid, introduce_npc, spawn_unseen_npc_at};
use crate::model::hall_siege::{FORTRESS_OF_RESISTANCE, HallGuardSpawn, HallSiegeStatus};
use crate::world::World;

pub(crate) const DEFENDING_NURKA: i32 = 35368;
pub(crate) const ATTACKING_NURKA: i32 = 35375;

/// Where the attacking Nurka appears, with the chance in percent.
const NURKA_ARRIVALS: [((i32, i32, i32), i32); 3] = [
    ((45109, 112124, -1900), 30),
    ((47653, 110816, -2110), 40),
    ((47247, 109396, -2000), 30),
];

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
    if has_owner {
        spawn_attacking_nurka(world);
    } else {
        scatter_patrol(world);
        super::spawn_guards(world, FORTRESS_OF_RESISTANCE);
    }
    super::schedule_step(world, FORTRESS_OF_RESISTANCE, HallSiegeStep::End, length_ms);
    if has_owner {
        nurka_march::schedule_check(world);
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
