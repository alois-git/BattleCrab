//! `ai/bosses/Baium`.

use super::grand_boss_fixtures::*;
use super::*;

use crate::game_loop::death::teleport_player;
use crate::game_loop::grand_boss;
use crate::game_loop::npc::bosses::common::AdminOrder;
use crate::game_loop::npc::{despawn_npc_by_oid, relocate_npc, spawn_npc_at};
use crate::game_loop::quests::{self, QuestCtx};
use crate::model::components::combat::Casting;
use crate::scripts::baium::{self, BAIUM, status};

const STATUE: i32 = 29025;
const ARCHANGEL: i32 = 29021;
const ANGELIC_VORTEX: i32 = 31862;
const TELEPORT_CUBE: i32 = 31842;
const BLOODED_FABRIC: i32 = 4295;

const PLAYER: i32 = 9992;
const OTHER: i32 = 9993;
const CID: u32 = 1;

const BAIUM_PLACE: (i32, i32, i32) = (116033, 17447, 10107);
const ENTRANCE: (i32, i32, i32) = (114077, 15882, 10078);
const GIFT_PLACE: (i32, i32, i32) = (115910, 17337, 10105);
const FAR_FROM_THE_ROOF: (i32, i32, i32) = (147450, 27120, -2208);

const TICKS_PER_MINUTE: u64 = 600;
/// From the click on the statue until the archangels come.
const AWAKENING_TICKS: u64 = 115 + 73 + 80;

const BAIUM_GIFT: i32 = 4136;
const NORMAL_ATTACK: i32 = 4127;

fn sleeping_world() -> BossWorld {
    let mut boss_world = world_booted_with(boss_record(BAIUM, BAIUM_PLACE));
    let world = &mut boss_world.0;
    add_quest_items(world, &[(BLOODED_FABRIC, "Blooded Fabric", false)]);
    world.data.categories.insert_for_test("CLERIC_GROUP", &[15]);
    boss_world
}

/// A player has woken Baium, and the archangels have come. The player went away
/// for a moment, because Baium's first blow kills.
fn fight_world() -> (BossWorld, i32, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, db, link) = sleeping_world();
    let rx = player_at(&mut world, CID, PLAYER, ENTRANCE);
    let baium = wake_baium(&mut world);
    move_player(&mut world, PLAYER, FAR_FROM_THE_ROOF);
    advance_ticks(&mut world, AWAKENING_TICKS);
    move_player(&mut world, PLAYER, ENTRANCE);
    ((world, db, link), baium, rx)
}

fn wake_baium(world: &mut World) -> i32 {
    let statue = find_npc_object_id(world, STATUE).unwrap();
    click(world, statue, "WAKE_UP");
    grand_boss::find_alive(world, BAIUM).unwrap()
}

fn player_at(
    world: &mut World,
    client_id: u32,
    player: i32,
    (x, y, z): (i32, i32, i32),
) -> UnboundedReceiver<bytes::Bytes> {
    ingame_player(world, client_id, player, x, y, z)
}

fn move_player(world: &mut World, player: i32, (x, y, z): (i32, i32, i32)) {
    teleport_player(world, player, x, y, z);
}

fn status_of(world: &World) -> i32 {
    world.grand_bosses[&BAIUM].status
}

fn has_timer(world: &World, name: &str) -> bool {
    let mut timers = world.script_timers.keys();
    timers.any(|(script, timer, ..)| *script == "Baium" && timer == name)
}

fn fire_timer(world: &mut World, npc: i32, name: &str) {
    let script = world.quests.by_name("Baium").unwrap();
    let mut ctx = QuestCtx::for_npc(world, npc, "Baium").unwrap();
    script.on_timer(&mut ctx, name);
}

fn click(world: &mut World, npc_oid: i32, event: &str) {
    let place = place_of(world, npc_oid);
    move_player(world, PLAYER, place);
    let link = format!("npc_{npc_oid}_Script Baium {event}");
    bypass_from_open_page(world, CID, &link);
}

fn hit(world: &mut World, player: i32, npc: i32, npc_id: i32) {
    quests::notify_attack_with_damage(world, player, npc, npc_id, None, false, 10.0);
}

