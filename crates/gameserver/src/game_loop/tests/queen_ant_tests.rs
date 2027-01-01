//! `ai/bosses/QueenAnt`.

use super::grand_boss_fixtures::*;
use super::*;

use crate::game_loop::quests;
use crate::scripts::queen_ant::{NEST, QUEEN_ANT};

const LARVA: i32 = 29002;
const NURSE_ANT: i32 = 29003;
const GUARD_ANT: i32 = 29004;
const ROYAL_GUARD_ANT: i32 = 29005;
const PLAYER: i32 = 9991;
const CID: u32 = 1;
const SECOND: u64 = 10;

fn queen_world() -> (BossWorld, i32) {
    world_with_boss(QUEEN_ANT, NEST)
}

fn player_in_nest(world: &mut World) -> UnboundedReceiver<bytes::Bytes> {
    let (x, y, z) = NEST;
    ingame_player(world, CID, PLAYER, x + 100, y, z)
}

fn patients_of_nurses(world: &mut World) -> Vec<i32> {
    let nurses = npcs_of(world, NURSE_ANT);
    let casts = nurses.iter().filter_map(|&nurse| cast_of(world, nurse));
    casts.map(|(_, patient)| patient).collect()
}

fn walk_target(world: &World, npc_oid: i32) -> Option<(i32, i32)> {
    let walk = world
        .objects
        .get_component::<model::components::space::Movement>(&npc_oid)?;
    Some((walk.0.dest_x, walk.0.dest_y))
}

fn bring_nurses_to(world: &mut World, (x, y, z): (i32, i32, i32)) {
    for nurse in npcs_of(world, NURSE_ANT) {
        crate::game_loop::npc::relocate_npc(world, nurse, x + 50, y, z, 0);
    }
}

#[test]
fn the_queen_has_nurses_guards_and_a_larva_that_cannot_move_or_die() {
    let ((mut world, _db, _link), _queen) = queen_world();
    assert_eq!(npc_count(&mut world, NURSE_ANT), 3);
    assert_eq!(npc_count(&mut world, ROYAL_GUARD_ANT), 4);

    let larva = find_npc_object_id(&mut world, LARVA).expect("a larva");
    assert_eq!(place_of(&world, larva), (-21600, 179482, -5846));
    assert!(abnormal::is_movement_disabled(&world, larva));
    let flags = world
        .objects
        .get_component::<model::components::player::AdminFlags>(&larva)
        .unwrap();
    assert!(flags.undying);
}

#[test]
fn a_queen_stored_outside_her_nest_wakes_up_in_it() {
    let ((world, _db, _link), queen) = world_with_boss(QUEEN_ANT, (0, 0, 0));
    assert_eq!(place_of(&world, queen), NEST);
}

#[test]
fn a_queen_who_returns_moves_the_players_out_of_her_nest() {
    const BYSTANDER: i32 = 9992;
    for (rolls, outside) in [
        (&[32][..], (-19480, 187344)),
        (&[33, 49], (-17928, 180912)),
        (&[33, 50], (-23808, 182368)),
    ] {
        let ((mut world, _db, _link), queen) = queen_world();
        let _rx = player_in_nest(&mut world);
        let bystander_place = (NEST.0 + 5000, NEST.1, NEST.2);
        let (x, y, z) = bystander_place;
        let _bystander_rx = ingame_player(&mut world, CID + 1, BYSTANDER, x, y, z);
        kill(&mut world, queen, PLAYER);
        assert_eq!(place_of(&world, PLAYER).0, NEST.0 + 100, "still there");

        world.force_rolls(rolls.iter().copied());
        crate::game_loop::grand_boss::handle_grand_boss_respawn(&mut world, QUEEN_ANT);
        world.clear_forced_rolls();

        let (x, y, _) = place_of(&world, PLAYER);
        assert_eq!((x, y), outside);
        assert_eq!(place_of(&world, BYSTANDER), bystander_place);
    }
}

#[test]
fn the_nurses_heal_the_queen_before_the_larva() {
    let ((mut world, _db, _link), queen) = queen_world();
    let _rx = player_in_nest(&mut world);
    let larva = find_npc_object_id(&mut world, LARVA).unwrap();
    bring_nurses_to(&mut world, NEST);

    set_hp_ratio(&mut world, larva, 0.5);
    set_hp_ratio(&mut world, queen, 0.5);
    advance_ticks(&mut world, SECOND + 1);
    assert_eq!(patients_of_nurses(&mut world), [queen; 3]);
}

