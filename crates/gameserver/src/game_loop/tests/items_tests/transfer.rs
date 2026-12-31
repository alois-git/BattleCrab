//! Items changing hands between players: a client line sent twice moves the
//! item once and is paid once, the receiver gets the giver's real instance
//! (enchant included), and the trade partners must stand close enough.

use super::*;
use crate::model::components::space::Position;
use crate::model::inventory::Inventory;

const SHORT_SWORD: i32 = 1;
const CRYSTAL_D: i32 = 1458;

fn commerce_world() -> World {
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    world
}

fn count_of(world: &World, oid: i32, item_id: i32) -> i64 {
    world
        .objects
        .get_component::<Inventory>(&oid)
        .unwrap()
        .count_of(item_id)
}

fn enchant_of(world: &World, oid: i32, item_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<Inventory>(&oid)
        .unwrap()
        .first_of_item(item_id)
        .map(|it| it.enchant_level)
}

fn set_enchant(world: &mut World, oid: i32, object_id: i32, level: i32) {
    world
        .objects
        .get_component_mut::<Inventory>(&oid)
        .unwrap()
        .set_enchant_level(object_id, level);
}

fn set_sell_list(object_id: i32, count: i32, price: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(cop::SET_PRIVATE_STORE_LIST_SELL);
    w.write_i32(0); // not a package
    w.write_i32(1);
    w.write_i32(object_id);
    w.write_i32(count);
    w.write_i32(price);
    w.into_bytes()
}

fn store_buy(seller: i32, lines: &[(i32, i32, i32)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_PRIVATE_STORE_BUY);
    w.write_i32(seller);
    w.write_i32(lines.len() as i32);
    for &(object_id, count, price) in lines {
        w.write_i32(object_id);
        w.write_i32(count);
        w.write_i32(price);
    }
    w.into_bytes()
}

