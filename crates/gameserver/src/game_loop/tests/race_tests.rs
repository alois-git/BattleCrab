//! `custom/events/Race`.

use super::*;

use crate::game_loop::death::teleport_player;
use crate::game_loop::events;
use crate::scripts::race::NAME;

const START_NPC: i32 = 900103;
const STOP_NPC: i32 = 900104;
const STRIDER: i32 = 12526;

const RACER: i32 = 9992;
const LATE: i32 = 9993;
const GM: i32 = 9994;
const RACER_CID: u32 = 1;
const LATE_CID: u32 = 2;
const GM_CID: u32 = 3;

const START_PLACE: (i32, i32, i32) = (18429, 145861, -3090);
const FINISH_PLACES: [(i32, i32); 4] = [
    (39177, 144345),
    (22294, 155892),
    (16537, 169937),
    (7644, 150898),
];
const REWARDS: [i32; 5] = [6622, 1460, 1461, 1462, 1538];

const TICKS_PER_MINUTE: u64 = 600;

struct Dion {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    racer_rx: UnboundedReceiver<bytes::Bytes>,
    late_rx: UnboundedReceiver<bytes::Bytes>,
}

fn register_npc(world: &mut World, npc_id: i32, name: &str) {
    let mut template = crate::data::npc_data::default_template(npc_id);
    template.type_name = "Folk".into();
    template.name = name.into();
    world.data.npc_data.insert_for_test(template);
}

fn dion() -> Dion {
    let (mut world, _db, _link) = quest_test_world();
    world.data.item_data = dist::items_owned();
    world.data.map_region = crate::data::MapRegionData::load_from(crate::data::DIST_GAME);
    world.cfg.general.custom_npc_data = true;
    register_npc(&mut world, START_NPC, "Race Manager");
    register_npc(&mut world, STOP_NPC, "Race Finish");
    let (x, y, z) = START_PLACE;
    let racer_rx = ingame_player(&mut world, RACER_CID, RACER, x + 100, y, z);
    let late_rx = ingame_player(&mut world, LATE_CID, LATE, x + 100, y + 100, z);
    Dion {
        world,
        _db,
        _link,
        racer_rx,
        late_rx,
    }
}

fn npc(world: &mut World, npc_id: i32) -> i32 {
    npcs_of(world, npc_id)
        .first()
        .copied()
        .expect("the NPC is there")
}

fn rx_of(dion: &mut Dion, cid: u32) -> &mut UnboundedReceiver<bytes::Bytes> {
    if cid == RACER_CID {
        &mut dion.racer_rx
    } else {
        &mut dion.late_rx
    }
}

fn talk(dion: &mut Dion, cid: u32, npc_id: i32) -> String {
    let npc = npc(&mut dion.world, npc_id);
    drain(rx_of(dion, cid));
    handle_action(&mut dion.world, cid, &action_body(npc, 0));
    handle_action(&mut dion.world, cid, &action_body(npc, 0));
    served_html(rx_of(dion, cid)).unwrap_or_default()
}

fn bypass(dion: &mut Dion, cid: u32, npc_id: i32, event: &str) -> String {
    let npc = npc(&mut dion.world, npc_id);
    drain(rx_of(dion, cid));
    let link = format!("npc_{npc}_Script Race {event}");
    handle_request_bypass_to_server(&mut dion.world, cid, &bypass_body(&link));
    served_html(rx_of(dion, cid)).unwrap_or_default()
}

fn is_mounted(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<model::Player>(&player)
        .is_some_and(|p| p.mount_npc_id == STRIDER && p.is_mounted())
}

fn is_near(world: &World, player: i32, (x, y): (i32, i32)) -> bool {
    let (px, py, _) = crate::game_loop::space::position::pos_of(world, player).unwrap();
    (px - x).abs() <= 200 && (py - y).abs() <= 200
}

/// The race has begun with [`RACER`] signed up and near the manager.
fn race() -> Dion {
    let mut dion = dion();
    assert!(events::start(&mut dion.world, NAME));
    bypass(&mut dion, RACER_CID, START_NPC, "signup");
    advance_ticks(&mut dion.world, 5 * TICKS_PER_MINUTE + 1);
    dion
}

#[test]
fn the_race_needs_the_custom_npcs_and_runs_once_at_a_time() {
    let mut dion = dion();
    dion.world.cfg.general.custom_npc_data = false;
    assert!(!events::start(&mut dion.world, NAME));
    assert!(npcs_of(&mut dion.world, START_NPC).is_empty());

    dion.world.cfg.general.custom_npc_data = true;
    assert!(events::start(&mut dion.world, NAME));
    assert!(!events::start(&mut dion.world, NAME));
    let manager = npc(&mut dion.world, START_NPC);
    assert!(is_near(
        &dion.world,
        manager,
        (START_PLACE.0, START_PLACE.1)
    ));
    assert!(events::EVENT_NAMES.contains(&NAME));
}

#[test]
fn players_sign_up_and_quit_with_the_manager() {
    let mut dion = dion();
    events::start(&mut dion.world, NAME);
    assert!(talk(&mut dion, RACER_CID, START_NPC).contains("Script Race signup"));
    assert!(bypass(&mut dion, RACER_CID, START_NPC, "signup").contains("Thanks for signup"));
    assert!(bypass(&mut dion, RACER_CID, START_NPC, "signup").contains("already on list"));
    assert!(talk(&mut dion, RACER_CID, START_NPC).contains("Script Race quit"));
    assert!(bypass(&mut dion, RACER_CID, START_NPC, "quit").contains("unregistered"));
    assert!(dion.world.race.players.is_empty());
}

