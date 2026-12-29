//! `ai/bosses/Orfen`.

use super::grand_boss_fixtures::*;
use super::*;

use crate::game_loop::quests;
use crate::scripts::orfen::ORFEN;

const RAIKEL_LEOS: i32 = 29016;
const RIBA_IREN: i32 = 29018;
const NEST: (i32, i32, i32) = (43728, 17220, -4342);
const LAIR: (i32, i32, i32) = (55024, 17368, -5412);
const PARALYSIS: i32 = 4063;
const PLAYER: i32 = 9990;
const CID: u32 = 1;

fn orfen_world() -> (BossWorld, i32) {
    world_with_boss(ORFEN, LAIR)
}

fn player_from_orfen(world: &mut World, distance: i32) -> UnboundedReceiver<bytes::Bytes> {
    let (x, y, z) = LAIR;
    ingame_player(world, CID, PLAYER, x + distance, y, z)
}

fn hit_orfen(world: &mut World, orfen: i32) {
    quests::notify_attack(world, PLAYER, orfen, ORFEN, None, false);
}

#[test]
fn orfen_brings_four_raikel_leos_that_leave_with_her() {
    let ((mut world, _db, _link), orfen) = orfen_world();
    let _rx = player_from_orfen(&mut world, 100);
    assert_eq!(npc_count(&mut world, RAIKEL_LEOS), 4);

    kill(&mut world, orfen, PLAYER);
    advance_ticks(&mut world, 190);
    assert_eq!(npc_count(&mut world, RAIKEL_LEOS), 4);
    advance_ticks(&mut world, 11);
    assert_eq!(npc_count(&mut world, RAIKEL_LEOS), 0);
}

#[test]
fn a_killed_raikel_leos_returns_after_six_minutes_while_orfen_lives() {
    let ((mut world, _db, _link), orfen) = orfen_world();
    let _rx = player_from_orfen(&mut world, 100);
    let minions = npcs_of(&mut world, RAIKEL_LEOS);
    let fell_at = place_of(&world, minions[0]);

    kill(&mut world, minions[0], PLAYER);
    advance_ticks(&mut world, 3590);
    assert_eq!(npc_count(&mut world, RAIKEL_LEOS), 3);
    advance_ticks(&mut world, 11);
    let returned = npcs_of(&mut world, RAIKEL_LEOS)
        .into_iter()
        .find(|oid| !minions.contains(oid))
        .expect("a new one");
    assert_eq!(place_of(&world, returned), fell_at);

    kill(&mut world, returned, PLAYER);
    kill(&mut world, orfen, PLAYER);
    advance_ticks(&mut world, 3700);
    assert_eq!(npc_count(&mut world, RAIKEL_LEOS), 0);
}

#[test]
fn a_raikel_leos_that_strays_is_brought_back() {
    let ((mut world, _db, _link), orfen) = orfen_world();
    let minion = npcs_of(&mut world, RAIKEL_LEOS)[0];
    crate::game_loop::npc::relocate_npc(&mut world, minion, LAIR.0 - 4000, LAIR.1, LAIR.2, 0);

    advance_ticks(&mut world, 101);

    assert_eq!(place_of(&world, minion), place_of(&world, orfen));
}

#[test]
fn an_attacker_at_middle_range_is_pulled_and_paralyzed() {
    let ((mut world, _db, _link), orfen) = orfen_world();
    let mut rx = player_from_orfen(&mut world, 600);
    drain(&mut rx);

    world.force_rolls([1, 99]);
    hit_orfen(&mut world, orfen);
    assert_eq!(place_of(&world, PLAYER).0, LAIR.0 + 600, "9 of 10 hits");

    world.force_rolls([0, 1]);
    hit_orfen(&mut world, orfen);
    assert_eq!(place_of(&world, PLAYER).0, LAIR.0);
    assert_eq!(cast_of(&world, orfen), Some((PARALYSIS, PLAYER)));
    assert_eq!(drain_count(&mut rx, server_packets::opcodes::NPC_SAY), 1);
}

#[test]
fn an_attacker_close_by_or_far_away_is_not_pulled() {
    for distance in [200, 1100] {
        let ((mut world, _db, _link), orfen) = orfen_world();
        let _rx = player_from_orfen(&mut world, distance);
        world.force_roll(0);
        hit_orfen(&mut world, orfen);
        assert_eq!(place_of(&world, PLAYER).0, LAIR.0 + distance);
    }
}