/// `SetPrivateStoreListBuy` with the enchant the client claims for each line.
fn set_buy_list(lines: &[(i32, i16, i32, i32)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(cop::SET_PRIVATE_STORE_LIST_BUY);
    w.write_i32(lines.len() as i32);
    for &(item_id, enchant, count, price) in lines {
        w.write_i32(item_id);
        w.write_i16(enchant);
        w.write_i16(0);
        w.write_i32(count);
        w.write_i32(price);
    }
    w.into_bytes()
}

fn store_sell(owner: i32, lines: &[(i32, i32, i32, i32)]) -> Vec<u8> {
    store_sell_enchanted(owner, 0, lines)
}

fn store_sell_enchanted(owner: i32, enchant: i16, lines: &[(i32, i32, i32, i32)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_PRIVATE_STORE_SELL);
    w.write_i32(owner);
    w.write_i32(lines.len() as i32);
    for &(object_id, item_id, count, price) in lines {
        w.write_i32(object_id);
        w.write_i32(item_id);
        w.write_i16(enchant);
        w.write_i16(0);
        w.write_i32(count);
        w.write_i32(price);
    }
    w.into_bytes()
}

/// Nobody gets more than the store offers, also not by naming an item twice.
#[test]
fn a_store_sells_no_more_than_it_offers() {
    use server_packets::sm_ids;
    let mut world = commerce_world();
    let _seller_rx = ingame_player_access(&mut world, 1, 9600, 0);
    let mut buyer_rx = ingame_player_access(&mut world, 2, 9601, 0);
    let sword = inventory::add_inventory_item(&mut world, 9600, SHORT_SWORD, 1).unwrap()[0];
    set_enchant(&mut world, 9600, sword, 5);
    inventory::add_inventory_item(&mut world, 9601, 57, 1_000).unwrap();
    on_packet(&mut world, 1, set_sell_list(sword, 1, 100));

    on_packet(
        &mut world,
        2,
        store_buy(9600, &[(sword, 1, 100), (sword, 1, 100)]),
    );
    assert_eq!(count_of(&world, 9601, SHORT_SWORD), 0);
    assert!(has_sm(&drain(&mut buyer_rx), sm_ids::INCORRECT_ITEM_COUNT));

    on_packet(&mut world, 2, store_buy(9600, &[(sword, 1, 100)]));
    assert_eq!(count_of(&world, 9601, SHORT_SWORD), 1, "one sword bought");
    assert_eq!(
        enchant_of(&world, 9601, SHORT_SWORD),
        Some(5),
        "the seller's +5"
    );
    assert_eq!(count_of(&world, 9601, 57), 900, "paid once");
    assert_eq!(count_of(&world, 9600, SHORT_SWORD), 0);
    assert_eq!(count_of(&world, 9600, 57), 100);

    drain(&mut buyer_rx);
    on_packet(&mut world, 2, store_buy(9600, &[(sword, 1, 100)]));
    assert!(has_sm(
        &drain(&mut buyer_rx),
        sm_ids::PRIVATE_STORE_ALREADY_CLOSED
    ));
}

#[test]
fn a_store_cannot_be_bought_from_afar() {
    let mut world = commerce_world();
    let _seller_rx = ingame_player_access(&mut world, 1, 9600, 0);
    let _buyer_rx = ingame_player_access(&mut world, 2, 9601, 0);
    inventory::add_inventory_item(&mut world, 9600, CRYSTAL_D, 10).unwrap();
    inventory::add_inventory_item(&mut world, 9601, 57, 1_000).unwrap();
    let crystal = item_oid(&world, 9600, CRYSTAL_D);
    on_packet(&mut world, 1, set_sell_list(crystal, 4, 100));
    world
        .objects
        .get_component_mut::<Position>(&9601)
        .unwrap()
        .x += 5_000;

    on_packet(&mut world, 2, store_buy(9600, &[(crystal, 4, 100)]));

    assert_eq!(count_of(&world, 9601, CRYSTAL_D), 0, "nothing bought");
    assert_eq!(count_of(&world, 9601, 57), 1_000);
}

/// Whoever wants a +7 sword pays for a +7 sword only, whatever the seller's client claims.
#[test]
fn a_buy_store_takes_only_the_wanted_enchantment() {
    use server_packets::sm_ids;
    let mut world = commerce_world();
    let mut owner_rx = ingame_player_access(&mut world, 1, 9610, 0);
    let mut seller_rx = ingame_player_access(&mut world, 2, 9611, 0);
    inventory::add_inventory_item(&mut world, 9610, 57, 1_000).unwrap();
    let sword = inventory::add_inventory_item(&mut world, 9611, SHORT_SWORD, 1).unwrap()[0];
    on_packet(&mut world, 1, set_buy_list(&[(SHORT_SWORD, 7, 1, 100)]));

    let offer = [(sword, SHORT_SWORD, 1, 100)];
    on_packet(&mut world, 2, store_sell(9610, &offer));
    on_packet(&mut world, 2, store_sell_enchanted(9610, 7, &offer));
    assert_eq!(count_of(&world, 9610, SHORT_SWORD), 0, "it is only +0");

    set_enchant(&mut world, 9611, sword, 7);
    drain(&mut owner_rx);
    drain(&mut seller_rx);
    on_packet(&mut world, 2, store_sell_enchanted(9610, 7, &offer));
    assert_eq!(enchant_of(&world, 9610, SHORT_SWORD), Some(7));
    assert_eq!(count_of(&world, 9611, 57), 100);
    assert!(has_sm(
        &drain(&mut owner_rx),
        sm_ids::YOU_HAVE_PURCHASED_S2_S3_FROM_S1
    ));
    assert!(has_sm(&drain(&mut seller_rx), sm_ids::S1_PURCHASED_S2_S3));
}

/// Two lines of 5 crystals from a seller who has only 5 must cost the price of 5.
#[test]
fn a_buy_store_pays_only_for_what_moved() {
    let mut world = commerce_world();
    let _owner_rx = ingame_player_access(&mut world, 1, 9610, 0);
    let _seller_rx = ingame_player_access(&mut world, 2, 9611, 0);
    inventory::add_inventory_item(&mut world, 9610, 57, 2_000).unwrap();
    inventory::add_inventory_item(&mut world, 9611, CRYSTAL_D, 5).unwrap();
    let crystal = item_oid(&world, 9611, CRYSTAL_D);
    on_packet(&mut world, 1, set_buy_list(&[(CRYSTAL_D, 0, 10, 100)]));

    on_packet(
        &mut world,
        2,
        store_sell(
            9610,
            &[(crystal, CRYSTAL_D, 5, 100), (crystal, CRYSTAL_D, 5, 100)],
        ),
    );

    assert_eq!(count_of(&world, 9610, CRYSTAL_D), 5, "the five held moved");
    assert_eq!(
        count_of(&world, 9611, 57),
        500,
        "and were paid for, no more"
    );
    assert_eq!(count_of(&world, 9610, 57), 1_500);
}

/// A sale fills the line whose price it names, not the first of its item.
#[test]
fn a_buy_store_fills_the_line_at_the_named_price() {
    let mut world = commerce_world();
    let _owner_rx = ingame_player_access(&mut world, 1, 9610, 0);
    let _seller_rx = ingame_player_access(&mut world, 2, 9611, 0);
    inventory::add_inventory_item(&mut world, 9610, 57, 5_000).unwrap();
    inventory::add_inventory_item(&mut world, 9611, CRYSTAL_D, 5).unwrap();
    let crystal = item_oid(&world, 9611, CRYSTAL_D);
    let wanted = [(CRYSTAL_D, 0, 10, 100), (CRYSTAL_D, 0, 10, 200)];
    on_packet(&mut world, 1, set_buy_list(&wanted));

    on_packet(
        &mut world,
        2,
        store_sell(9610, &[(crystal, CRYSTAL_D, 5, 200)]),
    );

    assert_eq!(count_of(&world, 9611, 57), 1_000);
    let lines: Vec<_> = world
        .objects
        .get_component::<model::components::commerce::PrivateBuyStore>(&9610)
        .unwrap()
        .items
        .iter()
        .map(|w| (w.price, w.count))
        .collect();
    assert_eq!(lines, [(100, 10), (200, 5)]);
}

fn one_int(opcode: u8, value: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcode);
    w.write_i32(value);
    w.into_bytes()
}