#[test]
fn the_nurses_heal_the_larva_of_a_healthy_queen() {
    let ((mut world, _db, _link), _queen) = queen_world();
    let _rx = player_in_nest(&mut world);
    let larva = find_npc_object_id(&mut world, LARVA).unwrap();
    let larva_place = place_of(&world, larva);

    set_hp_ratio(&mut world, larva, 0.5);
    advance_ticks(&mut world, SECOND + 1);
    assert_eq!(patients_of_nurses(&mut world), [0; 0], "too far, they walk");
    let nurse = npcs_of(&mut world, NURSE_ANT)[0];
    assert_eq!(
        walk_target(&world, nurse),
        Some((larva_place.0, larva_place.1))
    );

    bring_nurses_to(&mut world, larva_place);
    advance_ticks(&mut world, SECOND);
    assert_eq!(patients_of_nurses(&mut world), [larva; 3]);
}

#[test]
fn a_teleported_npc_stops_walking() {
    let ((mut world, _db, _link), queen) = queen_world();
    crate::game_loop::npc::ai::move_npc_to(&mut world, queen, NEST.0 + 500, NEST.1, NEST.2);
    assert!(walk_target(&world, queen).is_some());
    crate::game_loop::npc::relocate_npc(&mut world, queen, NEST.0, NEST.1, NEST.2, 0);
    assert_eq!(walk_target(&world, queen), None);
}

#[test]
fn a_nurse_only_answers_the_queen_and_the_larva() {
    let ((mut world, _db, _link), queen) = queen_world();
    let _rx = player_in_nest(&mut world);
    bring_nurses_to(&mut world, NEST);
    let nurse = npcs_of(&mut world, NURSE_ANT)[0];
    let guard = npcs_of(&mut world, ROYAL_GUARD_ANT)[0];
    set_hp_ratio(&mut world, guard, 0.5);

    quests::notify_faction_call(&mut world, nurse, guard, PLAYER, false);
    assert_eq!(cast_of(&world, nurse), None);
    quests::notify_faction_call(&mut world, nurse, queen, PLAYER, false);
    assert_eq!(cast_of(&world, nurse), None, "the queen is healthy");

    set_hp_ratio(&mut world, queen, 0.5);
    quests::notify_faction_call(&mut world, nurse, queen, PLAYER, false);
    assert_eq!(cast_of(&world, nurse), Some((4020, queen)));
}

#[test]
fn a_nurse_returns_after_10_seconds_and_a_royal_guard_after_5_minutes() {
    let ((mut world, _db, _link), _queen) = queen_world();
    let _rx = player_in_nest(&mut world);
    let nurse = npcs_of(&mut world, NURSE_ANT)[0];
    let guard = npcs_of(&mut world, ROYAL_GUARD_ANT)[0];
    let alive = |world: &mut World, npc_id: i32| {
        let ants = npcs_of(world, npc_id);
        ants.iter()
            .filter(|&&ant| !crate::game_loop::helpers::is_dead(world, ant))
            .count()
    };

    kill(&mut world, nurse, PLAYER);
    kill(&mut world, guard, PLAYER);
    assert_eq!(alive(&mut world, NURSE_ANT), 2);
    advance_ticks(&mut world, 10 * SECOND + 1);
    assert_eq!(alive(&mut world, NURSE_ANT), 3);
    assert_eq!(alive(&mut world, ROYAL_GUARD_ANT), 3);

    advance_ticks(&mut world, 265 * SECOND);
    assert_eq!(alive(&mut world, ROYAL_GUARD_ANT), 3);
    advance_ticks(&mut world, 45 * SECOND);
    assert_eq!(alive(&mut world, ROYAL_GUARD_ANT), 4);
}

#[test]
fn a_queen_and_a_guard_that_left_the_nest_return() {
    let ((mut world, _db, _link), queen) = queen_world();
    let guard_home = (-21562, 179041, -5846);
    let (x, y, z) = guard_home;
    let guard = crate::game_loop::npc::spawn_npc_at(&mut world, GUARD_ANT, x, y, z, 0).unwrap();
    let outside = (-15_000, 181_594, -5734);
    let _rx = ingame_player(&mut world, CID, PLAYER, outside.0, outside.1, outside.2);
    for ant in [queen, guard] {
        crate::game_loop::npc::relocate_npc(&mut world, ant, outside.0, outside.1, outside.2, 0);
    }

    advance_ticks(&mut world, 5 * SECOND + 5);
    assert_eq!(walk_target(&world, queen), Some((NEST.0, NEST.1)));
    advance_ticks(&mut world, 5 * SECOND);
    assert_eq!(place_of(&world, guard), guard_home);
}