/// 1 hit in 5 makes her paralyze everyone within 200 around herself.
#[test]
fn orfen_paralyzes_the_players_around_her() {
    const AREA_PARALYSIS: i32 = 4064;
    let ((mut world, _db, _link), orfen) = orfen_world();
    let _rx = player_from_orfen(&mut world, 150);
    let skill = world.data.skill_data.get(AREA_PARALYSIS, 1).unwrap();
    let always_lands = Skill {
        activate_rate: -1,
        ..skill.clone()
    };
    world.data.skill_data.insert_for_test(always_lands);

    world.force_roll(20);
    hit_orfen(&mut world, orfen);
    assert_eq!(cast_of(&world, orfen), None);
    world.force_roll(19);
    hit_orfen(&mut world, orfen);
    assert_eq!(cast_of(&world, orfen), Some((AREA_PARALYSIS, orfen)));

    advance_ticks(&mut world, 60);
    let is_paralyzed = |oid: i32| crate::game_loop::abnormal::has_buff(&world, oid, AREA_PARALYSIS);
    assert!(is_paralyzed(PLAYER));
    assert!(!is_paralyzed(orfen));
}

#[test]
fn a_good_skill_near_orfen_gets_the_caster_pulled() {
    let ((mut world, _db, _link), orfen) = orfen_world();
    let _rx = player_from_orfen(&mut world, 200);
    const HEAL: i32 = 1011;
    const WIND_STRIKE: i32 = 1177;

    world.force_roll(0);
    quests::notify_skill_see(&mut world, PLAYER, orfen, ORFEN, WIND_STRIKE, true);
    assert_eq!(place_of(&world, PLAYER).0, LAIR.0 + 200);

    quests::notify_skill_see(&mut world, PLAYER, orfen, ORFEN, HEAL, false);
    assert_eq!(place_of(&world, PLAYER).0, LAIR.0);
    assert_eq!(cast_of(&world, orfen), Some((PARALYSIS, PLAYER)));
}

#[test]
fn a_wounded_orfen_flees_to_her_nest_until_she_is_healed() {
    let ((mut world, _db, _link), orfen) = orfen_world();
    let _rx = player_from_orfen(&mut world, 100);

    set_hp_ratio(&mut world, orfen, 0.6);
    hit_orfen(&mut world, orfen);
    assert_eq!(place_of(&world, orfen), LAIR);

    set_hp_ratio(&mut world, orfen, 0.4);
    hit_orfen(&mut world, orfen);
    assert_eq!(place_of(&world, orfen), NEST);

    advance_ticks(&mut world, 101);
    assert_eq!(place_of(&world, orfen).0, NEST.0, "still wounded");

    set_hp_ratio(&mut world, orfen, 1.0);
    advance_ticks(&mut world, 101);
    assert!(
        place_of(&world, orfen).0 > 53000,
        "back in one of her lairs"
    );
}

fn add_riba_iren(world: &mut World) -> i32 {
    let riba = NPC_OID + 5000;
    add_test_npc(
        world,
        riba,
        RIBA_IREN,
        "Monster",
        49,
        LAIR.0 + 100,
        LAIR.1,
        LAIR.2,
    );
    world
        .objects
        .get_component_mut::<Vitals>(&riba)
        .unwrap()
        .cur_mp = 1000.0;
    riba
}

#[test]
fn riba_iren_heals_a_badly_wounded_orfen() {
    let ((mut world, _db, _link), orfen) = orfen_world();
    let _rx = player_from_orfen(&mut world, 100);
    let riba = add_riba_iren(&mut world);
    let call = |world: &mut World, roll: i32| {
        world.force_roll(roll);
        quests::notify_faction_call(world, riba, orfen, PLAYER, false);
        world.clear_forced_rolls();
        cast_of(world, riba)
    };

    set_hp_ratio(&mut world, orfen, 0.6);
    assert_eq!(call(&mut world, 0), None);
    set_hp_ratio(&mut world, orfen, 0.4);
    assert_eq!(call(&mut world, 9), None);
    assert_eq!(call(&mut world, 8), Some((4516, orfen)));
}

#[test]
fn orfen_does_not_flee_before_she_has_lost_half_her_health() {
    let ((mut world, _db, _link), orfen) = orfen_world();
    let _rx = player_from_orfen(&mut world, 100);
    set_hp_ratio(&mut world, orfen, 0.51);
    let max_hp = world
        .objects
        .get_component::<Vitals>(&orfen)
        .unwrap()
        .max_hp;
    let tenth_of_her_health = f64::from(max_hp) / 10.0;

    quests::notify_attack_with_damage(
        &mut world,
        PLAYER,
        orfen,
        ORFEN,
        None,
        false,
        tenth_of_her_health,
    );
    assert_eq!(place_of(&world, orfen), LAIR);
}

#[test]
fn a_badly_wounded_riba_iren_heals_herself_when_hit() {
    let ((mut world, _db, _link), _orfen) = orfen_world();
    let _rx = player_from_orfen(&mut world, 100);
    let riba = add_riba_iren(&mut world);

    set_hp_ratio(&mut world, riba, 0.6);
    quests::notify_attack(&mut world, PLAYER, riba, RIBA_IREN, None, false);
    assert_eq!(cast_of(&world, riba), None);
    set_hp_ratio(&mut world, riba, 0.4);
    quests::notify_attack(&mut world, PLAYER, riba, RIBA_IREN, None, false);
    assert_eq!(cast_of(&world, riba), Some((4516, riba)));
}
