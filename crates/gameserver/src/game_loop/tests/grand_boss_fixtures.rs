//! Worlds with one grand boss from the datapack.

use super::*;

use crate::game_loop::grand_boss;
use crate::model::grand_boss::GrandBoss;

pub(super) type BossWorld = (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>);

pub(super) fn boss_record(boss_id: i32, place: (i32, i32, i32)) -> GrandBoss {
    let (loc_x, loc_y, loc_z) = place;
    GrandBoss {
        boss_id,
        loc_x,
        loc_y,
        loc_z,
        heading: 0,
        respawn_time: 0,
        current_hp: 0.0,
        current_mp: 0.0,
        status: grand_boss::ALIVE,
    }
}

/// A server started with this record in its database.
pub(super) fn world_booted_with(record: GrandBoss) -> BossWorld {
    let (mut world, db, link) = quest_test_world();
    world.data.npc_data = dist::npcs_owned();
    world.data.skill_data = dist::skills_owned();
    world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
    world.grand_bosses.insert(record.boss_id, record);
    grand_boss::resolve_at_boot(&mut world);
    (world, db, link)
}

/// A world where `boss_id` stands at `place`. Players start with it.
pub(super) fn world_with_boss(boss_id: i32, place: (i32, i32, i32)) -> (BossWorld, i32) {
    let (mut world, db, link) = world_booted_with(boss_record(boss_id, place));
    let boss = find_npc_object_id(&mut world, boss_id).expect("the boss spawned");
    ((world, db, link), boss)
}

pub(super) fn cast_of(world: &World, npc_oid: i32) -> Option<(i32, i32)> {
    let casting = world
        .objects
        .get_component::<crate::model::components::combat::Casting>(&npc_oid)?;
    Some((casting.0.skill_id, casting.0.target_object_id))
}

pub(super) fn set_hp_ratio(world: &mut World, oid: i32, ratio: f64) {
    let vitals = world.objects.get_component_mut::<Vitals>(&oid).unwrap();
    vitals.cur_hp = f64::from(vitals.max_hp) * ratio;
}

pub(super) fn place_of(world: &World, oid: i32) -> (i32, i32, i32) {
    crate::game_loop::space::position::pos_of(world, oid).unwrap()
}

pub(super) fn hate_of(world: &World, npc_oid: i32, target: i32) -> f64 {
    let aggro = world
        .objects
        .get_component::<model::npc::AggroList>(&npc_oid);
    aggro.unwrap().0.get(&target).map_or(0.0, |info| info.hate)
}

pub(super) fn kill(world: &mut World, npc_oid: i32, killer: i32) {
    crate::game_loop::npc::npc_do_die(world, npc_oid, killer);
}
