//! `ai/bosses/Sailren`.

use super::grand_boss_fixtures::*;
use super::*;

use crate::game_loop::death::teleport_player;
use crate::game_loop::npc::spawn_npc_at;
use crate::game_loop::quests;
use crate::model::components::combat::Immobilized;
use crate::model::components::player::AdminFlags;
use crate::model::party::LootRule;
use crate::scripts::sailren::{NEST_ZONE, RESPAWN_VAR, SAILREN};

const STATUE: i32 = 32109;
const MOVIE_NPC: i32 = 32110;
const VELOCIRAPTOR: i32 = 22218;
const PTEROSAUR: i32 = 22199;
const TREX: i32 = 22215;
const TELEPORT_CUBE: i32 = 32107;
const GAZKH: i32 = 8784;

const LEADER: i32 = 9992;
const MEMBER: i32 = 9993;
const FAR_AWAY: i32 = 9994;
const CID: u32 = 1;
const MEMBER_CID: u32 = 2;

const STATUE_PLACE: (i32, i32, i32) = (23664, -8464, -1345);

const TICKS_PER_SECOND: u64 = 10;
const TICKS_PER_MINUTE: u64 = 600;

struct Nest {
    world: World,
    statue: i32,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    rx: UnboundedReceiver<bytes::Bytes>,
    member_rx: UnboundedReceiver<bytes::Bytes>,
}

/// [`LEADER`] leads a party with [`MEMBER`] and [`FAR_AWAY`] at the statue,
/// and holds a Gazkh.
fn nest() -> Nest {
    let (mut world, _db, _link) = world_booted_with(boss_record(29001, (0, 0, 0)));
    world.data.map_region = crate::data::MapRegionData::load_from(crate::data::DIST_GAME);
    add_quest_items(&mut world, &[(GAZKH, "Gazkh", false)]);
    let (x, y, z) = STATUE_PLACE;
    let statue = spawn_npc_at(&mut world, STATUE, x, y, z, 0).unwrap();
    let rx = ingame_player(&mut world, CID, LEADER, x, y, z);
    let member_rx = ingame_player(&mut world, MEMBER_CID, MEMBER, x + 100, y, z);
    let _far_rx = ingame_player(&mut world, 3, FAR_AWAY, x + 3000, y, z);
    make_party(
        &mut world,
        &[LEADER, MEMBER, FAR_AWAY],
        LootRule::FindersKeepers,
    );
    give_item(&mut world, LEADER, 7001, GAZKH, 1);
    Nest {
        world,
        statue,
        _db,
        _link,
        rx,
        member_rx,
    }
}

fn bypass(nest: &mut Nest, cid: u32, npc: i32, event: &str) -> String {
    let rx = if cid == CID {
        &mut nest.rx
    } else {
        &mut nest.member_rx
    };
    drain(rx);
    let link = format!("npc_{npc}_Script Sailren {event}");
    bypass_from_open_page(&mut nest.world, cid, &link);
    served_html(rx).unwrap_or_default()
}

fn ask_to_enter(nest: &mut Nest, cid: u32) -> String {
    let statue = nest.statue;
    bypass(nest, cid, statue, "ENTER")
}

fn is_in_nest(world: &World, oid: i32) -> bool {
    crate::game_loop::npc::bosses::common::in_boss_zone_strict(world, NEST_ZONE, oid)
}

fn is_invul(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<AdminFlags>(&oid)
        .is_some_and(|f| f.invul)
}

fn kill_all(world: &mut World, npc_id: i32, killer: i32) {
    for npc in npcs_of(world, npc_id) {
        kill(world, npc, killer);
    }
}

fn hit(world: &mut World, npc: i32) {
    let npc_id = crate::game_loop::npc::npc_id_of(world, npc).unwrap();
    quests::notify_attack_with_damage(world, LEADER, npc, npc_id, None, false, 1.0);
}

fn now_ms() -> i64 {
    commons::util::now_millis()
}

/// The party is in, and the Velociraptors have come.
fn fight() -> Nest {
    let mut nest = self::nest();
    ask_to_enter(&mut nest, CID);
    advance_ticks(&mut nest.world, TICKS_PER_MINUTE + 1);
    nest
}

/// The dinosaurs are dead and Sailren has come.
fn sailren_fight() -> (Nest, i32) {
    let mut nest = fight();
    let world = &mut nest.world;
    kill_all(world, VELOCIRAPTOR, LEADER);
    kill_all(world, PTEROSAUR, LEADER);
    kill_all(world, TREX, LEADER);
    advance_ticks(world, 3 * TICKS_PER_MINUTE + 1);
    let sailren = npcs_of(world, SAILREN)[0];
    (nest, sailren)
}

