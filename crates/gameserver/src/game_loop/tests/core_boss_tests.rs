//! `ai/bosses/Core`.

use super::*;

use crate::game_loop::grand_boss::{self, ALIVE, DEAD};
use crate::game_loop::npc::minions;
use crate::game_loop::quests;
use crate::scripts::core_boss::{CORE, CORE_SPAWN};

const DEATH_KNIGHT: i32 = 29007;
const DOOM_WRAITH: i32 = 29008;
const SUSCEPTOR: i32 = 29011;
const TELEPORT_CUBE: i32 = 899099;
const PLAYER: i32 = 9980;
const CID: u32 = 1;

fn core_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, link) = quest_test_world();
    let real_npcs = crate::data::NpcData::load_from(crate::data::DIST_GAME);
    for npc_id in [CORE, DEATH_KNIGHT, DOOM_WRAITH, SUSCEPTOR, TELEPORT_CUBE] {
        let template = real_npcs.get(npc_id).expect("in the datapack").clone();
        world.data.npc_data.insert_for_test(template);
    }
    let (loc_x, loc_y, loc_z) = CORE_SPAWN;
    world.grand_bosses.insert(
        CORE,
        model::grand_boss::GrandBoss {
            boss_id: CORE,
            loc_x,
            loc_y,
            loc_z,
            heading: 0,
            respawn_time: 0,
            current_hp: 0.0,
            current_mp: 0.0,
            status: ALIVE,
        },
    );
    (world, db, link)
}

fn spawn_core(world: &mut World) -> i32 {
    grand_boss::resolve_at_boot(world);
    find_npc_object_id(world, CORE).expect("Core spawned")
}

fn player_at_core(world: &mut World) -> UnboundedReceiver<bytes::Bytes> {
    let (x, y, z) = CORE_SPAWN;
    ingame_player(world, CID, PLAYER, x, y + 100, z)
}

fn lines_said(rx: &mut UnboundedReceiver<bytes::Bytes>) -> usize {
    drain_count(rx, server_packets::opcodes::NPC_SAY)
}

#[test]
fn core_cannot_move_and_comes_with_its_17_minions() {
    let (mut world, _db, _link) = core_world();
    let core = spawn_core(&mut world);

    assert!(abnormal::is_movement_disabled(&world, core));
    assert!(!abnormal::is_control_blocked(&world, core), "but it fights");
    let minions = [DEATH_KNIGHT, DOOM_WRAITH, SUSCEPTOR].map(|id| npc_count(&mut world, id));
    assert_eq!(minions, [10, 3, 4]);
}

#[test]
fn a_minion_that_left_the_room_is_brought_back() {
    let (mut world, _db, _link) = core_world();
    let core = spawn_core(&mut world);
    let pack = minions::live_pack(&world, core);
    let (runaway, stayed) = (pack[0], pack[1]);
    let outside = (17726, 112_000, -6480);
    let inside = (18000, 109_500, -6480);
    for (minion, place) in [(runaway, outside), (stayed, inside)] {
        crate::game_loop::npc::relocate_npc(&mut world, minion, place.0, place.1, place.2, 0);
    }
    world
        .objects
        .get_component_mut::<model::npc::AggroList>(&runaway)
        .unwrap()
        .0
        .entry(PLAYER)
        .or_default()
        .hate = 10.0;

    advance_ticks(&mut world, 101);

    let place = |oid: i32| crate::game_loop::space::position::pos_of(&world, oid).unwrap();
    let (x, y, _) = place(runaway);
    assert!((x - CORE_SPAWN.0).abs() <= 100 && (y - CORE_SPAWN.1).abs() <= 100);
    let hated = &world
        .objects
        .get_component::<model::npc::AggroList>(&runaway)
        .unwrap()
        .0;
    assert!(hated.is_empty());
    assert_eq!(place(stayed), inside);
}

#[test]
fn core_greets_its_first_attacker_and_rarely_taunts_after_that() {
    let (mut world, _db, _link) = core_world();
    let core = spawn_core(&mut world);
    let mut rx = player_at_core(&mut world);
    let mut lines_after_hit = |world: &mut World, roll: i32| {
        drain(&mut rx);
        world.force_roll(roll);
        quests::notify_attack(world, PLAYER, core, CORE, None, false);
        world.clear_forced_rolls();
        lines_said(&mut rx)
    };

    assert_eq!(lines_after_hit(&mut world, 50), 2);
    assert_eq!(lines_after_hit(&mut world, 50), 0);
    assert_eq!(lines_after_hit(&mut world, 0), 1);
}

