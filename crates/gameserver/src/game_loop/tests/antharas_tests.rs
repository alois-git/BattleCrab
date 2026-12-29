//! `ai/bosses/Antharas`.

use super::grand_boss_fixtures::*;
use super::*;

use crate::game_loop::client::user_commands;
use crate::game_loop::death::teleport_player;
use crate::game_loop::grand_boss;
use crate::game_loop::npc::bosses::common::AdminOrder;
use crate::game_loop::npc::{relocate_npc, spawn_npc_at};
use crate::game_loop::quests::{self, QuestCtx};
use crate::model::components::combat::Casting;
use crate::scripts::antharas::{self, ANTHARAS, RESTING_PLACE, status};

const WEAK_ANTHARAS: i32 = 29066;
const NORMAL_ANTHARAS: i32 = 29067;
const BEHEMOTH: i32 = 29069;
const HEART_OF_WARDING: i32 = 13001;
const TELEPORT_CUBE: i32 = 31859;
const PORTAL_STONE: i32 = 3865;

const PLAYER: i32 = 9992;
const CID: u32 = 1;

const FIGHT_PLACE: (i32, i32, i32) = (181323, 114850, -7623);
const IN_THE_NEST: (i32, i32, i32) = (179700, 114871, -7709);
const FAR_FROM_THE_NEST: (i32, i32, i32) = (147450, 27120, -2208);
const CHEATER_EXIT: (i32, i32) = (80464, 152294);

const TICKS_PER_MINUTE: u64 = 600;
const MOVIE_TICKS: u64 = 260;

/// Rolls that change nothing: the smallest hate, and the target keeps it.
const HATE_AND_TARGET_ROLLS: [i32; 2] = [0, 99];

fn resting_world() -> (BossWorld, i32) {
    let (mut boss_world, antharas) = world_with_boss(ANTHARAS, RESTING_PLACE);
    add_quest_items(&mut boss_world.0, &[(PORTAL_STONE, "Portal Stone", false)]);
    (boss_world, antharas)
}

/// The fight has begun, and a player stands in the nest.
fn fight_world() -> (BossWorld, i32, UnboundedReceiver<bytes::Bytes>) {
    let ((mut world, db, link), _resting) = resting_world();
    let rx = player_at(&mut world, CID, PLAYER, IN_THE_NEST);
    grand_boss::set_status(&mut world, ANTHARAS, status::WAITING);
    antharas::obey_admin(&mut world, AdminOrder::SkipWaiting);
    advance_ticks(&mut world, MOVIE_TICKS);
    let antharas = fighting_antharas(&world);
    ((world, db, link), antharas, rx)
}

fn fighting_antharas(world: &World) -> i32 {
    grand_boss::find_alive(world, WEAK_ANTHARAS).unwrap()
}

fn player_at(
    world: &mut World,
    client_id: u32,
    player: i32,
    (x, y, z): (i32, i32, i32),
) -> UnboundedReceiver<bytes::Bytes> {
    ingame_player(world, client_id, player, x, y, z)
}

fn status_of(world: &World) -> i32 {
    world.grand_bosses[&ANTHARAS].status
}

fn has_timer(world: &World, name: &str) -> bool {
    let mut timers = world.script_timers.keys();
    timers.any(|(script, timer, ..)| *script == "Antharas" && timer == name)
}

fn fire_timer(world: &mut World, antharas: i32, name: &str) {
    let script = world.quests.by_name("Antharas").unwrap();
    let mut ctx = QuestCtx::for_npc(world, antharas, "Antharas").unwrap();
    script.on_timer(&mut ctx, name);
}

fn click(world: &mut World, npc_oid: i32, event: &str) {
    let (x, y, z) = place_of(world, npc_oid);
    teleport_player(world, PLAYER, x, y, z);
    let link = format!("npc_{npc_oid}_Script Antharas {event}");
    bypass_from_open_page(world, CID, &link);
}

fn hit(world: &mut World, player: i32, antharas: i32, damage: f64) {
    let npc_id = crate::game_loop::npc::npc_id_of(world, antharas).unwrap();
    quests::notify_attack_with_damage(world, player, antharas, npc_id, None, false, damage);
}

fn stop_cast(world: &mut World, antharas: i32) {
    world.objects.remove_component::<Casting>(&antharas);
}