#[test]
fn the_statue_lets_in_only_a_party_leader_with_a_gazkh() {
    let mut nest = self::nest();
    assert!(ask_to_enter(&mut nest, MEMBER_CID).contains("Shilen's protection is not with you"));

    let mut nest = self::nest();
    let party_ref = nest.world.objects.remove_component::<PartyRef>(&LEADER);
    assert!(party_ref.is_some());
    assert!(ask_to_enter(&mut nest, CID).contains("only to the leader of one party"));

    let mut nest = self::nest();
    let inventory = nest
        .world
        .objects
        .get_component_mut::<model::inventory::Inventory>(&LEADER);
    inventory.unwrap().remove_item(GAZKH, 1);
    assert!(ask_to_enter(&mut nest, CID).contains("obtain Gazkh"));

    let mut nest = self::nest();
    nest.world
        .global_vars
        .insert(RESPAWN_VAR.to_string(), (now_ms() + 60_000).to_string());
    assert!(ask_to_enter(&mut nest, CID).contains("wait 'til Sailren's strength lessens"));
    assert_eq!(count_of_item(&nest.world, LEADER, GAZKH), 1);
}

#[test]
fn the_party_enters_and_the_velociraptors_come_a_minute_later() {
    let mut nest = self::nest();
    assert_eq!(ask_to_enter(&mut nest, CID), "");
    let world = &mut nest.world;

    assert_eq!(count_of_item(world, LEADER, GAZKH), 0);
    assert!(is_in_nest(world, LEADER));
    assert!(is_in_nest(world, MEMBER));
    assert!(!is_in_nest(world, FAR_AWAY));
    advance_ticks(world, TICKS_PER_MINUTE - 10);
    assert!(npcs_of(world, VELOCIRAPTOR).is_empty());
    advance_ticks(world, 11);
    assert_eq!(npcs_of(world, VELOCIRAPTOR).len(), 3);

    give_item(&mut nest.world, LEADER, 7002, GAZKH, 1);
    teleport_player(
        &mut nest.world,
        LEADER,
        STATUE_PLACE.0,
        STATUE_PLACE.1,
        STATUE_PLACE.2,
    );
    assert!(ask_to_enter(&mut nest, CID).contains("another brave party"));
}

#[test]
fn the_dinosaurs_come_one_after_another_and_then_sailren() {
    let mut nest = fight();
    let world = &mut nest.world;
    let raptors = npcs_of(world, VELOCIRAPTOR);
    kill(world, raptors[0], LEADER);
    kill(world, raptors[1], LEADER);
    assert!(npcs_of(world, PTEROSAUR).is_empty());
    kill(world, raptors[2], MEMBER);
    let pterosaur = npcs_of(world, PTEROSAUR)[0];
    assert!(hate_of(world, pterosaur, MEMBER) > 0.0);

    kill(world, pterosaur, LEADER);
    let trex = npcs_of(world, TREX)[0];
    assert!(hate_of(world, trex, LEADER) > 0.0);
    kill(world, trex, LEADER);
    advance_ticks(world, 3 * TICKS_PER_MINUTE - 10);
    assert!(npcs_of(world, SAILREN).is_empty());
    advance_ticks(world, 11);

    let sailren = npcs_of(world, SAILREN)[0];
    assert!(is_invul(world, sailren));
    assert!(world.objects.has_component::<Immobilized>(&sailren));
    assert_eq!(npcs_of(world, MOVIE_NPC).len(), 1);
    advance_ticks(world, 25 * TICKS_PER_SECOND);
    assert!(!is_invul(world, sailren));
    assert!(!world.objects.has_component::<Immobilized>(&sailren));
    advance_ticks(world, 2 * TICKS_PER_SECOND);
    assert!(npcs_of(world, MOVIE_NPC).is_empty());
}

#[test]
fn kills_from_outside_the_nest_do_not_count() {
    let mut nest = fight();
    let world = &mut nest.world;
    kill_all(world, VELOCIRAPTOR, FAR_AWAY);
    assert!(npcs_of(world, PTEROSAUR).is_empty());
}

#[test]
fn sailrens_death_leaves_a_cube_and_locks_the_nest_for_12_to_60_hours() {
    let (mut nest, sailren) = sailren_fight();
    let world = &mut nest.world;
    advance_ticks(world, 25 * TICKS_PER_SECOND);
    kill(world, sailren, LEADER);

    assert_eq!(npcs_of(world, TELEPORT_CUBE).len(), 1);
    let respawn_ms = crate::game_loop::upkeep::global_vars::get_i64(world, RESPAWN_VAR, 0);
    let hours = (respawn_ms - now_ms()) / 3_600_000;
    assert!((11..=60).contains(&hours), "{hours}");
    assert!(!world.sailren.fighting);

    advance_ticks(world, 15 * TICKS_PER_MINUTE + 1);
    assert!(!is_in_nest(world, LEADER));
    assert!(!is_in_nest(world, MEMBER));
    assert!(npcs_of(world, TELEPORT_CUBE).is_empty());

    give_item(world, LEADER, 7002, GAZKH, 1);
    teleport_player(
        world,
        LEADER,
        STATUE_PLACE.0,
        STATUE_PLACE.1,
        STATUE_PLACE.2,
    );
    assert!(ask_to_enter(&mut nest, CID).contains("wait 'til Sailren's strength lessens"));
}