#[test]
fn ants_curse_and_ignore_players_that_are_too_strong() {
    let ((mut world, _db, _link), queen) = queen_world();
    let _rx = player_in_nest(&mut world);
    let notice = |world: &mut World, level: i32| {
        world
            .objects
            .get_component_mut::<Player>(&PLAYER)
            .unwrap()
            .level = level;
        crate::game_loop::npc::minions::add_hate(world, queen, PLAYER, 1.0);
        world.force_roll(0);
        quests::notify_aggro_range_enter(world, queen, QUEEN_ANT, PLAYER);
        world.clear_forced_rolls();
        hate_of(world, queen, PLAYER)
    };

    assert_eq!(notice(&mut world, 48), 1.0);
    assert!(!abnormal::is_blocked_from_actions(&world, PLAYER));
    assert_eq!(notice(&mut world, 49), 0.0);
    assert!(
        abnormal::is_blocked_from_actions(&world, PLAYER),
        "a fighter is paralyzed"
    );
}

const BRANDISH: i32 = 4017;
const STRIKE: i32 = 4018;
const SPRINKLE: i32 = 4019;

/// The skill the queen starts when `victim` is hit from `distance` with these
/// rolls.
fn answer_to_hit(
    victim: i32,
    distance: i32,
    skill_id: Option<i32>,
    rolls: &[i32],
) -> Option<(i32, bool)> {
    let ((mut world, _db, _link), queen) = queen_world();
    let (x, y, z) = NEST;
    let _rx = ingame_player(&mut world, CID, PLAYER, x + distance, y, z);
    let victim_oid = find_npc_object_id(&mut world, victim)
        .or_else(|| crate::game_loop::npc::spawn_npc_at(&mut world, victim, x, y, z, 0))
        .unwrap();
    world.force_rolls(rolls.iter().copied());
    quests::notify_attack_with_damage(&mut world, PLAYER, victim_oid, victim, skill_id, false, 1.0);
    world.clear_forced_rolls();
    cast_of(&world, queen).map(|(skill, target)| (skill, target == queen))
}

#[test]
fn the_queen_answers_hits_with_her_skills() {
    let queen_hit = |distance, rolls: &[i32]| answer_to_hit(QUEEN_ANT, distance, None, rolls);
    assert_eq!(queen_hit(400, &[9, 79]), Some((STRIKE, false)));
    assert_eq!(queen_hit(400, &[9, 80]), Some((SPRINKLE, false)));
    assert_eq!(queen_hit(400, &[10, 99]), None);
    assert_eq!(queen_hit(100, &[4]), Some((BRANDISH, true)));
    assert_eq!(queen_hit(100, &[5, 99]), None);

    assert_eq!(
        answer_to_hit(NURSE_ANT, 400, None, &[4, 0]),
        Some((STRIKE, false))
    );
    assert_eq!(answer_to_hit(NURSE_ANT, 400, None, &[5]), None);
    assert_eq!(
        answer_to_hit(GUARD_ANT, 400, None, &[2, 0]),
        Some((STRIKE, false))
    );
    assert_eq!(answer_to_hit(GUARD_ANT, 400, None, &[3]), None);
}

/// 7 fire spells in 10 bring the queen to the mage, even from far away.
#[test]
fn the_queen_runs_to_a_fire_mage_and_strikes_them() {
    const BLAZE: i32 = 1220;
    let ((mut world, _db, _link), queen) = queen_world();
    let (x, y, z) = NEST;
    let _rx = ingame_player(&mut world, CID, PLAYER, x + 800, y, z);
    world.force_roll(69);
    quests::notify_attack_with_damage(
        &mut world,
        PLAYER,
        queen,
        QUEEN_ANT,
        Some(BLAZE),
        false,
        1.0,
    );
    let mut has_struck = false;
    for _ in 0..80 {
        advance_world(&mut world, 1);
        has_struck |= cast_of(&world, queen) == Some((STRIKE, PLAYER));
    }
    assert!(has_struck);
    assert_eq!(
        answer_to_hit(QUEEN_ANT, 400, Some(BLAZE), &[70, 99, 99]),
        None
    );
}

#[test]
fn the_queen_strikes_a_healer() {
    const HEAL: i32 = 1011;
    const WIND_STRIKE: i32 = 1177;
    let ((mut world, _db, _link), queen) = queen_world();
    let _rx = player_in_nest(&mut world);
    let see = |world: &mut World, skill_id: i32, roll: i32| {
        world.force_roll(roll);
        quests::notify_skill_see(world, PLAYER, queen, QUEEN_ANT, skill_id, false);
        world.clear_forced_rolls();
        cast_of(world, queen)
    };
    assert_eq!(see(&mut world, WIND_STRIKE, 0), None);
    assert_eq!(see(&mut world, HEAL, 15), None);
    assert_eq!(see(&mut world, HEAL, 14), Some((STRIKE, PLAYER)));
}

#[test]
fn the_larva_and_the_escort_leave_with_the_queen() {
    let ((mut world, _db, _link), queen) = queen_world();
    let _rx = player_in_nest(&mut world);

    kill(&mut world, queen, PLAYER);

    for ant in [LARVA, NURSE_ANT, ROYAL_GUARD_ANT] {
        assert_eq!(npc_count(&mut world, ant), 0);
    }
}