fn stop_cast(world: &mut World, npc: i32) {
    world.objects.remove_component::<Casting>(&npc);
}

fn remove_archangels(world: &mut World) {
    for archangel in npcs_of(world, ARCHANGEL) {
        despawn_npc_by_oid(world, archangel);
    }
}

fn is_near(world: &World, oid: i32, place: (i32, i32, i32), distance: i32) -> bool {
    let (x, y, _) = place_of(world, oid);
    (x - place.0).abs() <= distance && (y - place.1).abs() <= distance
}

fn is_at_an_exit(world: &World, player: i32) -> bool {
    let exits = [(108784, 16000, 0), (113824, 10448, 0), (115488, 22096, 0)];
    exits.iter().any(|&exit| is_near(world, player, exit, 100))
}

#[test]
fn the_angelic_vortex_leads_to_the_roof_with_a_blooded_fabric() {
    let (mut world, _db, _link) = sleeping_world();
    let mut rx = player_at(&mut world, CID, PLAYER, FAR_FROM_THE_ROOF);
    let vortex = spawn_npc_at(&mut world, ANGELIC_VORTEX, 112624, 14032, 10080, 0).unwrap();
    let mut answer = |world: &mut World, status: i32, event: &str| {
        grand_boss::set_status(world, BAIUM, status);
        drain(&mut rx);
        click(world, vortex, event);
        served_html(&mut rx).unwrap_or_default()
    };

    assert!(answer(&mut world, status::ALIVE, "ENTER").contains("some special object"));
    give_item(&mut world, PLAYER, 7001, BLOODED_FABRIC, 1);
    assert!(answer(&mut world, status::IN_FIGHT, "ENTER").contains("has come alive"));
    assert!(answer(&mut world, status::DEAD, "ENTER").contains("is no longer there"));
    assert!(answer(&mut world, status::DEAD, "31862-04.html").contains("mighty emperor"));
    assert_eq!(count_of_item(&world, PLAYER, BLOODED_FABRIC), 1);

    answer(&mut world, status::ALIVE, "ENTER");
    assert!(is_near(&world, PLAYER, ENTRANCE, 0));
    assert_eq!(count_of_item(&world, PLAYER, BLOODED_FABRIC), 0);
}

#[test]
fn baium_wakes_up_and_strikes_who_woke_him() {
    let (mut world, _db, _link) = sleeping_world();
    let mut rx = player_at(&mut world, CID, PLAYER, ENTRANCE);
    let baium = wake_baium(&mut world);
    assert_eq!(status_of(&world), status::IN_FIGHT);
    assert_eq!(npc_count(&mut world, STATUE), 0);
    move_player(&mut world, PLAYER, ENTRANCE);
    drain(&mut rx);

    let mut poses = Vec::new();
    let mut earthquakes = Vec::new();
    for tick in 1..AWAKENING_TICKS {
        advance_ticks(&mut world, 1);
        for packet in drain(&mut rx) {
            if is_for(&packet, server_packets::opcodes::SOCIAL_ACTION, baium) {
                let pose = i32::from_le_bytes(packet[5..9].try_into().unwrap());
                poses.push((tick, pose));
            } else if packet[0] == server_packets::opcodes::EARTHQUAKE {
                earthquakes.push(tick);
            }
        }
        match tick {
            187 => assert!(is_near(&world, PLAYER, ENTRANCE, 0)),
            188 => {
                assert!(is_near(&world, PLAYER, GIFT_PLACE, 0));
                assert_eq!(cast_of(&world, baium), Some((BAIUM_GIFT, PLAYER)));
            }
            _ => {}
        }
    }
    assert_eq!(poses, [(115, 3), (188, 1)]);
    assert_eq!(earthquakes, [20]);
    assert_eq!(npc_count(&mut world, ARCHANGEL), 0);

    advance_ticks(&mut world, 1);
    assert_eq!(npc_count(&mut world, ARCHANGEL), 5);
}

