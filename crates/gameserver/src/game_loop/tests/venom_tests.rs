//! CT_0 `ai/areas/Rune/RuneCastle/Venom`.

use super::*;

use crate::game_loop::quests;
use crate::game_loop::upkeep::global_vars;
use model::components::space::Position;

const RUNE: i32 = 8;
const VENOM: i32 = 29054;
const TELEPORT_CUBE: i32 = 29055;
const DUNGEON_KEEPER: i32 = 35506;
const PLAYER: i32 = 3001;
const DUNGEON: (i32, i32, i32) = (11882, -49216, -3008);
const THRONE: (i32, i32, i32) = (11025, -49152, -537);
const PRISON_ENTRANCE: (i32, i32, i32) = (12589, -49044, -3008);
const ONE_SECOND_TICKS: u64 = 10;

struct Rune {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    rx: UnboundedReceiver<bytes::Bytes>,
}

fn rune(venom_status: i64) -> Rune {
    let (mut world, _db, _link) = quest_test_world();
    world.castles = vec![castle_row(RUNE, "Rune")];
    world.sieges.insert(RUNE, model::siege::Siege::new(RUNE));
    for (npc_id, type_name) in [
        (VENOM, "RaidBoss"),
        (TELEPORT_CUBE, "Folk"),
        (DUNGEON_KEEPER, "Folk"),
    ] {
        let mut template = crate::data::npc_data::default_template(npc_id);
        template.type_name = type_name.into();
        template.base_hp_max = 1000.0;
        world.data.npc_data.insert_for_test(template);
    }
    global_vars::set(&mut world, "VenomStatus", venom_status);
    let rx = ingame_player(&mut world, 1, PLAYER, 11532, -49136, -1087);
    let keeper =
        crate::game_loop::npc::spawn_npc_at(&mut world, DUNGEON_KEEPER, 11532, -49100, -1087, 0);
    assert_eq!(keeper.is_some(), venom_status == 0);
    quests::notify_load(&mut world);
    Rune {
        world,
        _db,
        _link,
        rx,
    }
}

fn venom(rune: &Rune) -> Option<i32> {
    rune.world
        .npcs_by_id
        .get(&VENOM)
        .and_then(|oids| oids.first().copied())
}

fn position(world: &World, oid: i32) -> (i32, i32, i32) {
    let pos = world.objects.get_component::<Position>(&oid).unwrap();
    (pos.x, pos.y, pos.z)
}

fn talk_to_keeper(rune: &mut Rune) -> Option<String> {
    let keeper = rune.world.npcs_by_id[&DUNGEON_KEEPER][0];
    let script = rune.world.quests.by_name("Venom").unwrap();
    let mut ctx =
        quests::QuestCtx::new_for_test(&mut rune.world, 1, PLAYER, keeper, script.clone());
    script.on_talk(&mut ctx)
}

#[test]
fn venom_waits_in_the_dungeon_unless_he_was_killed() {
    let rune = rune(0);
    let venom = venom(&rune).expect("Venom is in his prison");
    assert_eq!(position(&rune.world, venom), DUNGEON);

    let killed = self::rune(1);
    assert_eq!(
        self::venom(&killed),
        None,
        "he stays dead until the siege ends"
    );
}

#[test]
fn massymore_opens_the_prison_the_day_before_the_siege() {
    let mut rune = rune(0);
    let now_ms = rune
        .world
        .quests
        .by_name("Venom")
        .map(|_| ())
        .map_or(0, |_| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as i64
        });
    rune.world.castles[0].siege_date = now_ms + 30 * 3_600_000;
    assert_eq!(talk_to_keeper(&mut rune).as_deref(), Some("35506-02.html"));

    rune.world.castles[0].siege_date = now_ms + 3_600_000;
    assert_eq!(talk_to_keeper(&mut rune), None);
    let (x, y, z) = PRISON_ENTRANCE;
    assert_eq!(position(&rune.world, PLAYER), (x, y, z + 5));
}

#[test]
fn venom_takes_the_throne_when_the_towers_fall_and_goes_back_after_the_siege() {
    let mut rune = rune(0);
    let venom = venom(&rune).unwrap();
    rune.world
        .sieges
        .get_mut(&RUNE)
        .unwrap()
        .control_tower_count = 2;
    quests::notify_castle_siege_start(&mut rune.world, RUNE);
    advance_ticks(&mut rune.world, 30 * ONE_SECOND_TICKS);
    assert_eq!(position(&rune.world, venom), DUNGEON, "two towers stand");

    rune.world
        .sieges
        .get_mut(&RUNE)
        .unwrap()
        .control_tower_count = 1;
    advance_ticks(&mut rune.world, 30 * ONE_SECOND_TICKS);
    assert_eq!(position(&rune.world, venom), THRONE);

    quests::notify_castle_siege_finish(&mut rune.world, RUNE);
    assert_eq!(position(&rune.world, venom), DUNGEON);
}

#[test]
fn killed_venom_leaves_a_cube_and_comes_back_after_the_siege() {
    let mut rune = rune(0);
    let venom = venom(&rune).unwrap();
    rune.world
        .objects
        .get_component_mut::<model::components::stats::Vitals>(&venom)
        .unwrap()
        .dead = true;
    quests::notify_kill(&mut rune.world, PLAYER, venom, VENOM, false);
    assert_eq!(global_vars::get_i64(&rune.world, "VenomStatus", 0), 1);
    let cubes = |rune: &Rune| {
        rune.world
            .npcs_by_id
            .get(&TELEPORT_CUBE)
            .map_or(0, Vec::len)
    };
    assert_eq!(cubes(&rune), 1);
    advance_ticks(&mut rune.world, 120 * ONE_SECOND_TICKS + 1);
    assert_eq!(cubes(&rune), 0, "the cube is gone after two minutes");

    crate::game_loop::npc::despawn_npc_by_oid(&mut rune.world, venom);
    quests::notify_castle_siege_finish(&mut rune.world, RUNE);
    assert_eq!(global_vars::get_i64(&rune.world, "VenomStatus", 1), 0);
    let back = self::venom(&rune).expect("a new Venom");
    assert_eq!(position(&rune.world, back), DUNGEON);
}

#[test]
fn venom_teleport_sends_the_target_around_the_castle() {
    let mut rune = rune(0);
    let venom = venom(&rune).unwrap();
    crate::game_loop::npc::minions::add_hate(&mut rune.world, venom, PLAYER, 100.0);
    rune.world.force_rolls([1, 50, 50]);
    quests::notify_spell_finished(&mut rune.world, venom, VENOM, 4995, PLAYER);
    rune.world.clear_forced_rolls();
    let (x, y, _) = position(&rune.world, PLAYER);
    assert!(
        (x - 14878).abs() <= 100 && (y + 51339).abs() <= 100,
        "near the second place: {x} {y}"
    );
    let hate = rune
        .world
        .objects
        .get_component::<model::npc::AggroList>(&venom)
        .and_then(|list| list.0.get(&PLAYER))
        .map(|e| e.hate);
    assert_eq!(hate.unwrap_or(0.0), 0.0, "he no longer hates the player");
    drain(&mut rune.rx);
}