/// The partner must be within 150 units.
#[test]
fn a_trade_cannot_be_requested_from_afar() {
    let mut world = commerce_world();
    let mut a_rx = ingame_player_access(&mut world, 1, 9700, 0);
    let _b_rx = ingame_player_access(&mut world, 2, 9701, 0);
    world
        .objects
        .get_component_mut::<Position>(&9701)
        .unwrap()
        .x += 200;
    drain(&mut a_rx);

    on_packet(&mut world, 1, one_int(cop::TRADE_REQUEST, 9701));

    assert!(
        !world
            .objects
            .has_component::<model::components::commerce::PendingTrade>(&9701),
        "no request reached the partner"
    );
    assert!(has_system_message(
        &drain(&mut a_rx),
        server_packets::sm_ids::YOUR_TARGET_IS_OUT_OF_RANGE
    ));
}

/// A request ends after 15 seconds. The other player can then get new ones, and a late
/// "yes" does nothing.
#[test]
fn an_unanswered_trade_request_expires() {
    use crate::game_loop::commerce::trade::has_pending_trade;
    let mut world = commerce_world();
    let mut a_rx = ingame_player_access(&mut world, 1, 9700, 0);
    let _b_rx = ingame_player_access(&mut world, 2, 9701, 0);

    on_packet(&mut world, 1, one_int(cop::TRADE_REQUEST, 9701));
    advance_ticks(&mut world, 149);
    assert!(has_pending_trade(&world, 9701));
    advance_ticks(&mut world, 1);
    assert!(!has_pending_trade(&world, 9701));

    drain(&mut a_rx);
    on_packet(&mut world, 2, one_int(cop::ANSWER_TRADE_REQUEST, 1));
    assert!(
        !world
            .objects
            .has_component::<model::components::commerce::Trade>(&9700)
    );
    assert!(has_system_message(
        &drain(&mut a_rx),
        server_packets::sm_ids::S1_HAS_DENIED_YOUR_REQUEST_TO_TRADE
    ));
}

