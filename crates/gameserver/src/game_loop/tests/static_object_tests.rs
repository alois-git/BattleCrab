//! Clicks on town maps, signboards and thrones (CT_0 `StaticObjectClick`).

use super::*;
use crate::game_loop::character::sit_stand;
use crate::game_loop::combat::target;
use crate::model::static_object::StaticObj;
use crate::network::server_packets::opcodes;

const PLAYER: i32 = 7101;
const TALKING_ISLAND_MAP: i32 = 17250001;
const GLUDIN_ARENA_SIGNBOARD: i32 = 17220015;
const GLUDIO_THRONE: i32 = 19210010;
const GLUDIO_CASTLE: i32 = 1;
const NORMAL_CLICK: u8 = 0;
const SHIFT_CLICK: u8 = 1;

/// A player standing `distance` units away from the static object. Returns the
/// object id of the static object.
fn world_beside(static_id: i32, distance: i32) -> (World, i32, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, ..) = test_world();
    world.data.root = crate::data::DIST_GAME.to_string();
    world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
    world.data.static_object_data =
        crate::data::StaticObjectData::load_from(crate::data::DIST_GAME);
    crate::model::static_object::spawn_static_objects(&mut world);
    let object_id = *world
        .static_regions
        .values()
        .flatten()
        .find(|oid| {
            world
                .objects
                .get_component::<StaticObj>(oid)
                .is_some_and(|object| object.static_id == static_id)
        })
        .unwrap();
    let position = *world.objects.get_component::<Position>(&object_id).unwrap();
    let mut rx = ingame_player(
        &mut world,
        1,
        PLAYER,
        position.x,
        position.y - distance,
        position.z,
    );
    drain(&mut rx);
    (world, object_id, rx)
}

fn click(world: &mut World, object_id: i32, click_kind: u8) {
    let body = action_body(object_id, click_kind);
    on_packet(world, 1, [vec![cop::ACTION], body].concat());
}

fn town_map(packets: &[Vec<u8>]) -> Option<(String, i32, i32)> {
    let packet = packets.iter().find(|p| p[0] == opcodes::SHOW_TOWN_MAP)?;
    let mut reader = commons::network::PacketReader::new(&packet[1..]);
    Some((
        reader.read_string()?,
        reader.read_i32()?,
        reader.read_i32()?,
    ))
}

#[test]
fn the_first_click_selects_a_town_map_and_the_second_opens_it() {
    let (mut world, map, mut rx) = world_beside(TALKING_ISLAND_MAP, 100);
    click(&mut world, map, NORMAL_CLICK);
    let packets = drain(&mut rx);
    assert_eq!(target::current(&world, PLAYER), Some(map));
    assert!(packets.iter().any(|p| p[0] == opcodes::MY_TARGET_SELECTED));
    assert_eq!(town_map(&packets), None);

    click(&mut world, map, SHIFT_CLICK);
    assert_eq!(
        town_map(&drain(&mut rx)),
        None,
        "a shift click only selects"
    );

    click(&mut world, map, NORMAL_CLICK);
    assert_eq!(
        town_map(&drain(&mut rx)),
        Some(("town_map.town_map_talking_t00".to_string(), 365, 152))
    );
}

#[test]
fn a_far_town_map_is_walked_to_and_opens_on_the_next_click() {
    let (mut world, map, mut rx) = world_beside(TALKING_ISLAND_MAP, 600);
    click(&mut world, map, NORMAL_CLICK);
    click(&mut world, map, NORMAL_CLICK);
    assert_eq!(town_map(&drain(&mut rx)), None);

    advance_world(&mut world, 150);
    assert!(crate::geo::distance::within_2d(&world, PLAYER, map, 100.0));
    assert_eq!(
        town_map(&drain(&mut rx)),
        None,
        "CT_0 opens nothing on arrival"
    );

    click(&mut world, map, NORMAL_CLICK);
    assert!(town_map(&drain(&mut rx)).is_some());
}

#[test]
fn an_arena_signboard_shows_its_page() {
    let (mut world, signboard, mut rx) = world_beside(GLUDIN_ARENA_SIGNBOARD, 100);
    click(&mut world, signboard, NORMAL_CLICK);
    click(&mut world, signboard, NORMAL_CLICK);
    let page = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .unwrap();
    assert!(page.contains("Dueling Area"), "{page}");
}

#[test]
fn the_castle_owner_clicks_the_throne_and_sits_on_it() {
    let (mut world, throne, mut rx) = world_beside(GLUDIO_THRONE, 50);
    world.clans.insert(77, test_clan(77, PLAYER));
    world.clans.get_mut(&77).unwrap().castle_id = GLUDIO_CASTLE;
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .clan_id = 77;

    click(&mut world, throne, NORMAL_CLICK);
    click(&mut world, throne, NORMAL_CLICK);
    assert!(
        !sit_stand::is_sitting(&world, PLAYER),
        "a click only selects"
    );
    drain(&mut rx);

    let sit = action_use_body(crate::game_loop::client::actions::action::SIT_STAND);
    on_packet(&mut world, 1, [vec![cop::REQUEST_ACTION_USE], sit].concat());
    assert!(sit_stand::is_sitting(&world, PLAYER));
    assert!(drain(&mut rx).iter().any(|p| p[0] == opcodes::CHAIR_SIT));
}

#[test]
fn a_town_map_cannot_be_attacked() {
    let (mut world, map, mut rx) = world_beside(TALKING_ISLAND_MAP, 100);
    let attack = [vec![cop::ATTACK_REQUEST], action_body(map, NORMAL_CLICK)].concat();
    on_packet(&mut world, 1, attack);
    advance_world(&mut world, 20);
    let packets = drain(&mut rx);
    assert!(packets.iter().any(|p| p[0] == opcodes::ACTION_FAIL));
    assert!(!packets.iter().any(|p| p[0] == opcodes::ATTACK));
}