/// What Antharas casts next, when these are the rolls of his choice.
fn next_cast(world: &mut World, antharas: i32, rolls: &[i32]) -> Option<(i32, i32)> {
    stop_cast(world, antharas);
    world.force_rolls(rolls.iter().copied());
    fire_timer(world, antharas, "MANAGE_SKILL");
    world.clear_forced_rolls();
    cast_of(world, antharas)
}

fn is_near_giran(world: &World, player: i32) -> bool {
    let (x, y, _) = place_of(world, player);
    (79800..80400).contains(&x) && (151200..152300).contains(&y)
}

fn is_in_nest_entrance(world: &World, player: i32) -> bool {
    let (x, y, _) = place_of(world, player);
    (179700..180400).contains(&x) && (113800..115900).contains(&y)
}

fn heart_of_warding(world: &mut World) -> i32 {
    spawn_npc_at(world, HEART_OF_WARDING, 154623, 121134, -3809, 0).unwrap()
}

#[test]
fn the_heart_of_warding_refuses_until_a_portal_stone_can_be_used() {
    let ((mut world, _db, _link), _antharas) = resting_world();
    let mut rx = player_at(&mut world, CID, PLAYER, FAR_FROM_THE_NEST);
    let heart = heart_of_warding(&mut world);
    let mut answer = |world: &mut World, status: i32| {
        grand_boss::set_status(world, ANTHARAS, status);
        drain(&mut rx);
        click(world, heart, "ENTER");
        served_html(&mut rx).unwrap_or_default()
    };

    assert!(answer(&mut world, status::ALIVE).contains("Only those with a Portal Stone"));
    assert!(answer(&mut world, status::WAITING).contains("Only those with a Portal Stone"));
    give_item(&mut world, PLAYER, 7001, PORTAL_STONE, 2);
    assert!(answer(&mut world, status::DEAD).contains("You may not confront Antharas now"));
    assert!(answer(&mut world, status::IN_FIGHT).contains("Some have already entered"));

    assert_eq!(count_of_item(&world, PLAYER, PORTAL_STONE), 2);
    assert!(!is_in_nest_entrance(&world, PLAYER));
}

#[test]
fn antharas_comes_30_minutes_after_the_first_player_enters() {
    let ((mut world, _db, _link), resting) = resting_world();
    let _rx = player_at(&mut world, CID, PLAYER, FAR_FROM_THE_NEST);
    let heart = heart_of_warding(&mut world);
    give_item(&mut world, PLAYER, 7001, PORTAL_STONE, 2);

    click(&mut world, heart, "ENTER");
    assert!(is_in_nest_entrance(&world, PLAYER));
    assert_eq!(count_of_item(&world, PLAYER, PORTAL_STONE), 1);
    assert_eq!(status_of(&world), status::WAITING);

    advance_ticks(&mut world, 10 * TICKS_PER_MINUTE);
    click(&mut world, heart, "ENTER");
    assert!(is_in_nest_entrance(&world, PLAYER));
    assert_eq!(count_of_item(&world, PLAYER, PORTAL_STONE), 0);

    advance_ticks(&mut world, 20 * TICKS_PER_MINUTE - 1);
    assert_eq!(status_of(&world), status::WAITING);
    advance_ticks(&mut world, 1);
    assert_eq!(status_of(&world), status::IN_FIGHT);
    assert!(!world.objects.has_component::<Vitals>(&resting));
    let (x, y, _) = place_of(&world, fighting_antharas(&world));
    assert_eq!((x, y), (FIGHT_PLACE.0, FIGHT_PLACE.1));
}

#[test]
fn a_larger_raid_meets_a_stronger_antharas() {
    let form_against = |player_count: i32| {
        let ((mut world, _db, _link), _resting) = resting_world();
        let _receivers: Vec<_> = (0..player_count)
            .map(|index| player_at(&mut world, index as u32 + 1, 5000 + index, IN_THE_NEST))
            .collect();
        grand_boss::set_status(&mut world, ANTHARAS, status::WAITING);
        antharas::obey_admin(&mut world, AdminOrder::SkipWaiting);
        let form = antharas::current_npc_id(&world);
        assert!(grand_boss::find_alive(&world, form).is_some());
        form
    };
    assert_eq!(form_against(299), 29066);
    assert_eq!(form_against(300), 29067);
    assert_eq!(form_against(400), 29068);
}

