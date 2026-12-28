//! `ai/bosses/Valakas` and `ai/others/ValakasTeleporters`.

use super::grand_boss_fixtures::*;
use super::*;

use crate::game_loop::death::teleport_player;
use crate::game_loop::grand_boss;
use crate::game_loop::npc::spawn_npc_at;
use crate::game_loop::quests;
use crate::model::components::player::AdminFlags;
use crate::model::grand_boss::GrandBoss;
use crate::scripts::valakas::{LAIR_ZONE, VALAKAS, status};

const KLEIN: i32 = 31540;
const HEART_OF_VOLCANO: i32 = 31385;
const TELEPORT_CUBE: i32 = 31759;
const VACUALITE: i32 = 7267;
const REGENERATION: i32 = 4691;

const PLAYER: i32 = 9990;
const CID: u32 = 1;

const LAIR_CENTER: (i32, i32, i32) = (212852, -114842, -1632);
const HIDING_PLACE: (i32, i32, i32) = (220963, -104895, -1620);
const RESTING_PLACE: (i32, i32, i32) = (-105200, -253104, -15264);
const HALL_OF_FLAMES: (i32, i32, i32) = (183813, -115157, -3303);
/// Where the players meet Klein and the Heart of Volcano.
const HEART_PLACE: (i32, i32, i32) = HALL_OF_FLAMES;
const OUTSIDE: (i32, i32, i32) = (150037, -57720, -2976);

const TICKS_PER_SECOND: u64 = 10;
const TICKS_PER_MINUTE: u64 = 600;
const WAIT_TICKS: u64 = 20 * TICKS_PER_MINUTE;
const ARRIVAL_TICKS: u64 = 27 * TICKS_PER_SECOND;

struct Lair {
    world: World,
    valakas: i32,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    rx: UnboundedReceiver<bytes::Bytes>,
}

fn lair_with(record: GrandBoss) -> Lair {
    let (mut world, _db, _link) = world_booted_with(record);
    world.data.map_region = crate::data::MapRegionData::load_from(crate::data::DIST_GAME);
    add_quest_items(&mut world, &[(VACUALITE, "Vacualite Floating Stone", true)]);
    let valakas = find_npc_object_id(&mut world, VALAKAS).unwrap_or(0);
    let (x, y, z) = HEART_PLACE;
    let rx = ingame_player(&mut world, CID, PLAYER, x, y, z);
    set_level(&mut world, PLAYER, 80);
    Lair {
        world,
        valakas,
        _db,
        _link,
        rx,
    }
}

fn lair() -> Lair {
    lair_with(boss_record(VALAKAS, LAIR_CENTER))
}

/// The page after `Script ValakasTeleporters <event>` at `npc_id`, which
/// stands next to the player.
fn teleporter(lair: &mut Lair, npc_id: i32, event: &str) -> String {
    let (x, y, z) = place_of(&lair.world, PLAYER);
    let npc = spawn_npc_at(&mut lair.world, npc_id, x, y, z, 0).unwrap();
    drain(&mut lair.rx);
    let link = format!("npc_{npc}_Script ValakasTeleporters {event}");
    bypass_from_open_page(&mut lair.world, CID, link.trim());
    let page = served_html(&mut lair.rx).unwrap_or_default();
    let region = crate::game_loop::space::position::region_cell_of(&lair.world, npc).unwrap();
    crate::game_loop::npc::despawn_npc(&mut lair.world, npc, region);
    page
}

fn status_of(world: &World) -> i32 {
    world.grand_bosses[&VALAKAS].status
}

fn is_in_lair(world: &World, oid: i32) -> bool {
    crate::game_loop::npc::bosses::common::in_boss_zone_strict(world, LAIR_ZONE, oid)
}

fn is_invul(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<AdminFlags>(&oid)
        .is_some_and(|f| f.invul)
}

fn is_near(world: &World, oid: i32, (x, y, _): (i32, i32, i32)) -> bool {
    let (px, py, _) = place_of(world, oid);
    (px - x).abs() <= 100 && (py - y).abs() <= 100
}

fn hit(world: &mut World, npc: i32) {
    quests::notify_attack_with_damage(world, PLAYER, npc, VALAKAS, None, false, 1.0);
}