#[test]
fn without_players_the_race_is_called_off() {
    let mut dion = dion();
    events::start(&mut dion.world, NAME);
    advance_ticks(&mut dion.world, 5 * TICKS_PER_MINUTE + 1);
    assert!(!dion.world.race.is_active);
    assert!(npcs_of(&mut dion.world, START_NPC).is_empty());
}

#[test]
fn the_racers_near_the_manager_ride_striders_to_the_finish() {
    let mut dion = dion();
    events::start(&mut dion.world, NAME);
    bypass(&mut dion, RACER_CID, START_NPC, "signup");
    bypass(&mut dion, LATE_CID, START_NPC, "signup");
    teleport_player(
        &mut dion.world,
        LATE,
        START_PLACE.0 + 2000,
        START_PLACE.1,
        START_PLACE.2,
    );
    drain(&mut dion.racer_rx);
    advance_ticks(&mut dion.world, 5 * TICKS_PER_MINUTE + 1);

    assert!(dion.world.race.is_started);
    assert!(is_mounted(&dion.world, RACER));
    assert!(!is_mounted(&dion.world, LATE));
    assert_eq!(dion.world.race.players, vec![RACER]);
    let finish = npc(&mut dion.world, STOP_NPC);
    assert!(
        FINISH_PLACES
            .iter()
            .any(|&place| is_near(&dion.world, finish, place))
    );
    let radar_sent = dion.racer_rx.try_recv().is_ok();
    assert!(radar_sent, "the racer was told where to go");

    teleport_player(
        &mut dion.world,
        LATE,
        START_PLACE.0 + 100,
        START_PLACE.1,
        START_PLACE.2,
    );
    assert!(talk(&mut dion, RACER_CID, START_NPC).contains("So Hurry up"));
    assert!(talk(&mut dion, LATE_CID, START_NPC).contains("not participating"));
}

#[test]
fn the_first_mounted_racer_at_the_finish_wins() {
    let mut dion = race();
    let finish = npc(&mut dion.world, STOP_NPC);
    let (x, y, z) = crate::game_loop::space::position::pos_of(&dion.world, finish).unwrap();
    teleport_player(&mut dion.world, RACER, x + 50, y, z);
    teleport_player(&mut dion.world, LATE, x + 50, y + 50, z);
    assert!(talk(&mut dion, RACER_CID, STOP_NPC).contains("first on Finish line"));
    assert!(talk(&mut dion, LATE_CID, STOP_NPC).contains("not in our Race List"));

    assert!(bypass(&mut dion, RACER_CID, STOP_NPC, "finish").contains("You are winner"));
    let won: Vec<i32> = REWARDS
        .into_iter()
        .filter(|&id| count_of_item(&dion.world, RACER, id) > 0)
        .collect();
    assert_eq!(won.len(), 1, "one reward");
    assert_ne!(won[0], 1538, "CT_0 never gives the last reward");
    assert!(!dion.world.race.is_active);
    assert!(!is_mounted(&dion.world, RACER));
    assert!(is_near(&dion.world, RACER, (START_PLACE.0, START_PLACE.1)));
    assert!(npcs_of(&mut dion.world, STOP_NPC).is_empty());
    assert!(npcs_of(&mut dion.world, START_NPC).is_empty());
}

#[test]
fn a_racer_on_foot_cannot_finish() {
    let mut dion = race();
    crate::game_loop::admin::mounts::dismount(&mut dion.world, RACER);
    let finish = npc(&mut dion.world, STOP_NPC);
    let (x, y, z) = crate::game_loop::space::position::pos_of(&dion.world, finish).unwrap();
    teleport_player(&mut dion.world, RACER, x + 50, y, z);
    assert!(!is_mounted(&dion.world, RACER));
    assert!(bypass(&mut dion, RACER_CID, STOP_NPC, "finish").contains("you are not mounted"));
    assert!(dion.world.race.is_active);
}

#[test]
fn ten_minutes_later_nobody_wins() {
    let mut dion = race();
    advance_ticks(&mut dion.world, 10 * TICKS_PER_MINUTE + 1);
    assert!(!dion.world.race.is_active);
    assert!(!is_mounted(&dion.world, RACER));
    assert!(npcs_of(&mut dion.world, STOP_NPC).is_empty());
}

#[test]
fn the_admin_menu_teleports_to_the_start_and_the_finish() {
    let mut dion = race();
    let _gm_rx = ingame_player_access(&mut dion.world, GM_CID, GM, 100);
    let finish = npc(&mut dion.world, STOP_NPC);
    let finish_place = crate::game_loop::space::position::pos_of(&dion.world, finish).unwrap();
    events::bypass(&mut dion.world, GM_CID, GM, NAME, "tele1");
    assert!(is_near(&dion.world, GM, (finish_place.0, finish_place.1)));
    events::bypass(&mut dion.world, GM_CID, GM, NAME, "tele0");
    assert!(is_near(&dion.world, GM, (START_PLACE.0, START_PLACE.1)));
}

#[test]
fn the_dist_schedules_no_race() {
    let path = format!(
        "{}data/scripts/custom/events/Race/config.xml",
        crate::data::DIST_GAME
    );
    assert!(events::load_schedule(&path).is_empty());
}