/// A wipe, and the next raid comes.
#[test]
fn antharas_regenerates_in_his_second_fight_too() {
    let ((mut world, _db, _link), _first, _rx) = fight_world();
    antharas::obey_admin(&mut world, AdminOrder::AbortFight);
    let (x, y, z) = IN_THE_NEST;
    teleport_player(&mut world, PLAYER, x, y, z);
    grand_boss::set_status(&mut world, ANTHARAS, status::WAITING);
    antharas::obey_admin(&mut world, AdminOrder::SkipWaiting);
    advance_ticks(&mut world, MOVIE_TICKS + 50);
    let antharas = fighting_antharas(&world);
    assert!(crate::game_loop::abnormal::has_buff(&world, antharas, 4125));
    assert!(has_timer(&world, "SET_REGEN"));
}

#[test]
fn antharas_remembers_the_healer_he_sees() {
    const HEALER: i32 = 9002;
    let ((mut world, _db, _link), antharas) = fight_with_attackers(&[(9001, 5.0)]);
    let _rx = player_at(&mut world, 77, HEALER, IN_THE_NEST);
    world.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
    let bishop = 16;
    let healer = world.objects.get_component_mut::<Player>(&HEALER);
    healer.unwrap().class_id = bishop;
    set_hp_ratio(&mut world, antharas, 0.2);
    let script = world.quests.by_name("Antharas").unwrap();
    world.force_rolls([0, 99, 0]);
    stop_cast(&mut world, antharas);
    let mut ctx = QuestCtx::for_npc(&mut world, antharas, "Antharas").unwrap();
    ctx.player = HEALER;
    script.on_creature_see(&mut ctx, HEALER);
    assert_eq!(cast_of(&world, antharas), Some((4110, HEALER)));
}

#[test]
fn the_camera_shows_antharas_before_he_moves() {
    let ((mut world, _db, _link), _resting) = resting_world();
    let mut rx = player_at(&mut world, CID, PLAYER, IN_THE_NEST);
    grand_boss::set_status(&mut world, ANTHARAS, status::WAITING);
    drain(&mut rx);
    antharas::obey_admin(&mut world, AdminOrder::SkipWaiting);
    let antharas = fighting_antharas(&world);
    assert_eq!(sound_names(&drain(&mut rx)), ["BS02_A"]);

    // The first number after the object id: the camera force, or the action.
    let mut camera = Vec::new();
    let mut actions = Vec::new();
    for tick in 1..MOVIE_TICKS {
        advance_ticks(&mut world, 1);
        for packet in drain(&mut rx) {
            let shown = |opcode| is_for(&packet, opcode, antharas);
            let first_number = || i32::from_le_bytes(packet[5..9].try_into().unwrap());
            if shown(server_packets::opcodes::SPECIAL_CAMERA) {
                camera.push((tick, first_number()));
            } else if shown(server_packets::opcodes::SOCIAL_ACTION) {
                actions.push((tick, first_number()));
            }
        }
    }
    assert_eq!(
        camera,
        [(1, 700), (31, 700), (131, 3700), (133, 1100), (241, 1100)]
    );
    assert_eq!(actions, [(131, 1), (183, 2)]);
    let (x, y, _) = place_of(&world, antharas);
    assert_eq!((x, y), (FIGHT_PLACE.0, FIGHT_PLACE.1));
    assert!(!has_timer(&world, "CHECK_ATTACK"));

    advance_world(&mut world, 20);
    assert!(place_of(&world, antharas).0 < FIGHT_PLACE.0, "he walks");
    assert!(has_timer(&world, "CHECK_ATTACK") && has_timer(&world, "SPAWN_MINION"));
}

#[test]
fn antharas_mocks_a_hero() {
    let is_mocked = |is_hero: bool, recognizes_hero: bool| {
        let ((mut world, _db, _link), antharas, mut rx) = fight_world();
        world.cfg.grand_boss.antharas_recognizes_hero = recognizes_hero;
        let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
        player.is_hero = is_hero;
        drain(&mut rx);
        fire_timer(&mut world, antharas, "START_MOVE");
        let message = server_packets::opcodes::EX_SHOW_SCREEN_MESSAGE;
        drain(&mut rx).iter().any(|packet| is_ex(packet, message))
    };
    assert!(is_mocked(true, true));
    assert!(!is_mocked(false, true));
    assert!(!is_mocked(true, false));
}