/// Through Klein and the Heart of Volcano.
fn enter(lair: &mut Lair) {
    let (x, y, z) = HEART_PLACE;
    teleport_player(&mut lair.world, PLAYER, x, y, z);
    give_item(&mut lair.world, PLAYER, 8_100_000, VACUALITE, 1);
    teleporter(lair, KLEIN, "ENTER");
    teleporter(lair, HEART_OF_VOLCANO, "ENTER_LAIR");
}

/// The player is in the lair and the fight has begun.
fn fight() -> Lair {
    let mut lair = lair();
    enter(&mut lair);
    advance_ticks(&mut lair.world, WAIT_TICKS + ARRIVAL_TICKS);
    lair
}

#[test]
fn between_fights_valakas_waits_hidden_and_invulnerable() {
    let lair = lair();
    assert_eq!(status_of(&lair.world), status::DORMANT);
    assert!(is_near(&lair.world, lair.valakas, HIDING_PLACE));
    assert!(is_invul(&lair.world, lair.valakas));
}

#[test]
fn klein_takes_a_floating_stone_for_the_hall_of_flames() {
    let mut lair = lair();
    assert!(teleporter(&mut lair, KLEIN, "ENTER").contains("you'll need a Floating Stone"));
    give_item(&mut lair.world, PLAYER, 8_100_000, VACUALITE, 1);
    assert_eq!(teleporter(&mut lair, KLEIN, "ENTER"), "");
    assert_eq!(count_of_item(&lair.world, PLAYER, VACUALITE), 0);
    assert!(is_near(&lair.world, PLAYER, HALL_OF_FLAMES));
}

#[test]
fn the_first_player_in_starts_the_wait_and_valakas_arrives() {
    let mut lair = lair();
    let page = teleporter(&mut lair, HEART_OF_VOLCANO, "ENTER_LAIR");
    assert!(
        page.contains("You cannot enter"),
        "Klein has not let the player in"
    );
    enter(&mut lair);
    let world = &mut lair.world;
    assert!(is_in_lair(world, PLAYER));
    assert_eq!(status_of(world), status::WAITING);
    assert_eq!(world.valakas.players_entered, 1);

    advance_ticks(world, WAIT_TICKS - 10);
    assert!(is_near(world, lair.valakas, HIDING_PLACE));
    advance_ticks(world, 11);
    assert!(is_near(world, lair.valakas, LAIR_CENTER));
    assert!(is_invul(world, lair.valakas));
    assert_eq!(status_of(world), status::WAITING);
    advance_ticks(world, ARRIVAL_TICKS);
    assert_eq!(status_of(world), status::FIGHTING);
    assert!(!is_invul(world, lair.valakas));
}

#[test]
fn the_heart_of_volcano_refuses_during_the_fight_and_after_200_players() {
    let mut lair = fight();
    teleport_player(
        &mut lair.world,
        PLAYER,
        HEART_PLACE.0,
        HEART_PLACE.1,
        HEART_PLACE.2,
    );
    give_item(&mut lair.world, PLAYER, 8_100_001, VACUALITE, 1);
    teleporter(&mut lair, KLEIN, "ENTER");
    let page = teleporter(&mut lair, HEART_OF_VOLCANO, "ENTER_LAIR");
    assert!(page.contains("The nest is full"));
    assert!(!is_in_lair(&lair.world, PLAYER));

    let mut lair = self::lair();
    lair.world.valakas.players_entered = 200;
    give_item(&mut lair.world, PLAYER, 8_100_001, VACUALITE, 1);
    teleporter(&mut lair, KLEIN, "ENTER");
    let page = teleporter(&mut lair, HEART_OF_VOLCANO, "ENTER_LAIR");
    assert!(page.contains("Too many have entered"));
    assert!(!is_in_lair(&lair.world, PLAYER));
}

#[test]
fn an_attack_from_outside_the_lair_kills_the_attacker() {
    let mut lair = fight();
    let world = &mut lair.world;
    teleport_player(world, PLAYER, OUTSIDE.0, OUTSIDE.1, OUTSIDE.2);
    hit(world, lair.valakas);
    assert!(crate::game_loop::helpers::is_dead(world, PLAYER));
}