#[test]
fn a_trade_is_cancelled_when_the_partner_walked_away() {
    let mut world = commerce_world();
    let _a_rx = ingame_player_access(&mut world, 1, 9700, 0);
    let _b_rx = ingame_player_access(&mut world, 2, 9701, 0);
    inventory::add_inventory_item(&mut world, 9700, CRYSTAL_D, 10).unwrap();
    let crystal = item_oid(&world, 9700, CRYSTAL_D);
    on_packet(&mut world, 1, one_int(cop::TRADE_REQUEST, 9701));
    on_packet(&mut world, 2, one_int(cop::ANSWER_TRADE_REQUEST, 1));
    let mut w = PacketWriter::new();
    w.write_u8(cop::ADD_TRADE_ITEM);
    w.write_i32(0);
    w.write_i32(crystal);
    w.write_i32(4);
    on_packet(&mut world, 1, w.into_bytes());
    on_packet(&mut world, 2, one_int(cop::TRADE_DONE, 1));
    world
        .objects
        .get_component_mut::<Position>(&9701)
        .unwrap()
        .x += 200;

    on_packet(&mut world, 1, one_int(cop::TRADE_DONE, 1));

    assert_eq!(count_of(&world, 9700, CRYSTAL_D), 10, "nothing traded");
    assert!(
        !world
            .objects
            .has_component::<model::components::commerce::Trade>(&9700),
        "the trade was cancelled"
    );
}

fn wears(world: &World, oid: i32, object_id: i32) -> bool {
    let inventory = world.objects.get_component::<Inventory>(&oid).unwrap();
    inventory.paperdoll_slot_of(object_id).is_some()
}

#[test]
fn a_store_owner_cannot_use_items() {
    let mut world = commerce_world();
    let mut owner_rx = ingame_player_access(&mut world, 1, 9600, 0);
    let sword = inventory::add_inventory_item(&mut world, 9600, SHORT_SWORD, 1).unwrap()[0];
    on_packet(&mut world, 1, set_sell_list(sword, 1, 100));
    drain(&mut owner_rx);
    on_packet(&mut world, 1, use_item_packet(sword));
    assert!(!wears(&world, 9600, sword));
    assert!(has_system_message(
        &drain(&mut owner_rx),
        server_packets::sm_ids::ITEMS_ARE_NOT_AVAILABLE_FOR_A_PRIVATE_STORE_OR_PRIVATE_MANUFACTURE
    ));
}

#[test]
fn a_dead_player_cannot_use_items() {
    let mut world = commerce_world();
    let _rx = ingame_player_access(&mut world, 1, 9600, 0);
    let sword = inventory::add_inventory_item(&mut world, 9600, SHORT_SWORD, 1).unwrap()[0];
    let set_dead = |world: &mut World, dead: bool| {
        let vitals = world.objects.get_component_mut::<Vitals>(&9600);
        vitals.unwrap().dead = dead;
    };
    set_dead(&mut world, true);
    on_packet(&mut world, 1, use_item_packet(sword));
    assert!(!wears(&world, 9600, sword));
    set_dead(&mut world, false);
    world.tick += 20;
    on_packet(&mut world, 1, use_item_packet(sword));
    assert!(wears(&world, 9600, sword));
}

#[test]
fn a_store_needs_a_price_for_every_item() {
    let mut world = commerce_world();
    let mut owner_rx = ingame_player_access(&mut world, 1, 9600, 0);
    let sword = inventory::add_inventory_item(&mut world, 9600, SHORT_SWORD, 1).unwrap()[0];
    for packet in [
        set_sell_list(sword, 1, 0),
        set_buy_list(&[(SHORT_SWORD, 0, 1, 0)]),
    ] {
        drain(&mut owner_rx);
        on_packet(&mut world, 1, packet);
        assert!(has_system_message(
            &drain(&mut owner_rx),
            server_packets::sm_ids::INCORRECT_ITEM_PRICE
        ));
        let owner = world.objects.get_component::<crate::model::Player>(&9600);
        assert_eq!(owner.unwrap().store_type, 0);
    }
}
