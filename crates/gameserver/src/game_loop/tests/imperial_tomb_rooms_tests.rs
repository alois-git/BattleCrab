//! CT_0 `ai/areas/ImperialTomb/ImperialTombRooms`.

use super::*;

use crate::game_loop::npc::spawn_scripts;
use crate::game_loop::quests;

const PLAYER: i32 = 3001;
const SOLDIER_SCARAB: i32 = 21399;
const SEER_OF_BLOOD: i32 = 21434;
const ONE_SECOND_TICKS: u64 = 10;

struct Tomb {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    _rx: UnboundedReceiver<bytes::Bytes>,
}

fn tomb() -> Tomb {
    let (mut world, _db, _link) = quest_test_world();
    world.data.spawn_data = crate::data::dist::spawns().clone();
    world.data.npc_data = crate::data::dist::npcs_owned();
    let _rx = ingame_player(&mut world, 1, PLAYER, 177900, -75300, -2700);
    Tomb {
        world,
        _db,
        _link,
        _rx,
    }
}

/// The living NPCs of a named group.
fn living(tomb: &Tomb, group: &str) -> Vec<i32> {
    let mut oids: Vec<i32> = tomb.world.npcs_by_id.values().flatten().copied().collect();
    oids.sort_unstable();
    oids.into_iter()
        .filter(|&oid| {
            spawn_scripts::group_name_of(&tomb.world, oid) == Some(group)
                && !crate::game_loop::helpers::is_dead(&tomb.world, oid)
        })
        .collect()
}

fn kill(tomb: &mut Tomb, oid: i32) {
    let npc_id = crate::game_loop::npc::npc_id_of(&tomb.world, oid).unwrap();
    tomb.world
        .objects
        .get_component_mut::<model::components::stats::Vitals>(&oid)
        .unwrap()
        .dead = true;
    quests::notify_kill(&mut tomb.world, PLAYER, oid, npc_id, false);
}

/// The unnamed spawn line of `npc_id` in the room's `<spawn>`.
fn spawn_unique(tomb: &mut Tomb, room: &str, npc_id: i32) -> i32 {
    let spawn_name = format!("godard14_2515_{room}");
    let spawns = &tomb.world.data.spawn_data.spawns;
    let spawn_idx = spawns
        .iter()
        .position(|t| t.name.as_deref() == Some(spawn_name.as_str()))
        .unwrap();
    let (group_idx, npc_idx) = spawns[spawn_idx]
        .groups
        .iter()
        .enumerate()
        .filter(|(_, g)| g.name.is_none())
        .find_map(|(gi, g)| {
            g.npcs
                .iter()
                .position(|n| n.npc_id == npc_id)
                .map(|ni| (gi, ni))
        })
        .unwrap();
    crate::game_loop::npc::spawn_one(&mut tomb.world, spawn_idx, group_idx, npc_idx).unwrap()
}

#[test]
fn a_random_room_refills_one_of_its_three_makers() {
    let mut tomb = tomb();
    spawn_scripts::fill_group_named(&mut tomb.world, "godard14_09_01");
    let first = living(&tomb, "godard14_09_01");
    assert_eq!(first.len(), 10);
    tomb.world.force_rolls([1]);
    kill(&mut tomb, first[0]);
    tomb.world.clear_forced_rolls();
    advance_ticks(&mut tomb.world, 59 * ONE_SECOND_TICKS);
    assert!(living(&tomb, "godard14_09_02").is_empty());
    advance_ticks(&mut tomb.world, ONE_SECOND_TICKS);
    assert_eq!(
        living(&tomb, "godard14_09_02").len(),
        13,
        "the second maker, after the first one's delay"
    );
}

#[test]
fn a_serial_room_refills_seven_times_then_sends_the_elites() {
    let mut tomb = tomb();
    spawn_scripts::fill_group_named(&mut tomb.world, "godard14_12_01");
    let full = living(&tomb, "godard14_12_01").len();
    for _ in 0..7 {
        let victim = living(&tomb, "godard14_12_01")[0];
        kill(&mut tomb, victim);
        advance_ticks(&mut tomb.world, 40 * ONE_SECOND_TICKS);
        assert_eq!(living(&tomb, "godard14_12_01").len(), full);
    }
    assert!(living(&tomb, "godard14_12_02").is_empty());
    let victim = living(&tomb, "godard14_12_01")[0];
    kill(&mut tomb, victim);
    advance_ticks(&mut tomb.world, 40 * ONE_SECOND_TICKS);
    assert_eq!(living(&tomb, "godard14_12_01").len(), full - 1);
    let elites = living(&tomb, "godard14_12_02");
    assert!(!elites.is_empty());

    kill(&mut tomb, elites[0]);
    advance_ticks(&mut tomb.world, 40 * ONE_SECOND_TICKS);
    assert_eq!(
        living(&tomb, "godard14_12_01").len(),
        full,
        "the seven start again"
    );
}

#[test]
fn the_soldier_scarab_calls_the_second_maker() {
    let mut tomb = tomb();
    let scarab = spawn_unique(&mut tomb, "05", SOLDIER_SCARAB);
    kill(&mut tomb, scarab);
    assert_eq!(living(&tomb, "godard14_05_02").len(), 7);
}

#[test]
fn the_seer_rooms_first_maker_stands_only_while_the_seer_is_dead() {
    let mut tomb = tomb();
    spawn_scripts::fill_group_named(&mut tomb.world, "godard14_18_01");
    assert_eq!(living(&tomb, "godard14_18_01").len(), 12);
    let first_victim = living(&tomb, "godard14_18_01")[0];
    let (spawn_idx, group_idx, npc_idx) = tomb
        .world
        .objects
        .get_component::<model::npc::Npc>(&first_victim)
        .unwrap()
        .spawn_ref;
    kill(&mut tomb, first_victim);

    let seer = spawn_unique(&mut tomb, "18", SEER_OF_BLOOD);
    assert!(living(&tomb, "godard14_18_01").is_empty());
    // Nor does the one killed before come back.
    crate::game_loop::npc::handle_npc_respawn(&mut tomb.world, spawn_idx, group_idx, npc_idx);
    assert!(living(&tomb, "godard14_18_01").is_empty());

    kill(&mut tomb, seer);
    assert_eq!(living(&tomb, "godard14_18_01").len(), 12);
}
