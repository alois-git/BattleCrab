//! CT_0 `ai/others/TurekOrcs`, and the script hooks it brought:
//! `onMoveFinished`, `broadcastEvent` / `onEventReceived` and
//! `disableCoreAI` on a hit.

use super::*;

use crate::game_loop::quests;
use crate::model::components::space::Movement;

const FOOTMAN: i32 = 20499;
const SENTINEL: i32 = 20500;
const PLAYER: i32 = 3001;
const SPAWN: (i32, i32, i32) = (-80_000, 150_000, -3000);
/// 300 east of the spawn.
const FLEE: (i32, i32, i32) = (-79_700, 150_000, -3000);

struct Turek {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    _rx: UnboundedReceiver<bytes::Bytes>,
}

fn turek(with_flee_point: bool) -> Turek {
    let (mut world, _db, _link) = quest_test_world();
    for npc_id in [FOOTMAN, SENTINEL] {
        let mut template = crate::data::npc_data::default_template(npc_id);
        template.type_name = "Monster".into();
        template.base_hp_max = 1000.0;
        if with_flee_point {
            for (name, value) in [("fleeX", FLEE.0), ("fleeY", FLEE.1), ("fleeZ", FLEE.2)] {
                template.ai_params.insert(name.into(), value.to_string());
            }
        }
        world.data.npc_data.insert_for_test(template);
    }
    let (x, y, z) = SPAWN;
    let _rx = ingame_player(&mut world, 1, PLAYER, x - 100, y, z);
    Turek {
        world,
        _db,
        _link,
        _rx,
    }
}

fn spawn(turek: &mut Turek, npc_id: i32, (x, y, z): (i32, i32, i32)) -> i32 {
    crate::game_loop::npc::spawn_npc_at(&mut turek.world, npc_id, x, y, z, 0).unwrap()
}

fn var(turek: &Turek, npc: i32, key: &str) -> Option<i32> {
    turek
        .world
        .objects
        .get_component::<model::npc::Npc>(&npc)
        .and_then(|n| n.vars.get(key).copied())
}

fn core_ai_disabled(turek: &Turek, npc: i32) -> bool {
    crate::game_loop::npc::core_ai_disabled(&turek.world, npc)
}

fn intention(turek: &Turek, npc: i32) -> NpcIntention {
    turek
        .world
        .objects
        .get_component::<NpcAi>(&npc)
        .unwrap()
        .intention
}

fn set_hp(turek: &mut Turek, npc: i32, hp: f64) {
    turek
        .world
        .objects
        .get_component_mut::<Vitals>(&npc)
        .unwrap()
        .cur_hp = hp;
}

fn hit(turek: &mut Turek, npc: i32) {
    quests::notify_attack(&mut turek.world, PLAYER, npc, FOOTMAN, None, false);
}

fn walk_until_stopped(turek: &mut Turek, npc: i32) {
    for _ in 0..300 {
        advance_world(&mut turek.world, 1);
        if !turek.world.objects.has_component::<Movement>(&npc) {
            return;
        }
    }
    panic!("never arrived");
}

#[test]
fn a_hurt_orc_flees_warns_its_friends_and_goes_home() {
    let mut turek = turek(true);
    let orc = spawn(&mut turek, FOOTMAN, SPAWN);
    let friend = spawn(&mut turek, SENTINEL, (FLEE.0 + 100, FLEE.1, FLEE.2));

    hit(&mut turek, orc);
    assert_eq!(
        var(&turek, orc, "isHit"),
        Some(1),
        "the first hit only marks it"
    );
    set_hp(&mut turek, orc, 400.0);
    // `getRandom(100) < 10`, then the message.
    turek.world.force_rolls([0, 0]);
    hit(&mut turek, orc);
    assert_eq!(var(&turek, orc, "state"), Some(1));
    assert_eq!(var(&turek, orc, "attacker"), Some(PLAYER));
    assert!(core_ai_disabled(&turek, orc));
    assert_eq!(intention(&turek, orc), NpcIntention::MoveTo);

    walk_until_stopped(&mut turek, orc);
    let pos = *turek.world.objects.get_component::<Position>(&orc).unwrap();
    assert_eq!((pos.x, pos.y), (FLEE.0, FLEE.1));
    assert_eq!(var(&turek, orc, "state"), Some(2));
    assert!(!core_ai_disabled(&turek, orc));
    assert_eq!(var(&turek, friend, "state"), Some(3), "warned");
    assert_eq!(hate_on(&turek.world, friend, PLAYER), 99_999.0);
    assert_eq!(intention(&turek, friend), NpcIntention::Attack);

    // 15 s later, healed above 70% and not fighting: home.
    set_hp(&mut turek, orc, 800.0);
    advance_world(&mut turek.world, 150);
    assert_eq!(var(&turek, orc, "state"), Some(3));
    assert_eq!(intention(&turek, orc), NpcIntention::MoveTo);
    walk_until_stopped(&mut turek, orc);
    assert_eq!(var(&turek, orc, "state"), None, "home again");
}

#[test]
fn a_warning_reaches_the_listening_orcs_within_400() {
    let mut turek = turek(false);
    let sender = spawn(&mut turek, FOOTMAN, SPAWN);
    let near = spawn(&mut turek, SENTINEL, (SPAWN.0 + 300, SPAWN.1, SPAWN.2));
    let far = spawn(&mut turek, SENTINEL, (SPAWN.0 + 500, SPAWN.1, SPAWN.2));
    quests::dispatch::broadcast_event(&mut turek.world, sender, "WARNING", 400, PLAYER);
    assert_eq!(var(&turek, near, "state"), Some(3));
    assert_eq!(var(&turek, far, "state"), None);
    assert_eq!(var(&turek, sender, "state"), None, "not to itself");

    // A warning about nobody does nothing.
    let other = spawn(&mut turek, SENTINEL, (SPAWN.0 - 300, SPAWN.1, SPAWN.2));
    quests::dispatch::broadcast_event(&mut turek.world, sender, "WARNING", 400, 0);
    assert_eq!(var(&turek, other, "state"), None);
}

/// No CT_0 template or spawn sets `fleeX`/`fleeY`/`fleeZ`.
#[test]
fn without_a_flee_point_the_orcs_never_flee() {
    let mut turek = turek(false);
    let orc = spawn(&mut turek, FOOTMAN, SPAWN);
    hit(&mut turek, orc);
    set_hp(&mut turek, orc, 400.0);
    turek.world.force_rolls([0, 0]);
    hit(&mut turek, orc);
    turek.world.clear_forced_rolls();
    assert_eq!(var(&turek, orc, "state"), None);
    assert!(!core_ai_disabled(&turek, orc));
}

#[test]
fn a_hit_does_not_turn_an_npc_whose_core_ai_is_disabled() {
    let mut turek = turek(false);
    let orc = spawn(&mut turek, SENTINEL, SPAWN);
    turek
        .world
        .objects
        .get_component_mut::<model::npc::Npc>(&orc)
        .unwrap()
        .core_ai_disabled = true;
    combat::npc_receive_damage(&mut turek.world, orc, PLAYER, 10.0, true);
    assert_eq!(intention(&turek, orc), NpcIntention::Active);
    assert!(
        hate_on(&turek.world, orc, PLAYER) > 0.0,
        "the hate still builds"
    );
}
