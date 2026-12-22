//! CT_0 `ai/areas/PaganTemple/AndreasVanHalter`.

use super::*;

use crate::game_loop::quests;
use model::components::combat::Immobilized;
use model::components::space::Position;

const BOSS: i32 = 29062;
const RITUAL_OFFERING: i32 = 32038;
const ALTAR_GATEKEEPER: i32 = 32051;
const CAMERA_DUMMY: i32 = 13014;
const ROYAL_GUARD_BALCONY: i32 = 22176;
const PLAYER: i32 = 3001;
const ALTAR: (i32, i32, i32) = (-16382, -53450, -10432);
const BOSS_FALLBACK: (i32, i32, i32) = (-16393, -53433, -10439);

struct Temple {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    _rx: UnboundedReceiver<bytes::Bytes>,
    boss: i32,
    guard: i32,
}

fn temple() -> Temple {
    let (mut world, _db, _link) = quest_test_world();
    for (npc_id, type_name) in [
        (BOSS, "RaidBoss"),
        (ROYAL_GUARD_BALCONY, "Monster"),
        (RITUAL_OFFERING, "Folk"),
        (ALTAR_GATEKEEPER, "Folk"),
        (CAMERA_DUMMY, "Folk"),
    ] {
        let mut template = crate::data::npc_data::default_template(npc_id);
        template.type_name = type_name.into();
        template.base_hp_max = 1000.0;
        world.data.npc_data.insert_for_test(template);
    }
    let (x, y, z) = ALTAR;
    let boss = crate::game_loop::npc::spawn_npc_at(&mut world, BOSS, x, y, z, 0).unwrap();
    let guard = crate::game_loop::npc::spawn_npc_at(
        &mut world,
        ROYAL_GUARD_BALCONY,
        x + 500,
        y - 600,
        z - 150,
        0,
    )
    .unwrap();
    let _rx = ingame_player(&mut world, 1, PLAYER, x + 100, y, z);
    Temple {
        world,
        _db,
        _link,
        _rx,
        boss,
        guard,
    }
}

fn kill_balcony_guards(temple: &mut Temple, kills: u32) {
    for _ in 0..kills {
        quests::notify_kill(
            &mut temple.world,
            PLAYER,
            temple.guard,
            ROYAL_GUARD_BALCONY,
            false,
        );
    }
}

fn count(temple: &Temple, npc_id: i32) -> usize {
    temple.world.npcs_by_id.get(&npc_id).map_or(0, Vec::len)
}

#[test]
fn sixteen_fallen_balcony_guards_start_the_ritual() {
    let mut temple = temple();
    kill_balcony_guards(&mut temple, 15);
    assert_eq!(count(&temple, RITUAL_OFFERING), 0);
    kill_balcony_guards(&mut temple, 1);
    assert_eq!(count(&temple, ALTAR_GATEKEEPER), 4);
    assert_eq!(count(&temple, RITUAL_OFFERING), 1);
    kill_balcony_guards(&mut temple, 16);
    assert_eq!(
        count(&temple, RITUAL_OFFERING),
        1,
        "only while she is dormant"
    );

    advance_ticks(&mut temple.world, 30);
    assert_eq!(count(&temple, CAMERA_DUMMY), 1);
    assert!(
        temple
            .world
            .objects
            .has_component::<Immobilized>(&temple.boss)
    );
    let heading = temple
        .world
        .objects
        .get_component::<Position>(&temple.boss)
        .unwrap()
        .heading;
    assert_eq!(heading, 16384);

    advance_ticks(&mut temple.world, 6);
    assert_eq!(count(&temple, RITUAL_OFFERING), 0, "the offering is gone");
    advance_ticks(&mut temple.world, 94 + 50 + 60);
    assert!(
        !temple
            .world
            .objects
            .has_component::<Immobilized>(&temple.boss),
        "the fight begins"
    );
    assert_eq!(count(&temple, CAMERA_DUMMY), 0);
}

#[test]
fn her_death_clears_the_altar() {
    let mut temple = temple();
    kill_balcony_guards(&mut temple, 16);
    assert_eq!(count(&temple, ALTAR_GATEKEEPER), 4);
    temple
        .world
        .objects
        .get_component_mut::<model::components::stats::Vitals>(&temple.boss)
        .unwrap()
        .dead = true;
    quests::notify_kill(&mut temple.world, PLAYER, temple.boss, BOSS, false);
    assert_eq!(count(&temple, ALTAR_GATEKEEPER), 0);
    assert_eq!(count(&temple, RITUAL_OFFERING), 0);
}

#[test]
fn she_is_pulled_back_when_dragged_off_the_altar() {
    let mut temple = temple();
    temple
        .world
        .objects
        .get_component_mut::<Position>(&temple.boss)
        .unwrap()
        .z = -10594;
    quests::notify_attack(&mut temple.world, PLAYER, temple.boss, BOSS, None, false);
    let pos = temple
        .world
        .objects
        .get_component::<Position>(&temple.boss)
        .unwrap();
    assert_eq!((pos.x, pos.y, pos.z), BOSS_FALLBACK);
}