#[test]
fn another_player_takes_the_blow_when_the_first_one_left() {
    let (mut world, _db, _link) = sleeping_world();
    let _rx = player_at(&mut world, CID, PLAYER, ENTRANCE);
    let _other_rx = player_at(&mut world, 2, OTHER, (115500, 17000, 10078));
    let baium = wake_baium(&mut world);
    move_player(&mut world, PLAYER, FAR_FROM_THE_ROOF);
    advance_ticks(&mut world, 188);
    assert_eq!(cast_of(&world, baium), Some((BAIUM_GIFT, OTHER)));
}

#[test]
fn baium_fights_even_if_nobody_is_left_to_strike() {
    let (mut world, _db, _link) = sleeping_world();
    let _rx = player_at(&mut world, CID, PLAYER, ENTRANCE);
    let baium = wake_baium(&mut world);
    move_player(&mut world, PLAYER, FAR_FROM_THE_ROOF);
    let core_ai_disabled = |world: &World| {
        let npc = world.objects.get_component::<model::npc::Npc>(&baium);
        npc.unwrap().core_ai_disabled
    };
    advance_ticks(&mut world, AWAKENING_TICKS - 1);
    assert!(core_ai_disabled(&world));
    advance_ticks(&mut world, 1);
    assert!(!core_ai_disabled(&world));
    assert_eq!(npc_count(&mut world, ARCHANGEL), 5);
}

#[test]
fn baium_mocks_a_hero() {
    let is_mocked = |is_hero: bool, recognizes_hero: bool| {
        let ((mut world, _db, _link), baium, mut rx) = fight_world();
        world.cfg.grand_boss.baium_recognizes_hero = recognizes_hero;
        let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
        player.is_hero = is_hero;
        drain(&mut rx);
        fire_timer(&mut world, baium, "STRIKE_VICTIM");
        let message = server_packets::opcodes::EX_SHOW_SCREEN_MESSAGE;
        drain(&mut rx).iter().any(|packet| is_ex(packet, message))
    };
    assert!(is_mocked(true, true));
    assert!(!is_mocked(false, true));
    assert!(!is_mocked(true, false));
}

#[test]
fn the_weaker_baium_is_the_more_skills_he_has() {
    let cases: [(f64, &[i32], i32); 9] = [
        (1.0, &[9], 4128),
        (1.0, &[10, 9], 4129),
        (1.0, &[10, 10], NORMAL_ATTACK),
        (0.7, &[9], 4131),
        (0.7, &[10, 9], 4128),
        (0.7, &[10, 10, 10], NORMAL_ATTACK),
        (0.4, &[9], 4130),
        (0.2, &[10, 9], 4131),
        (0.2, &[10, 10, 10, 10], NORMAL_ATTACK),
    ];
    let cast_on_himself = [4128, 4129];
    for (health, skill_rolls, expected) in cases {
        let ((mut world, _db, _link), baium, _rx) = fight_world();
        move_player(&mut world, PLAYER, GIFT_PLACE);
        set_hp_ratio(&mut world, baium, health);
        // The smallest hate, and the target keeps it.
        world.force_rolls([0, 99]);
        world.force_rolls(skill_rolls.iter().copied());
        hit(&mut world, PLAYER, baium, BAIUM);
        let target = if cast_on_himself.contains(&expected) {
            baium
        } else {
            PLAYER
        };
        assert_eq!(
            cast_of(&world, baium),
            Some((expected, target)),
            "at {health} of his health, rolls {skill_rolls:?}"
        );
    }
}

