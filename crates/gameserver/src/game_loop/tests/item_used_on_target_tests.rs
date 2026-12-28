//! Items used on the player's target, from the `UseItem` packet to what
//! happens to the target: the Harvester and the spice for the farm beasts.

use super::*;

use crate::game_loop::character::inventory;
use crate::game_loop::combat::target;
use crate::model::npc::Npc;

const PLAYER: i32 = 5001;
const TARGET: i32 = NPC_OID + 900;
const FAR_X: i32 = 400;
const TICKS_TO_WALK_AND_CAST: u64 = 100;

const HARVESTER: i32 = 5125;
const CROP: i32 = 5073;
const MONSTER_NPC: i32 = 20001;

const GOLDEN_SPICE: i32 = 6643;
const CRYSTAL_SPICE: i32 = 6644;
const YOUNG_BEAST: i32 = 21451;
const EATS_GOLDEN: i32 = 21452;

fn world_with_target(
    item_id: i32,
    npc_id: i32,
    target_x: i32,
) -> (World, i32, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db, _link) = combat_test_world();
    world.cfg.general.allow_manor = true;
    world.data.item_data = dist::items_owned();
    world.data.skill_data = dist::skills_owned();
    world.data.npc_data = dist::npcs_owned();
    let mut rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    let vitals = world.objects.get_component_mut::<Vitals>(&PLAYER).unwrap();
    vitals.cur_mp = 50.0;
    add_test_npc(&mut world, TARGET, npc_id, "", 0, target_x, 0, 0);
    target::set_ref(&mut world, PLAYER, Some(TARGET));
    inventory::give_item_with_earned_message(&mut world, 1, PLAYER, item_id, 1);
    let item_object_id = world
        .objects
        .get_component::<Inventory>(&PLAYER)
        .unwrap()
        .first_of_item(item_id)
        .unwrap()
        .object_id;
    drain(&mut rx);
    (world, item_object_id, rx)
}

fn sow_and_kill_target(world: &mut World) {
    let npc = world.objects.get_component_mut::<Npc>(&TARGET).unwrap();
    npc.seeder_object_id = PLAYER;
    npc.seeded = true;
    npc.harvest_item = Some((CROP, 3));
    world
        .objects
        .get_component_mut::<Vitals>(&TARGET)
        .unwrap()
        .dead = true;
    let monster_level = world.data.npc_data.get(MONSTER_NPC).unwrap().level;
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = monster_level;
}

fn refusals(rx: &mut UnboundedReceiver<bytes::Bytes>) -> Vec<i16> {
    ids_after_opcode(&drain(rx), server_packets::opcodes::SYSTEM_MESSAGE)
}

#[test]
fn the_harvester_walks_to_the_corpse_and_takes_the_crop() {
    let (mut world, harvester, _rx) = world_with_target(HARVESTER, MONSTER_NPC, FAR_X);
    sow_and_kill_target(&mut world);

    on_packet(&mut world, 1, use_item_packet(harvester));
    assert!(
        !world.objects.has_component::<Casting>(&PLAYER),
        "too far away to cast"
    );
    advance_world(&mut world, TICKS_TO_WALK_AND_CAST);

    assert_eq!(item_count(&world, PLAYER, CROP), 3);
    assert_eq!(item_count(&world, PLAYER, HARVESTER), 1, "not used up");
}

#[test]
fn the_harvester_refuses_a_living_monster() {
    let (mut world, harvester, mut rx) = world_with_target(HARVESTER, MONSTER_NPC, 30);
    on_packet(&mut world, 1, use_item_packet(harvester));
    assert_eq!(refusals(&mut rx), [server_packets::sm_ids::INVALID_TARGET]);
    assert!(!world.objects.has_component::<Casting>(&PLAYER));
}

#[test]
fn golden_spice_makes_a_young_beast_grow_and_one_spice_is_used() {
    let (mut world, spice, _rx) = world_with_target(GOLDEN_SPICE, YOUNG_BEAST, FAR_X);
    inventory::give_item_with_earned_message(&mut world, 1, PLAYER, GOLDEN_SPICE, 4);

    on_packet(&mut world, 1, use_item_packet(spice));
    advance_until_cast_starts(&mut world);
    assert_eq!(item_count(&world, PLAYER, GOLDEN_SPICE), 4);
    // It grows, into the first beast of the list.
    world.force_rolls([0; 10]);
    advance_world(&mut world, 20);

    assert_eq!(npc_count(&mut world, YOUNG_BEAST), 0);
    assert_eq!(npc_count(&mut world, EATS_GOLDEN), 1);
    assert_eq!(item_count(&world, PLAYER, GOLDEN_SPICE), 4);
}

fn advance_until_cast_starts(world: &mut World) {
    for _ in 0..TICKS_TO_WALK_AND_CAST {
        if world.objects.has_component::<Casting>(&PLAYER) {
            return;
        }
        advance_world(world, 1);
    }
    panic!("the player never cast");
}

#[test]
fn crystal_spice_is_eaten_by_a_feedable_beast() {
    let (mut world, spice, mut rx) = world_with_target(CRYSTAL_SPICE, YOUNG_BEAST, 30);
    on_packet(&mut world, 1, use_item_packet(spice));
    advance_world(&mut world, 20);
    assert_eq!(item_count(&world, PLAYER, CRYSTAL_SPICE), 0);
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::SOCIAL_ACTION),
        "the beast is seen eating"
    );
}

#[test]
fn spice_is_refused_by_other_targets() {
    for spice_id in [GOLDEN_SPICE, CRYSTAL_SPICE] {
        let (mut world, spice, mut rx) = world_with_target(spice_id, MONSTER_NPC, 30);
        on_packet(&mut world, 1, use_item_packet(spice));
        assert_eq!(refusals(&mut rx), [server_packets::sm_ids::INVALID_TARGET]);
        assert_eq!(item_count(&world, PLAYER, spice_id), 1);
    }
}