#[test]
fn an_attack_before_the_fight_sends_the_attacker_out() {
    let mut lair = lair();
    enter(&mut lair);
    let world = &mut lair.world;
    advance_ticks(world, WAIT_TICKS + 1);
    // Invulnerable during the scene: nothing happens.
    hit(world, lair.valakas);
    assert!(is_in_lair(world, PLAYER));
    // A GM made him vulnerable early.
    crate::game_loop::helpers::update_admin_flags(world, lair.valakas, |f| f.invul = false);
    hit(world, lair.valakas);
    assert!(!is_in_lair(world, PLAYER));
}

#[test]
fn valakas_regenerates_more_the_more_he_is_hurt() {
    let mut lair = fight();
    let world = &mut lair.world;
    set_hp_ratio(world, lair.valakas, 0.4);
    hit(world, lair.valakas);
    // Out of his sight, so that no other skill keeps him busy.
    teleport_player(world, PLAYER, OUTSIDE.0, OUTSIDE.1, OUTSIDE.2);
    let regeneration = |world: &World| {
        let buffs = world
            .objects
            .get_component::<model::components::skills::Buffs>(&lair.valakas);
        let buff = buffs.and_then(|b| b.0.iter().find(|b| b.skill_id == REGENERATION).cloned());
        buff.map(|b| b.skill_level)
    };
    // He cannot cast while he wanders, as in CT_0, so a tick can pass without
    // one.
    for _ in 0..10 * TICKS_PER_MINUTE / 50 {
        advance_world(world, 50);
        if regeneration(world).is_some() {
            break;
        }
    }
    assert_eq!(regeneration(world), Some(3));
}

#[test]
fn fifteen_minutes_without_an_attack_end_the_fight() {
    let mut lair = fight();
    let world = &mut lair.world;
    set_hp_ratio(world, lair.valakas, 0.5);
    advance_ticks(world, 16 * TICKS_PER_MINUTE);

    assert_eq!(status_of(world), status::DORMANT);
    assert!(!is_in_lair(world, PLAYER));
    assert!(is_near(world, lair.valakas, RESTING_PLACE));
    assert_eq!(
        nvit(world, lair.valakas).cur_hp,
        f64::from(nvit(world, lair.valakas).max_hp)
    );
    assert_eq!(world.valakas.players_entered, 0, "the next group can enter");

    enter(&mut lair);
    assert!(is_in_lair(&lair.world, PLAYER));
    assert_eq!(status_of(&lair.world), status::WAITING);
}

#[test]
fn an_attack_keeps_the_fight_going() {
    let mut lair = fight();
    let world = &mut lair.world;
    for _ in 0..4 {
        advance_ticks(world, 5 * TICKS_PER_MINUTE);
        hit(world, lair.valakas);
    }
    assert_eq!(status_of(world), status::FIGHTING);
}

#[test]
fn his_death_leaves_fifteen_cubes_and_the_lair_empties_later() {
    let mut lair = fight();
    let world = &mut lair.world;
    kill(world, lair.valakas, PLAYER);
    assert_eq!(status_of(world), status::DEAD);
    assert!(world.grand_bosses[&VALAKAS].respawn_time > commons::util::now_millis());

    advance_ticks(world, 16 * TICKS_PER_SECOND);
    assert!(npcs_of(world, TELEPORT_CUBE).is_empty());
    advance_ticks(world, 10);
    assert_eq!(npcs_of(world, TELEPORT_CUBE).len(), 15);
    teleport_player(world, PLAYER, LAIR_CENTER.0, LAIR_CENTER.1, LAIR_CENTER.2);
    advance_ticks(world, 15 * TICKS_PER_MINUTE);
    assert!(!is_in_lair(world, PLAYER));
    assert!(npcs_of(world, TELEPORT_CUBE).is_empty());
}

#[test]
fn the_cube_takes_players_out() {
    let mut lair = fight();
    teleporter(&mut lair, TELEPORT_CUBE, "EXIT");
    let (x, y, _) = place_of(&lair.world, PLAYER);
    assert!((150037..=150537).contains(&x) && (-57720..=-57220).contains(&y));
}

/// What the server last sent to its database about Valakas.
fn last_stored_record(db: &mut db::CmdRx) -> GrandBoss {
    drain_rx(db)
        .into_iter()
        .filter_map(|command| match command {
            db::DbCommand::StoreGrandBoss { boss } if boss.boss_id == VALAKAS => Some(boss),
            _ => None,
        })
        .last()
        .expect("a record of Valakas")
}