#[test]
fn the_greeting_is_remembered_across_a_restart_and_forgotten_when_core_dies() {
    let (mut world, mut db_rx, _link) = core_world();
    let core = spawn_core(&mut world);
    let _rx = player_at_core(&mut world);
    drain_db(&mut db_rx);

    quests::notify_attack(&mut world, PLAYER, core, CORE, None, false);
    quests::notify_kill(&mut world, PLAYER, core, CORE, false);

    let stored: Vec<String> = drain_db(&mut db_rx)
        .into_iter()
        .filter_map(|command| match command {
            db::DbCommand::SaveGlobalVariable { var, value } if var == "Core_Attacked" => {
                Some(value)
            }
            _ => None,
        })
        .collect();
    assert_eq!(stored, ["true", "false"]);
}

#[test]
fn the_death_of_core_opens_the_way_out_for_15_minutes() {
    let (mut world, _db, _link) = core_world();
    let core = spawn_core(&mut world);
    let mut rx = player_at_core(&mut world);
    drain(&mut rx);

    crate::game_loop::npc::npc_do_die(&mut world, core, PLAYER);

    assert_eq!(lines_said(&mut rx), 3);
    assert_eq!(world.grand_bosses[&CORE].status, DEAD);
    assert_eq!(
        npc_count(&mut world, DEATH_KNIGHT),
        0,
        "the minions go with Core"
    );
    assert_eq!(npc_count(&mut world, TELEPORT_CUBE), 2);

    let cube = find_npc_object_id(&mut world, TELEPORT_CUBE).unwrap();
    let (x, y, z) = crate::game_loop::space::position::pos_of(&world, cube).unwrap();
    crate::game_loop::death::teleport_player(&mut world, PLAYER, x, y, z);
    let link = format!("npc_{cube}_Script Core TELEPORT ground");
    bypass_from_open_page(&mut world, CID, &link);
    let (x, y, _) = crate::game_loop::space::position::pos_of(&world, PLAYER).unwrap();
    assert_eq!((x, y), (17253, 114232));

    advance_ticks(&mut world, 15 * 60 * 10);
    assert_eq!(npc_count(&mut world, TELEPORT_CUBE), 0);
}

#[test]
fn a_wounded_core_is_stored_and_comes_back_wounded() {
    let (mut world, mut db_rx, _link) = core_world();
    let core = spawn_core(&mut world);
    world
        .objects
        .get_component_mut::<Vitals>(&core)
        .unwrap()
        .cur_hp = 1234.0;
    drain_db(&mut db_rx);

    advance_ticks(&mut world, 5 * 60 * 10);

    let stored_hp = drain_db(&mut db_rx)
        .into_iter()
        .find_map(|command| match command {
            db::DbCommand::StoreGrandBoss { boss } if boss.boss_id == CORE => Some(boss.current_hp),
            _ => None,
        });
    assert!(stored_hp.expect("stored after 5 minutes") >= 1234.0);

    crate::game_loop::npc::despawn_npc_by_oid(&mut world, core);
    world.grand_bosses.get_mut(&CORE).unwrap().current_hp = 1234.0;
    let core = spawn_core(&mut world);
    let vitals = world.objects.get_component::<Vitals>(&core).unwrap();
    assert_eq!(vitals.cur_hp, 1234.0);
}

#[test]
fn a_killed_minion_of_core_returns_after_280_to_319_seconds() {
    let (mut world, _db, _link) = core_world();
    spawn_core(&mut world);
    let _rx = player_at_core(&mut world);
    let minion = npcs_of(&mut world, SUSCEPTOR)[0];
    crate::game_loop::npc::npc_do_die(&mut world, minion, PLAYER);
    let living = |world: &mut World| {
        let minions = npcs_of(world, SUSCEPTOR);
        let is_alive = |oid: &&i32| !crate::game_loop::helpers::is_dead(world, **oid);
        minions.iter().filter(is_alive).count()
    };

    advance_ticks(&mut world, 2790);
    assert_eq!(living(&mut world), 3);
    advance_ticks(&mut world, 410);
    assert_eq!(living(&mut world), 4);
}