#[test]
fn baium_also_turns_against_the_creatures_he_sees() {
    let first_target = |class_id: i32, health: f64| {
        let ((mut world, _db, _link), baium, _rx) = fight_world();
        remove_archangels(&mut world);
        set_level_class(&mut world, PLAYER, 40, class_id);
        set_hp_ratio(&mut world, baium, health);
        move_player(&mut world, PLAYER, GIFT_PLACE);
        // The player's 4000 hate becomes 10000 when Baium sees them, if they
        // are a healer and he is weak. The other one has 7000.
        world.force_rolls([0, 99, 99, 99, 99, 99, 99]);
        quests::notify_attack_with_damage(&mut world, PLAYER, baium, BAIUM, None, false, 4.0);
        world.clear_forced_rolls();
        let _other_rx = player_at(&mut world, 2, OTHER, GIFT_PLACE);
        world.force_rolls([0, 99, 99, 99, 99, 99, 99]);
        stop_cast(&mut world, baium);
        quests::notify_attack_with_damage(&mut world, OTHER, baium, BAIUM, None, false, 7.0);
        world.clear_forced_rolls();
        stop_cast(&mut world, baium);
        world.force_rolls([0, 99, 99, 99, 99, 99, 99]);
        let script = world.quests.by_name("Baium").unwrap();
        let mut ctx = QuestCtx::new_for_test(&mut world, CID, PLAYER, baium, script.clone());
        script.on_creature_see(&mut ctx, PLAYER);
        world.clear_forced_rolls();
        cast_of(&world, baium).map(|(_, target)| target)
    };
    const FIGHTER: i32 = 0;
    const CLERIC: i32 = 15;
    assert_eq!(first_target(FIGHTER, 0.4), Some(OTHER));
    assert_eq!(first_target(CLERIC, 1.0), Some(OTHER));
    assert_eq!(first_target(CLERIC, 0.4), Some(PLAYER));
}

#[test]
fn an_archangel_attacks_players_first_and_baium_when_there_are_none() {
    let ((mut world, _db, _link), baium, _rx) = fight_world();
    let archangel = npcs_of(&mut world, ARCHANGEL)[0];
    let target_of = |world: &World| {
        let aggro = world
            .objects
            .get_component::<model::npc::AggroList>(&archangel);
        aggro.unwrap().most_hated()
    };

    let place = place_of(&world, archangel);
    move_player(&mut world, PLAYER, place);
    fire_timer(&mut world, archangel, "SELECT_TARGET");
    assert_eq!(target_of(&world), Some(PLAYER));

    move_player(&mut world, PLAYER, FAR_FROM_THE_ROOF);
    fire_timer(&mut world, archangel, "SELECT_TARGET");
    assert_eq!(target_of(&world), None);
    advance_world(&mut world, 10);
    assert_ne!(place_of(&world, archangel), place, "it walks to Baium");

    let (x, y, z) = place_of(&world, baium);
    relocate_npc(&mut world, archangel, x + 30, y, z, 0);
    fire_timer(&mut world, archangel, "SELECT_TARGET");
    assert_eq!(target_of(&world), Some(baium));
    // NPCs only act near a player. This one is too far for the archangels.
    move_player(&mut world, PLAYER, ENTRANCE);
    let is_wounded = |world: &World| {
        let aggro = world.objects.get_component::<model::npc::AggroList>(&baium);
        aggro.unwrap().0.values().any(|info| info.damage > 0.0)
    };
    let wounded_after = (0..TICKS_PER_MINUTE).find(|_| {
        advance_world(&mut world, 1);
        is_wounded(&world)
    });
    assert!(wounded_after.is_some());
}

#[test]
fn archangels_turn_against_baium_while_both_sides_are_wounded_alike() {
    let ((mut world, _db, _link), baium, _rx) = fight_world();
    let archangels = npcs_of(&mut world, ARCHANGEL);
    let mut turned_after = |damage_to_baium: f64, damage_to_archangels: f64, pair: i32| {
        world.baium.damage_to_baium = damage_to_baium;
        world.baium.damage_to_archangels = damage_to_archangels;
        world.force_rolls([pair]);
        fire_timer(&mut world, baium, "TURN_ARCHANGELS");
        world.clear_forced_rolls();
        for &archangel in &archangels {
            let (x, y, z) = place_of(&world, baium);
            relocate_npc(&mut world, archangel, x + 30, y, z, 0);
            move_player(&mut world, PLAYER, (x + 60, y, z));
            fire_timer(&mut world, archangel, "SELECT_TARGET");
        }
        let hates_baium = |archangel: &i32| {
            let aggro = world
                .objects
                .get_component::<model::npc::AggroList>(archangel);
            aggro.unwrap().most_hated() == Some(baium)
        };
        archangels.iter().filter(|oid| hates_baium(oid)).count()
    };
    assert_eq!(turned_after(2730.0, 1000.0, 0), 2);
    assert_eq!(turned_after(2730.0, 1000.0, 3), 3);
    assert_eq!(turned_after(2730.0, 100.0, 0), 0);
    assert_eq!(turned_after(100.0, 1000.0, 0), 0);
}

