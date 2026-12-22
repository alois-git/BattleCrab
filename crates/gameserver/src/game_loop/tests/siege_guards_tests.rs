//! CT_0 `ai/others/SiegeGuards`.

use super::*;

use crate::data::zone_data::ZoneData;
use crate::model::npc::AggroList;

const GLUDIO: i32 = 1;
const ADEN: i32 = 5;
const SWORD_GUARD: i32 = 35071;
const ARCHER_GUARD: i32 = 35072;
/// Inside Gludio Castle.
const POST: (i32, i32, i32) = (-18340, 108932, -2496);

const NEUTRAL: i32 = 3001;
const DEFENDER: i32 = 3002;
const DEFENDER_OF_ADEN: i32 = 3003;

struct Siege {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    _rxs: Vec<UnboundedReceiver<bytes::Bytes>>,
}

fn guard_template(npc_id: i32, attack_type: &str) -> crate::data::npc_data::NpcTemplate {
    let mut template = crate::data::npc_data::default_template(npc_id);
    template.type_name = "Defender".into();
    template.aggro_range = 1000;
    template.base_hp_max = 500.0;
    template.base_attack_type = attack_type.into();
    template
}

fn siege() -> Siege {
    let (mut world, _db, _link) = quest_test_world();
    world.data.zone_data = ZoneData::load_from(crate::data::DIST_GAME);
    world.castles = vec![castle_row(GLUDIO, "Gludio")];
    world
        .data
        .npc_data
        .insert_for_test(guard_template(SWORD_GUARD, "SWORD"));
    world
        .data
        .npc_data
        .insert_for_test(guard_template(ARCHER_GUARD, "BOW"));
    Siege {
        world,
        _db,
        _link,
        _rxs: Vec::new(),
    }
}

fn spawn_guard(siege: &mut Siege, npc_id: i32) -> i32 {
    let (x, y, z) = POST;
    crate::game_loop::npc::spawn_npc_at(&mut siege.world, npc_id, x, y, z, 0)
        .expect("the guard spawns")
}

fn arrive(siege: &mut Siege, cid: u32, oid: i32, dx: i32, siege_state: u8, siege_side: i32) {
    let (x, y, z) = POST;
    let rx = ingame_player(&mut siege.world, cid, oid, x + dx, y, z);
    siege._rxs.push(rx);
    if let Some(p) = siege.world.objects.get_component_mut::<Player>(&oid) {
        p.siege_state = siege_state;
        p.siege_side = siege_side;
    }
}

fn hate_of(siege: &Siege, guard: i32, oid: i32) -> Option<f64> {
    siege
        .world
        .objects
        .get_component::<AggroList>(&guard)
        .and_then(|list| list.0.get(&oid))
        .map(|entry| entry.hate)
}

fn run_the_aggro_checks(siege: &mut Siege) {
    crate::game_loop::quests::notify_load(&mut siege.world);
    // The Gludio check starts 100 ms in.
    advance_ticks(&mut siege.world, 2);
}

#[test]
fn guards_stay_at_their_post_and_archers_never_leave_it() {
    let mut siege = siege();
    let sword = spawn_guard(&mut siege, SWORD_GUARD);
    let archer = spawn_guard(&mut siege, ARCHER_GUARD);
    for guard in [sword, archer] {
        let activity = siege
            .world
            .objects
            .get_component::<crate::game_loop::npc::spawn_scripts::SpawnActivity>(&guard);
        assert!(activity.is_some_and(|a| !a.random_walk), "no random walk");
        let npc = siege
            .world
            .objects
            .get_component::<model::npc::Npc>(&guard)
            .unwrap();
        assert_eq!(npc.script_value, GLUDIO, "the guard's castle");
    }
    let immobilized = |guard: i32| {
        siege
            .world
            .objects
            .has_component::<model::components::combat::Immobilized>(&guard)
    };
    assert!(!immobilized(sword));
    assert!(immobilized(archer));
}

#[test]
fn an_idle_guard_picks_the_first_enemy_but_never_a_defender_of_its_castle() {
    let mut siege = siege();
    let guard = spawn_guard(&mut siege, SWORD_GUARD);
    arrive(&mut siege, 2, DEFENDER, 100, 2, GLUDIO);
    run_the_aggro_checks(&mut siege);
    assert_eq!(
        hate_of(&siege, guard, DEFENDER),
        None,
        "a defender of Gludio is a friend"
    );

    arrive(&mut siege, 1, NEUTRAL, 200, 0, 0);
    advance_ticks(&mut siege.world, 30);
    assert_eq!(hate_of(&siege, guard, NEUTRAL), Some(999.0));

    // An engaged guard is left alone.
    arrive(&mut siege, 3, DEFENDER_OF_ADEN, 300, 2, ADEN);
    advance_ticks(&mut siege.world, 30);
    assert_eq!(
        hate_of(&siege, guard, DEFENDER_OF_ADEN),
        None,
        "it already has a target"
    );
}

#[test]
fn a_defender_of_another_castle_earns_no_hate_by_hitting() {
    let mut siege = siege();
    let guard = spawn_guard(&mut siege, SWORD_GUARD);
    arrive(&mut siege, 3, DEFENDER_OF_ADEN, 100, 2, ADEN);
    crate::game_loop::npc::minions::add_hate(&mut siege.world, guard, DEFENDER_OF_ADEN, 50.0);
    crate::game_loop::quests::notify_attack(
        &mut siege.world,
        DEFENDER_OF_ADEN,
        guard,
        SWORD_GUARD,
        None,
        false,
    );
    assert_eq!(hate_of(&siege, guard, DEFENDER_OF_ADEN), Some(0.0));

    arrive(&mut siege, 1, NEUTRAL, 200, 0, 0);
    crate::game_loop::npc::minions::add_hate(&mut siege.world, guard, NEUTRAL, 50.0);
    crate::game_loop::quests::notify_attack(
        &mut siege.world,
        NEUTRAL,
        guard,
        SWORD_GUARD,
        None,
        false,
    );
    assert_eq!(hate_of(&siege, guard, NEUTRAL), Some(50.0));
}
