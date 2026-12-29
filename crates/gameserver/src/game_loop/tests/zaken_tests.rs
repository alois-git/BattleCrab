//! `ai/bosses/Zaken`.

use super::grand_boss_fixtures::*;
use super::*;

use crate::game_loop::npc::minions::add_hate;
use crate::game_loop::quests::{self, QuestCtx};
use crate::scripts::zaken::{self, ZAKEN, ZAKEN_SPAWN};

const CREW: [i32; 4] = [29023, 29024, 29026, 29027];
const PLAYER: i32 = 9992;
const CID: u32 = 1;
const NIGHT: i32 = 0;
const DAY: i32 = 12;
const INSTANT_MOVE: i32 = 4222;
const FACE_OF_DAY: i32 = 4223;
const NIGHT_REGENERATION: i32 = 4227;

fn zaken_world() -> (BossWorld, i32) {
    world_with_boss(ZAKEN, ZAKEN_SPAWN)
}

fn player_near_zaken(world: &mut World) -> UnboundedReceiver<bytes::Bytes> {
    let (x, y, z) = ZAKEN_SPAWN;
    ingame_player(world, CID, PLAYER, x + 50, y, z)
}

fn crew_size(world: &mut World) -> usize {
    CREW.iter().map(|&npc_id| npc_count(world, npc_id)).sum()
}

fn check(world: &mut World, zaken: i32, hour: i32) {
    let mut ctx = QuestCtx::for_npc(world, zaken, "Zaken").unwrap();
    zaken::check(&mut ctx, hour);
}

fn hit_zaken(world: &mut World, zaken: i32, hour: i32) {
    let script = world.quests.by_name("Zaken").unwrap();
    let mut ctx = QuestCtx::new_for_test(world, CID, PLAYER, zaken, script);
    zaken::on_attack_at(&mut ctx, hour);
}

fn stop_cast(world: &mut World, zaken: i32) {
    use crate::model::components::combat::Casting;
    world.objects.remove_component::<Casting>(&zaken);
}

#[test]
fn the_crew_boards_in_seven_waves() {
    let ((mut world, _db, _link), _zaken) = zaken_world();
    let mut sizes = Vec::new();
    for _ in 0..8 {
        advance_ticks(&mut world, 17);
        sizes.push(crew_size(&mut world));
    }
    assert_eq!(sizes, [1, 2, 4, 9, 37, 65, 94, 94]);
}

#[test]
fn a_dead_crew_member_returns_to_its_place_within_90_seconds() {
    let ((mut world, _db, _link), zaken) = zaken_world();
    let _rx = player_near_zaken(&mut world);
    advance_ticks(&mut world, 17 * 8);
    let zombie = npcs_of(&mut world, 29027)[0];
    let place = place_of(&world, zombie);
    let is_back = |world: &mut World| {
        npcs_of(world, 29027)
            .iter()
            .any(|&oid| oid != zombie && place_of(world, oid) == place)
    };

    kill(&mut world, zombie, PLAYER);
    advance_ticks(&mut world, 290);
    assert!(!is_back(&mut world));
    advance_ticks(&mut world, 611);
    assert!(is_back(&mut world));

    let next = npcs_of(&mut world, 29027)[1];
    kill(&mut world, next, PLAYER);
    kill(&mut world, zaken, PLAYER);
    assert!(
        world
            .script_timers
            .keys()
            .all(|(script, ..)| *script != "Zaken"),
        "nobody returns once Zaken is dead"
    );
}

#[test]
fn zaken_changes_his_face_with_the_hour() {
    let ((mut world, _db, _link), zaken) = zaken_world();
    check(&mut world, zaken, DAY);
    assert_eq!(cast_of(&world, zaken), Some((FACE_OF_DAY, zaken)));
    stop_cast(&mut world, zaken);
    check(&mut world, zaken, NIGHT);
    assert_eq!(cast_of(&world, zaken), Some((NIGHT_REGENERATION, zaken)));
}

#[test]
fn at_night_zaken_drops_a_target_after_six_checks() {
    let ((mut world, _db, _link), zaken) = zaken_world();
    let _rx = player_near_zaken(&mut world);
    add_hate(&mut world, zaken, PLAYER, 100.0);

    for _ in 0..5 {
        check(&mut world, zaken, NIGHT);
    }
    assert_eq!(hate_of(&world, zaken, PLAYER), 100.0);
    check(&mut world, zaken, NIGHT);
    assert_eq!(hate_of(&world, zaken, PLAYER), 0.0);
}

#[test]
fn by_day_zaken_wants_to_leave_at_each_quarter_of_his_health() {
    let ((mut world, _db, _link), zaken) = zaken_world();
    let _rx = player_near_zaken(&mut world);
    let wants_to_leave = |world: &mut World, hp_ratio: f64, hour: i32| {
        stop_cast(world, zaken);
        set_hp_ratio(world, zaken, hp_ratio);
        world.force_roll(9);
        hit_zaken(world, zaken, hour);
        world.clear_forced_rolls();
        cast_of(world, zaken).is_some_and(|(skill, _)| skill == INSTANT_MOVE)
    };

    assert!(!wants_to_leave(&mut world, 0.8, DAY));
    assert!(!wants_to_leave(&mut world, 0.7, NIGHT));
    assert!(wants_to_leave(&mut world, 0.7, DAY));
    assert!(!wants_to_leave(&mut world, 0.7, DAY));
    assert!(wants_to_leave(&mut world, 0.4, DAY));
    assert!(wants_to_leave(&mut world, 0.2, DAY));
    assert!(!wants_to_leave(&mut world, 0.1, DAY));
}