#[test]
fn an_attacked_archangel_strikes_back_and_heals_itself() {
    const SPEAR_ATTACK: i32 = 4132;
    const ANGEL_HEAL: i32 = 4133;
    let ((mut world, _db, _link), _baium, _rx) = fight_world();
    let archangel = npcs_of(&mut world, ARCHANGEL)[0];
    let place = place_of(&world, archangel);
    move_player(&mut world, PLAYER, place);
    let mut cast_after = |health: f64, rolls: [i32; 2]| {
        stop_cast(&mut world, archangel);
        set_hp_ratio(&mut world, archangel, health);
        world.force_rolls(rolls);
        hit(&mut world, PLAYER, archangel, ARCHANGEL);
        world.clear_forced_rolls();
        cast_of(&world, archangel).map(|(skill, _)| skill)
    };
    assert_eq!(cast_after(1.0, [9, 99]), Some(SPEAR_ATTACK));
    assert_eq!(cast_after(1.0, [10, 4]), None);
    assert_eq!(cast_after(0.4, [10, 5]), None);
    assert_eq!(cast_after(0.4, [10, 4]), Some(ANGEL_HEAL));
}

#[test]
fn baium_heals_after_5_minutes_and_sleeps_again_after_30() {
    const BAIUM_HEAL: i32 = 4135;
    let ((mut world, _db, _link), baium, _rx) = fight_world();
    move_player(&mut world, PLAYER, ENTRANCE);
    set_hp_ratio(&mut world, baium, 0.7);
    let archangel = npcs_of(&mut world, ARCHANGEL)[0];
    hit(&mut world, PLAYER, archangel, ARCHANGEL);

    world.tick += 5 * TICKS_PER_MINUTE;
    fire_timer(&mut world, baium, "CHECK_ATTACK");
    assert_eq!(cast_of(&world, baium), None);
    world.tick += 1;
    fire_timer(&mut world, baium, "CHECK_ATTACK");
    assert_eq!(cast_of(&world, baium), Some((BAIUM_HEAL, baium)));

    world.tick += 25 * TICKS_PER_MINUTE - 1;
    fire_timer(&mut world, baium, "CHECK_ATTACK");
    assert_eq!(status_of(&world), status::IN_FIGHT);
    world.tick += 1;
    fire_timer(&mut world, baium, "CHECK_ATTACK");
    assert_eq!(status_of(&world), status::ALIVE);
    assert_eq!(npc_count(&mut world, STATUE), 1);
    assert_eq!(npc_count(&mut world, BAIUM), 0);
    assert_eq!(npc_count(&mut world, ARCHANGEL), 0);
    assert!(is_at_an_exit(&world, PLAYER));
    assert!(!has_timer(&world, "CHECK_ATTACK") && !has_timer(&world, "SELECT_TARGET"));
}

#[test]
fn the_death_of_baium_opens_the_way_out_for_15_minutes() {
    let ((mut world, _db, _link), baium, mut rx) = fight_world();
    let _other_rx = player_at(&mut world, 2, OTHER, ENTRANCE);
    drain(&mut rx);
    kill(&mut world, baium, PLAYER);
    assert!(sound_names(&drain(&mut rx)).contains(&"BS01_D".to_string()));
    assert_eq!(status_of(&world), status::DEAD);
    assert!(!has_timer(&world, "CHECK_ATTACK") && !has_timer(&world, "SELECT_TARGET"));

    let cube = npcs_of(&mut world, TELEPORT_CUBE)[0];
    click(&mut world, cube, "EXIT");
    assert!(is_at_an_exit(&world, PLAYER));

    advance_ticks(&mut world, 15 * TICKS_PER_MINUTE - 1);
    assert!(!is_at_an_exit(&world, OTHER));
    advance_ticks(&mut world, 2);
    assert!(is_at_an_exit(&world, OTHER));
    assert_eq!(npc_count(&mut world, TELEPORT_CUBE), 0);
    assert_eq!(npc_count(&mut world, ARCHANGEL), 0);

    grand_boss::handle_grand_boss_respawn(&mut world, BAIUM);
    assert_eq!(status_of(&world), status::ALIVE);
    assert_eq!(npc_count(&mut world, STATUE), 1);
    assert_eq!(npc_count(&mut world, BAIUM), 0);
}