#[test]
fn the_skills_depend_on_health_and_on_where_the_target_stands() {
    const EAST: i32 = 300;
    const WEST: i32 = -300;
    // Rolls: [mouth below 25 %], tail, [curse below 50 %], [jump below 75 %],
    // meteor, breath, stronger attack (0 is yes), fear, which fear.
    let cases: [(f64, i32, &[i32], i32); 19] = [
        (1.0, EAST, &[99, 2], 5093),
        (1.0, EAST, &[0, 2], 5093),
        (1.0, EAST, &[99, 3, 5], 4111),
        (1.0, EAST, &[99, 3, 6, 0], 4112),
        (1.0, EAST, &[99, 3, 6, 1, 4, 0], 4108),
        (1.0, EAST, &[99, 3, 6, 1, 4, 1], 5092),
        (1.0, EAST, &[99, 3, 6, 1, 5], 4113),
        (1.0, WEST, &[79], 4107),
        (0.7, EAST, &[99, 9], 4106),
        (0.7, EAST, &[99, 10, 4], 5093),
        (0.7, EAST, &[99, 10, 5, 5], 4111),
        (0.4, EAST, &[99, 0, 9], 4106),
        (0.4, EAST, &[99, 99, 99, 6], 5093),
        (0.4, WEST, &[99, 39], 4109),
        (0.4, WEST, &[99, 40, 9], 4106),
        (0.2, EAST, &[29], 4110),
        (0.2, WEST, &[30, 79], 4107),
        (0.2, WEST, &[30, 80, 39], 4109),
        (0.2, EAST, &[30, 99, 99, 99, 9], 5093),
    ];
    let cast_on_himself = [4106, 4107, 4109];
    for (health, offset, skill_rolls, expected) in cases {
        let ((mut world, _db, _link), antharas, _rx) = fight_world();
        let (x, y, z) = IN_THE_NEST;
        relocate_npc(&mut world, antharas, x - offset, y, z, 0);
        set_hp_ratio(&mut world, antharas, health);
        stop_cast(&mut world, antharas);

        world.force_rolls(HATE_AND_TARGET_ROLLS);
        world.force_rolls(skill_rolls.iter().copied());
        hit(&mut world, PLAYER, antharas, 10.0);

        let target = if cast_on_himself.contains(&expected) {
            antharas
        } else {
            PLAYER
        };
        assert_eq!(
            cast_of(&world, antharas),
            Some((expected, target)),
            "at {health} of his health, rolls {skill_rolls:?}"
        );
    }
}

const NORMAL_ATTACK_ROLLS: [i32; 5] = [99, 99, 99, 1, 99];

fn next_target(world: &mut World, antharas: i32, target_roll: i32) -> Option<i32> {
    let rolls = [&[target_roll], &NORMAL_ATTACK_ROLLS[..]].concat();
    next_cast(world, antharas, &rolls).map(|(_, target)| target)
}

fn set_dead(world: &mut World, player: i32) {
    let vitals = world.objects.get_component_mut::<Vitals>(&player).unwrap();
    vitals.dead = true;
}

/// Each `(player, damage)` hits Antharas once, from near.
fn fight_with_attackers(attackers: &[(i32, f64)]) -> (BossWorld, i32) {
    let ((mut world, db, link), antharas, _rx) = fight_world();
    let (x, y, z) = IN_THE_NEST;
    relocate_npc(&mut world, antharas, x - 300, y, z, 0);
    for (client_id, &(player, damage)) in (CID + 1..).zip(attackers) {
        let _rx = player_at(&mut world, client_id, player, IN_THE_NEST);
        world.force_rolls(HATE_AND_TARGET_ROLLS);
        world.force_rolls(NORMAL_ATTACK_ROLLS);
        stop_cast(&mut world, antharas);
        hit(&mut world, player, antharas, damage);
        world.clear_forced_rolls();
    }
    ((world, db, link), antharas)
}