#[test]
fn zaken_scatters_and_forgets_an_enemy() {
    let ((mut world, _db, _link), zaken) = zaken_world();
    let _rx = player_near_zaken(&mut world);
    add_hate(&mut world, zaken, PLAYER, 100.0);

    world.force_rolls([0, 0]);
    hit_zaken(&mut world, zaken, NIGHT);
    world.clear_forced_rolls();
    assert_eq!(cast_of(&world, zaken), Some((4216, PLAYER)));

    world.force_rolls([0, 0, 0]);
    quests::notify_spell_finished(&mut world, zaken, ZAKEN, 4216, PLAYER);
    let (x, y, _) = place_of(&world, PLAYER);
    assert_eq!((x, y), (53950, 219860));
    assert_eq!(hate_of(&world, zaken, PLAYER), 0.0);
}

#[test]
fn zaken_arrives_where_his_instant_move_takes_him_and_stays_there() {
    let ((mut world, _db, _link), zaken) = zaken_world();
    let _rx = player_near_zaken(&mut world);
    set_hp_ratio(&mut world, zaken, 0.7);
    // No skill, no attack on the target, then the first room.
    world.force_rolls([9, 0, 0, 0]);
    hit_zaken(&mut world, zaken, DAY);
    world.clear_forced_rolls();
    assert_eq!(cast_of(&world, zaken), Some((INSTANT_MOVE, zaken)));

    advance_ticks(&mut world, 100);

    let (x, y, _) = place_of(&world, zaken);
    let from_room = f64::from(x - 53950).hypot(f64::from(y - 219860));
    assert!(from_room < 400.0, "he is at {x} {y}");
}

#[test]
fn the_crew_leaves_when_zaken_dies() {
    let ((mut world, _db, _link), zaken) = zaken_world();
    let _rx = player_near_zaken(&mut world);
    advance_ticks(&mut world, 17 * 8);
    let zombie = npcs_of(&mut world, 29027)[0];
    kill(&mut world, zombie, PLAYER);
    advance_ticks(&mut world, 901);
    assert_eq!(crew_size(&mut world), 94);

    kill(&mut world, zaken, PLAYER);
    assert_eq!(crew_size(&mut world), 0);
}

#[test]
fn a_spell_near_zaken_may_provoke_a_skill() {
    let ((mut world, _db, _link), zaken) = zaken_world();
    let _rx = player_near_zaken(&mut world);
    let _tank_rx = ingame_player(
        &mut world,
        2,
        9993,
        ZAKEN_SPAWN.0,
        ZAKEN_SPAWN.1,
        ZAKEN_SPAWN.2,
    );
    add_hate(&mut world, zaken, 9993, 1_000_000.0);
    const HEAL: i32 = 1011;
    const RANGE_ATTACK: i32 = 4221;
    let mut see_heal = |rolls: [i32; 2]| {
        world.force_rolls(rolls);
        quests::notify_skill_see(&mut world, PLAYER, zaken, ZAKEN, HEAL, false);
        world.clear_forced_rolls();
        cast_of(&world, zaken)
    };
    assert_eq!(see_heal([1, 0]), None);
    assert_eq!(see_heal([0, 8]), Some((RANGE_ATTACK, zaken)));
}

#[test]
fn at_night_zaken_comes_to_a_crew_member_who_is_hit_lightly() {
    let ((mut world, _db, _link), zaken) = zaken_world();
    advance_ticks(&mut world, 17 * 8);
    let _rx = player_near_zaken(&mut world);
    let member = npcs_of(&mut world, CREW[0])[0];
    let place_of_member = place_of(&world, member);
    let mut hit_member = |hour: i32, damage: f64| {
        let script = world.quests.by_name("Zaken").unwrap();
        let mut ctx = QuestCtx::new_for_test(&mut world, CID, PLAYER, member, script);
        ctx.world.force_roll(0);
        zaken::on_crew_attacked_at(&mut ctx, hour, damage);
        world.clear_forced_rolls();
        cast_of(&world, zaken)
    };
    assert_eq!(hit_member(DAY, 5.0), None);
    assert_eq!(hit_member(NIGHT, 50.0), None);
    assert_eq!(hit_member(NIGHT, 5.0), Some((INSTANT_MOVE, zaken)));

    advance_ticks(&mut world, 100);
    let (x, y, _) = place_of(&world, zaken);
    let from_member = f64::from(x - place_of_member.0).hypot(f64::from(y - place_of_member.1));
    assert!(from_member < 400.0, "he is at {x} {y}");
}