#[test]
fn a_restart_in_the_fight_keeps_his_health_and_place() {
    let mut lair = fight();
    let place = (LAIR_CENTER.0 + 700, LAIR_CENTER.1 - 300, LAIR_CENTER.2);
    let (x, y, z) = place;
    crate::game_loop::npc::relocate_npc(&mut lair.world, lair.valakas, x, y, z, 0);
    set_hp_ratio(&mut lair.world, lair.valakas, 0.4);
    let hp = nvit(&lair.world, lair.valakas).cur_hp;
    grand_boss::store_all(&mut lair.world);

    let mut restarted = lair_with(last_stored_record(&mut lair._db));
    let valakas = restarted.valakas;
    assert_eq!(status_of(&restarted.world), status::FIGHTING);
    assert_eq!(nvit(&restarted.world, valakas).cur_hp, hp);
    assert!(is_near(&restarted.world, valakas, place));
    assert!(!is_invul(&restarted.world, valakas));

    advance_ticks(&mut restarted.world, 16 * TICKS_PER_MINUTE);
    assert_eq!(status_of(&restarted.world), status::DORMANT);
    let rested = lair_with(last_stored_record(&mut restarted._db));
    let vitals = nvit(&rested.world, rested.valakas);
    assert_eq!(vitals.cur_hp, f64::from(vitals.max_hp), "healed after the fight");
    assert!(is_near(&rested.world, rested.valakas, HIDING_PLACE));
}

/// A crash just after the start of the fight must not bring him back at the
/// place where he waited.
#[test]
fn the_start_of_the_fight_is_stored_at_once() {
    let mut lair = fight();
    let place = place_of(&lair.world, lair.valakas);
    let restarted = lair_with(last_stored_record(&mut lair._db));
    assert_eq!(status_of(&restarted.world), status::FIGHTING);
    assert!(is_near(&restarted.world, restarted.valakas, place));
}

#[test]
fn after_a_restart() {
    let mut record = boss_record(VALAKAS, LAIR_CENTER);
    record.status = status::FIGHTING;
    record.current_hp = 1000.0;
    let lair = lair_with(record);
    assert!(is_near(&lair.world, lair.valakas, LAIR_CENTER));
    assert!(!is_invul(&lair.world, lair.valakas));
    assert_eq!(nvit(&lair.world, lair.valakas).cur_hp, 1000.0);

    let mut record = boss_record(VALAKAS, LAIR_CENTER);
    record.status = status::WAITING;
    let mut lair = lair_with(record);
    assert!(is_near(&lair.world, lair.valakas, HIDING_PLACE));
    advance_ticks(&mut lair.world, WAIT_TICKS + ARRIVAL_TICKS);
    assert_eq!(status_of(&lair.world), status::FIGHTING);

    let mut record = boss_record(VALAKAS, LAIR_CENTER);
    record.status = status::DEAD;
    record.respawn_time = commons::util::now_millis() - 1000;
    let lair = lair_with(record);
    assert_eq!(status_of(&lair.world), status::DORMANT);
    assert!(is_near(&lair.world, lair.valakas, HIDING_PLACE));
    assert!(is_invul(&lair.world, lair.valakas));

    let mut record = boss_record(VALAKAS, LAIR_CENTER);
    record.status = status::DEAD;
    record.respawn_time = commons::util::now_millis() + 3_600_000;
    let lair = lair_with(record);
    assert_eq!(lair.valakas, 0);
    assert_eq!(grand_boss::status(&lair.world, VALAKAS), Some(status::DEAD));
}

#[test]
fn in_the_fight_valakas_uses_his_skills() {
    let mut lair = fight();
    let world = &mut lair.world;
    let (x, y, z) = place_of(world, lair.valakas);
    teleport_player(world, PLAYER, x + 200, y, z);
    let his_skills = [4681, 4682, 4683, 4689, 4690];
    let mut cast = Vec::new();
    for _ in 0..300 {
        advance_world(world, 2);
        if let Some((skill_id, _)) = cast_of(world, lair.valakas) {
            cast.push(skill_id);
        }
    }
    assert!(cast.iter().any(|id| his_skills.contains(id)), "{cast:?}");
}