#[test]
fn antharas_attacks_the_most_dangerous_of_three_attackers() {
    const WEAK: i32 = 9001;
    const STRONG: i32 = 9002;
    const MIDDLE: i32 = 9003;
    const LATE: i32 = 9004;
    let ((mut world, _db, _link), antharas) =
        fight_with_attackers(&[(WEAK, 10.0), (STRONG, 30.0), (MIDDLE, 20.0), (LATE, 5.0)]);

    assert_eq!(next_target(&mut world, antharas, 99), Some(STRONG));
    set_dead(&mut world, STRONG);
    assert_eq!(next_target(&mut world, antharas, 99), Some(MIDDLE));
    let (x, y, z) = FAR_FROM_THE_NEST;
    teleport_player(&mut world, MIDDLE, x, y, z);
    // The late attacker took the place of the weakest one.
    assert_eq!(next_target(&mut world, antharas, 99), Some(LATE));
    set_dead(&mut world, LATE);
    assert_eq!(next_target(&mut world, antharas, 99), None);
}

#[test]
fn seven_times_in_ten_antharas_turns_to_another_attacker() {
    const STRONG: i32 = 9001;
    const WEAK: i32 = 9002;
    let ((mut world, _db, _link), antharas) = fight_with_attackers(&[(STRONG, 30.0), (WEAK, 10.0)]);
    assert_eq!(next_target(&mut world, antharas, 70), Some(STRONG));
    assert_eq!(next_target(&mut world, antharas, 69), Some(STRONG));
    assert_eq!(next_target(&mut world, antharas, 70), Some(WEAK));
}

#[test]
fn who_hits_antharas_before_the_fight_empties_the_nest() {
    const FRIEND: i32 = 9993;
    let ((mut world, _db, _link), antharas) = resting_world();
    let _rx = player_at(&mut world, CID, PLAYER, IN_THE_NEST);
    let _friend_rx = player_at(&mut world, 2, FRIEND, IN_THE_NEST);
    hit(&mut world, PLAYER, antharas, 10.0);
    for player in [PLAYER, FRIEND] {
        let (x, y, _) = place_of(&world, player);
        let (exit_x, exit_y) = CHEATER_EXIT;
        assert!((x - exit_x).abs() <= 100 && (y - exit_y).abs() <= 100);
    }
}

#[test]
fn who_hits_antharas_from_outside_the_nest_is_sent_away() {
    let ((mut world, _db, _link), antharas, _rx) = fight_world();
    hit(&mut world, PLAYER, antharas, 10.0);
    let (x, y, _) = place_of(&world, PLAYER);
    assert_eq!((x, y), (IN_THE_NEST.0, IN_THE_NEST.1));
    let (x, y, z) = FAR_FROM_THE_NEST;
    teleport_player(&mut world, PLAYER, x, y, z);
    hit(&mut world, PLAYER, antharas, 10.0);
    let (x, y, _) = place_of(&world, PLAYER);
    assert_eq!((x, y), CHEATER_EXIT);
}

#[test]
fn the_weaker_antharas_is_the_stronger_he_regenerates() {
    let ((mut world, _db, _link), antharas) = resting_world();
    for (health, skill) in [(0.75, 4125), (0.74, 4239), (0.49, 4240), (0.24, 4241)] {
        stop_cast(&mut world, antharas);
        set_hp_ratio(&mut world, antharas, health);
        fire_timer(&mut world, antharas, "SET_REGEN");
        assert_eq!(cast_of(&world, antharas), Some((skill, antharas)));
    }
    assert!(has_timer(&world, "SET_REGEN"));
}

#[test]
fn below_half_of_his_health_a_behemoth_comes_every_4_hours() {
    let ((mut world, _db, _link), antharas, _rx) = fight_world();
    let mut behemoths_after = |health: f64, minutes: u64| {
        world.tick += minutes * TICKS_PER_MINUTE;
        set_hp_ratio(&mut world, antharas, health);
        fire_timer(&mut world, antharas, "SPAWN_MINION");
        npc_count(&mut world, BEHEMOTH)
    };
    assert_eq!(behemoths_after(0.5, 0), 0);
    assert_eq!(behemoths_after(0.49, 0), 1);
    assert_eq!(behemoths_after(0.49, 239), 1);
    assert_eq!(behemoths_after(0.49, 1), 2);
}