#[test]
fn ten_minutes_without_an_attack_end_the_attempt() {
    let mut nest = fight();
    let world = &mut nest.world;
    advance_ticks(world, 6 * TICKS_PER_MINUTE);
    let raptor = npcs_of(world, VELOCIRAPTOR)[0];
    hit(world, raptor);
    advance_ticks(world, 10 * TICKS_PER_MINUTE);
    assert!(world.sailren.fighting, "an attack 10 minutes ago");
    advance_ticks(world, 2 * TICKS_PER_MINUTE);

    assert!(!world.sailren.fighting);
    assert!(!is_in_nest(world, LEADER));
    assert!(npcs_of(world, VELOCIRAPTOR).is_empty());
    let statue = npcs_of(world, STATUE);
    assert_eq!(
        statue,
        vec![nest.statue],
        "the statue stands outside the nest"
    );
}

/// The whole party died and went to town.
#[test]
fn an_empty_nest_is_free_again_after_ten_minutes() {
    let mut nest = fight();
    let world = &mut nest.world;
    let (x, y, z) = STATUE_PLACE;
    for player in [LEADER, MEMBER] {
        teleport_player(world, player, x, y, z);
    }
    advance_ticks(world, 13 * TICKS_PER_MINUTE);
    assert!(!world.sailren.fighting);
    assert!(npcs_of(world, VELOCIRAPTOR).is_empty());
    give_item(world, LEADER, 7002, GAZKH, 1);
    assert_eq!(ask_to_enter(&mut nest, CID), "");
    assert!(is_in_nest(&nest.world, LEADER));
}

#[test]
fn a_player_cannot_end_the_fight_of_another_party() {
    let mut nest = fight();
    let statue = nest.statue;
    let (x, y, z) = STATUE_PLACE;
    teleport_player(&mut nest.world, MEMBER, x, y, z);
    bypass(&mut nest, MEMBER_CID, statue, "TIME_OUT");
    assert!(nest.world.sailren.fighting);
    assert!(is_in_nest(&nest.world, LEADER));
}

#[test]
fn a_stranger_in_the_nest_has_to_leave_when_a_party_enters() {
    let mut nest = self::nest();
    let _rx = ingame_player(&mut nest.world, 4, 9995, 27549, -6638, -2008);
    ask_to_enter(&mut nest, CID);
    assert!(!is_in_nest(&nest.world, 9995));
    assert!(is_in_nest(&nest.world, LEADER));
}

#[test]
fn the_cube_sends_players_out_of_the_nest() {
    let (mut nest, _) = sailren_fight();
    let (x, y, z) = (27644, -6638, -2008);
    let cube = spawn_npc_at(&mut nest.world, TELEPORT_CUBE, x, y, z, 0).unwrap();
    bypass(&mut nest, CID, cube, "EXIT");
    assert!(!is_in_nest(&nest.world, LEADER));
}

#[test]
fn the_statue_speaks_and_tells_the_rules() {
    let mut nest = self::nest();
    drain(&mut nest.rx);
    let statue = nest.statue;
    handle_action(&mut nest.world, CID, &action_body(statue, 0));
    handle_action(&mut nest.world, CID, &action_body(statue, 0));
    let page = served_html(&mut nest.rx).unwrap_or_default();
    assert!(page.contains("Script Sailren ENTER"));
    assert!(bypass(&mut nest, CID, statue, "32109-02a.html").contains("Gazkh can enter"));
}

#[test]
fn after_the_scene_sailren_fights() {
    let (mut nest, sailren) = sailren_fight();
    let world = &mut nest.world;
    let full_hp = world
        .objects
        .get_component::<Vitals>(&LEADER)
        .unwrap()
        .cur_hp;
    advance_world(world, 3 * TICKS_PER_SECOND);
    let movie_npc = npcs_of(world, MOVIE_NPC)[0];
    assert_eq!(cast_of(world, movie_npc), Some((5090, movie_npc)));
    advance_world(world, 22 * TICKS_PER_SECOND);
    crate::game_loop::combat::npc_receive_damage(world, sailren, LEADER, 1.0, true);
    advance_world(world, 20 * TICKS_PER_SECOND);
    let hp = world
        .objects
        .get_component::<Vitals>(&LEADER)
        .unwrap()
        .cur_hp;
    assert!(hp < full_hp, "Sailren attacked");
}