#[test]
fn baium_returns_to_his_roof_after_a_skill() {
    let ((mut world, _db, _link), baium, _rx) = fight_world();
    let (x, y, z) = FAR_FROM_THE_ROOF;
    relocate_npc(&mut world, baium, x, y, z, 0);
    quests::notify_spell_finished(&mut world, baium, BAIUM, NORMAL_ATTACK, PLAYER);
    assert!(is_near(&world, baium, BAIUM_PLACE, 0));
    assert!(has_timer(&world, "MANAGE_SKILLS"));
}

#[test]
fn baium_obeys_a_gm_only_at_the_right_moment() {
    use AdminOrder::*;
    let (mut world, _db, _link) = sleeping_world();
    let _rx = player_at(&mut world, CID, PLAYER, ENTRANCE);
    for order in [Respawn, DespawnMinions, AbortFight] {
        let answer = baium::obey_admin(&mut world, order).unwrap();
        assert!(answer.contains("You cannot"), "{answer}");
    }

    wake_baium(&mut world);
    advance_ticks(&mut world, AWAKENING_TICKS);
    baium::obey_admin(&mut world, DespawnMinions);
    assert_eq!(npc_count(&mut world, ARCHANGEL), 0);
    baium::obey_admin(&mut world, AbortFight);
    assert_eq!(status_of(&world), status::ALIVE);
    assert_eq!(npc_count(&mut world, BAIUM), 0);
    assert_eq!(npc_count(&mut world, STATUE), 1);

    assert!(pvit(&world, PLAYER).dead, "Baium killed who woke him");
    bring_back_to_life(&mut world, PLAYER);
    let baium = wake_baium(&mut world);
    kill(&mut world, baium, PLAYER);
    assert_eq!(baium::obey_admin(&mut world, Respawn), None);
    assert_eq!(status_of(&world), status::ALIVE);
    assert_eq!(npc_count(&mut world, STATUE), 1);
    assert!(!has_timer(&world, "CLEAR_ZONE"));
}

#[test]
fn a_restart_resumes_what_baium_was_doing() {
    let boot = |status: i32, respawn_time: i64| {
        let mut record = boss_record(BAIUM, ENTRANCE);
        record.status = status;
        record.respawn_time = respawn_time;
        record.current_hp = 4242.0;
        let (mut world, _db, _link) = world_booted_with(record);
        let statues = npc_count(&mut world, STATUE);
        (world, statues)
    };
    const WAITING: i32 = 1;
    let an_hour_from_now = commons::util::now_millis() + 3_600_000;

    for (status, respawn_time) in [(status::ALIVE, 0), (WAITING, 0), (status::DEAD, 1)] {
        let (world, statues) = boot(status, respawn_time);
        assert_eq!(statues, 1);
        assert_eq!(grand_boss::find_alive(&world, BAIUM), None);
        assert_eq!(status_of(&world), status::ALIVE);
    }

    let (world, statues) = boot(status::DEAD, an_hour_from_now);
    assert_eq!(statues, 0);
    assert_eq!(status_of(&world), status::DEAD);

    let (mut world, statues) = boot(status::IN_FIGHT, 0);
    assert_eq!(statues, 0);
    let baium = grand_boss::find_alive(&world, BAIUM).unwrap();
    assert!(is_near(&world, baium, ENTRANCE, 0));
    assert_eq!(nvit(&world, baium).cur_hp, 4242.0);
    assert_eq!(npc_count(&mut world, ARCHANGEL), 5);
    assert!(has_timer(&world, "CHECK_ATTACK"));
}