#[test]
fn the_raid_is_sent_away_after_15_minutes_without_an_attack() {
    let ((mut world, _db, _link), antharas, _rx) = fight_world();
    set_hp_ratio(&mut world, antharas, 0.4);
    fire_timer(&mut world, antharas, "SPAWN_MINION");
    hit(&mut world, PLAYER, antharas, 10.0);

    world.tick += 15 * TICKS_PER_MINUTE;
    fire_timer(&mut world, antharas, "CHECK_ATTACK");
    assert_eq!(status_of(&world), status::IN_FIGHT);

    world.tick += 1;
    fire_timer(&mut world, antharas, "CHECK_ATTACK");
    assert_eq!(status_of(&world), status::ALIVE);
    assert!(is_near_giran(&world, PLAYER));
    assert_eq!(npc_count(&mut world, BEHEMOTH), 0);
    assert_eq!(grand_boss::find_alive(&world, WEAK_ANTHARAS), None);
    let resting = grand_boss::find_alive(&world, ANTHARAS).unwrap();
    let (x, y, _) = place_of(&world, resting);
    assert_eq!((x, y), (RESTING_PLACE.0, RESTING_PLACE.1));
    for timer in ["CHECK_ATTACK", "SPAWN_MINION", "SET_REGEN"] {
        assert!(!has_timer(&world, timer), "{timer} goes on");
    }
}

#[test]
fn the_death_of_antharas_opens_the_way_out_for_15_minutes() {
    let ((mut world, _db, _link), antharas, mut rx) = fight_world();
    let _other_rx = player_at(&mut world, 2, 9993, IN_THE_NEST);
    set_hp_ratio(&mut world, antharas, 0.4);
    fire_timer(&mut world, antharas, "SPAWN_MINION");
    drain(&mut rx);

    kill(&mut world, antharas, PLAYER);

    let packets = drain(&mut rx);
    assert!(sound_names(&packets).contains(&"BS01_D".to_string()));
    let camera = server_packets::opcodes::SPECIAL_CAMERA;
    assert!(packets.iter().any(|p| is_for(p, camera, antharas)));
    assert_eq!(status_of(&world), status::DEAD);
    assert_eq!(npc_count(&mut world, BEHEMOTH), 0);
    for timer in ["CHECK_ATTACK", "SPAWN_MINION", "SET_REGEN"] {
        assert!(!has_timer(&world, timer), "{timer} goes on");
    }

    let cube = npcs_of(&mut world, TELEPORT_CUBE)[0];
    click(&mut world, cube, "EXIT");
    assert!(is_near_giran(&world, PLAYER));

    advance_ticks(&mut world, 15 * TICKS_PER_MINUTE - 1);
    assert!(!is_near_giran(&world, 9993));
    advance_ticks(&mut world, 2);
    assert!(is_near_giran(&world, 9993));
    assert_eq!(npc_count(&mut world, TELEPORT_CUBE), 0);
}

#[test]
fn nobody_escapes_from_the_nest_during_the_fight() {
    const UNSTUCK: i32 = 52;
    let is_escaping = |world: &mut World| {
        user_commands::handle_bypass_user_cmd(world, CID, &user_cmd_body(UNSTUCK));
        cast_of(world, PLAYER).is_some()
    };
    let ((mut world, _db, _link), _antharas, _rx) = fight_world();
    let vitals = world.objects.get_component_mut::<Vitals>(&PLAYER).unwrap();
    vitals.cur_hp = 100.0;

    assert!(!is_escaping(&mut world));
    antharas::obey_admin(&mut world, AdminOrder::AbortFight);
    let (x, y, z) = IN_THE_NEST;
    teleport_player(&mut world, PLAYER, x, y, z);
    assert!(is_escaping(&mut world));

    let ((world, _db, _link), _antharas, _rx) = fight_world();
    assert!(antharas::is_locked_in_nest(&world, PLAYER));
}

#[test]
fn antharas_obeys_a_gm_only_at_the_right_moment() {
    use AdminOrder::*;
    let ((mut world, _db, _link), _resting) = resting_world();
    let _rx = player_at(&mut world, CID, PLAYER, IN_THE_NEST);
    world.data.admin = crate::data::AdminData::load_from(crate::data::DIST_GAME);
    let _gm_rx = ingame_player_access(&mut world, 2, 9993, 100);
    let (x, y, z) = IN_THE_NEST;
    teleport_player(&mut world, 9993, x, y, z);

    for order in [SkipWaiting, Respawn, DespawnMinions, AbortFight] {
        let answer = antharas::obey_admin(&mut world, order);
        assert!(answer.contains("You can't"), "{answer}");
    }

    grand_boss::set_status(&mut world, ANTHARAS, status::WAITING);
    antharas::obey_admin(&mut world, SkipWaiting);
    assert_eq!(status_of(&world), status::IN_FIGHT);
    let antharas = fighting_antharas(&world);
    set_hp_ratio(&mut world, antharas, 0.4);
    fire_timer(&mut world, antharas, "SPAWN_MINION");
    antharas::obey_admin(&mut world, DespawnMinions);
    assert_eq!(npc_count(&mut world, BEHEMOTH), 0);

    antharas::obey_admin(&mut world, AbortFight);
    assert_eq!(status_of(&world), status::ALIVE);
    assert!(is_near_giran(&world, PLAYER));
    assert!(!is_near_giran(&world, 9993), "the GM stays");
}

#[test]
fn a_gm_brings_antharas_back_and_his_next_death_lasts_its_full_time() {
    let ((mut world, _db, _link), antharas, _rx) = fight_world();
    kill(&mut world, antharas, PLAYER);
    antharas::obey_admin(&mut world, AdminOrder::Respawn);
    assert_eq!(status_of(&world), status::ALIVE);
    let second = grand_boss::find_alive(&world, ANTHARAS).unwrap();
    assert_ne!(second, antharas);

    kill(&mut world, second, PLAYER);
    grand_boss::handle_respawn_timer(&mut world, ANTHARAS);
    assert_eq!(
        status_of(&world),
        status::DEAD,
        "the timer of his first death"
    );

    let record = world.grand_bosses.get_mut(&ANTHARAS).unwrap();
    record.respawn_time = commons::util::now_millis();
    grand_boss::handle_respawn_timer(&mut world, ANTHARAS);
    assert_eq!(status_of(&world), status::ALIVE);
}

#[test]
fn a_restart_resumes_what_antharas_was_doing() {
    let boot = |status: i32, respawn_time: i64| {
        let mut record = boss_record(ANTHARAS, IN_THE_NEST);
        record.status = status;
        record.respawn_time = respawn_time;
        record.current_hp = 4242.0;
        let (mut world, _db, _link) = world_booted_with(record);
        let antharas = [ANTHARAS, NORMAL_ANTHARAS]
            .into_iter()
            .find_map(|npc_id| find_npc_object_id(&mut world, npc_id));
        let place = antharas.map(|oid| place_of(&world, oid));
        (world, place.map(|(x, y, _)| (x, y)))
    };
    let resting_place = Some((RESTING_PLACE.0, RESTING_PLACE.1));

    let (world, place) = boot(status::ALIVE, 0);
    assert_eq!(place, resting_place);
    let antharas = grand_boss::find_alive(&world, ANTHARAS).unwrap();
    assert!(
        nvit(&world, antharas).cur_hp > 4242.0,
        "he rests in full health"
    );
    assert!(!has_timer(&world, "SPAWN_ANTHARAS") && !has_timer(&world, "CHECK_ATTACK"));

    let (world, place) = boot(status::WAITING, 0);
    assert_eq!(place, resting_place);
    assert!(has_timer(&world, "SPAWN_ANTHARAS"));

    let (world, place) = boot(status::IN_FIGHT, 0);
    assert_eq!(place, Some((IN_THE_NEST.0, IN_THE_NEST.1)));
    let antharas = grand_boss::find_alive(&world, NORMAL_ANTHARAS).unwrap();
    assert_eq!(nvit(&world, antharas).cur_hp, 4242.0);
    assert!(has_timer(&world, "CHECK_ATTACK") && has_timer(&world, "SPAWN_MINION"));

    let an_hour_from_now = commons::util::now_millis() + 3_600_000;
    let (mut world, place) = boot(status::DEAD, an_hour_from_now);
    assert_eq!(place, None);
    assert_eq!(status_of(&world), status::DEAD);
    grand_boss::handle_grand_boss_respawn(&mut world, ANTHARAS);
    assert_eq!(status_of(&world), status::ALIVE);

    let (world, place) = boot(status::DEAD, 1);
    assert_eq!(place, resting_place);
    assert_eq!(status_of(&world), status::ALIVE);
}
