//! What happens to a trade when an offered item is used up or changed before
//! the swap.

use super::*;
use crate::model::components::commerce::Trade;
use crate::model::components::space::Position;
use crate::model::inventory::Inventory;

const SELLER: i32 = 9700;
const BUYER: i32 = 9701;
const SELLER_CLIENT: u32 = 1;
const BUYER_CLIENT: u32 = 2;
const SHORT_SWORD: i32 = 1;
const LEATHER_BOOTS: i32 = 40;
const ADENA: i32 = 57;
const CRYSTAL_D: i32 = 1458;
const OFFERED_CRYSTALS: i64 = 4;
const PRICE_ADENA: i64 = 500;

struct OpenTrade {
    world: World,
    seller_rx: UnboundedReceiver<bytes::Bytes>,
    buyer_rx: UnboundedReceiver<bytes::Bytes>,
}

fn ints(opcode: u8, values: &[i32]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcode);
    for &value in values {
        w.write_i32(value);
    }
    w.into_bytes()
}

/// The seller holds 10 crystals, a sword, boots and 1000 adena, the buyer 1000
/// adena, and the trade window is open between them.
fn open_trade() -> OpenTrade {
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut seller_rx = ingame_player_access(&mut world, SELLER_CLIENT, SELLER, 0);
    let mut buyer_rx = ingame_player_access(&mut world, BUYER_CLIENT, BUYER, 0);
    for (owner, item_id, count) in [
        (SELLER, CRYSTAL_D, 10),
        (SELLER, SHORT_SWORD, 1),
        (SELLER, LEATHER_BOOTS, 1),
        (SELLER, ADENA, 1000),
        (BUYER, ADENA, 1000),
    ] {
        inventory::add_inventory_item(&mut world, owner, item_id, count).unwrap();
    }
    on_packet(
        &mut world,
        SELLER_CLIENT,
        ints(cop::TRADE_REQUEST, &[BUYER]),
    );
    on_packet(
        &mut world,
        BUYER_CLIENT,
        ints(cop::ANSWER_TRADE_REQUEST, &[1]),
    );
    drain(&mut seller_rx);
    drain(&mut buyer_rx);
    OpenTrade {
        world,
        seller_rx,
        buyer_rx,
    }
}

fn offer(world: &mut World, client_id: u32, owner: i32, item_id: i32, count: i64) {
    let object_id = item_oid(world, owner, item_id);
    on_packet(
        world,
        client_id,
        ints(cop::ADD_TRADE_ITEM, &[0, object_id, count as i32]),
    );
}

fn confirm(world: &mut World, client_id: u32) {
    on_packet(world, client_id, ints(cop::TRADE_DONE, &[1]));
}

fn is_trading(world: &World, player: i32) -> bool {
    world.objects.has_component::<Trade>(&player)
}

fn change_seller_inventory(world: &mut World, change: impl FnOnce(&mut Inventory)) {
    change(
        world
            .objects
            .get_component_mut::<Inventory>(&SELLER)
            .unwrap(),
    );
}

/// The seller offers `item_id`, the buyer pays, the seller confirms, then
/// `change` happens to the seller's inventory and the buyer confirms.
fn trade_with_a_late_change(item_id: i32, count: i64, change: impl FnOnce(&mut Inventory)) {
    let OpenTrade {
        mut world,
        mut seller_rx,
        mut buyer_rx,
    } = open_trade();
    offer(&mut world, SELLER_CLIENT, SELLER, item_id, count);
    offer(&mut world, BUYER_CLIENT, BUYER, ADENA, PRICE_ADENA);
    confirm(&mut world, SELLER_CLIENT);
    change_seller_inventory(&mut world, change);
    let seller_adena = count_of_item(&world, SELLER, ADENA);
    let seller_items = count_of_item(&world, SELLER, item_id);
    drain(&mut seller_rx);
    drain(&mut buyer_rx);

    confirm(&mut world, BUYER_CLIENT);

    assert_eq!(count_of_item(&world, BUYER, ADENA), 1000, "nothing paid");
    assert_eq!(count_of_item(&world, SELLER, ADENA), seller_adena);
    assert_eq!(count_of_item(&world, SELLER, item_id), seller_items);
    assert!(!is_trading(&world, SELLER) && !is_trading(&world, BUYER));
    for rx in [&mut seller_rx, &mut buyer_rx] {
        assert!(has_system_message(
            &drain(rx),
            server_packets::sm_ids::S1_HAS_CANCELED_THE_TRADE
        ));
    }
}

#[test]
fn a_trade_is_cancelled_when_part_of_the_offer_was_used_up() {
    trade_with_a_late_change(CRYSTAL_D, OFFERED_CRYSTALS, |inv| {
        inv.remove_item(CRYSTAL_D, 7);
    });
}

#[test]
fn a_trade_is_cancelled_when_the_offered_adena_was_spent() {
    trade_with_a_late_change(ADENA, 800, |inv| {
        inv.remove_item(ADENA, 300);
    });
}

#[test]
fn a_trade_is_cancelled_when_the_offered_item_is_gone() {
    trade_with_a_late_change(SHORT_SWORD, 1, |inv| {
        inv.remove_item(SHORT_SWORD, 1);
    });
}

#[test]
fn a_trade_is_cancelled_when_the_enchant_level_changed() {
    trade_with_a_late_change(SHORT_SWORD, 1, |inv| {
        let object_id = inv.first_of_item(SHORT_SWORD).unwrap().object_id;
        inv.set_enchant_level(object_id, 3);
    });
}

#[test]
fn a_trade_still_goes_through_when_only_the_rest_of_the_stack_was_used() {
    let OpenTrade { mut world, .. } = open_trade();
    offer(
        &mut world,
        SELLER_CLIENT,
        SELLER,
        CRYSTAL_D,
        OFFERED_CRYSTALS,
    );
    offer(&mut world, BUYER_CLIENT, BUYER, ADENA, PRICE_ADENA);
    confirm(&mut world, SELLER_CLIENT);
    change_seller_inventory(&mut world, |inv| {
        inv.remove_item(CRYSTAL_D, 6);
    });

    confirm(&mut world, BUYER_CLIENT);

    assert_eq!(count_of_item(&world, BUYER, CRYSTAL_D), OFFERED_CRYSTALS);
    assert_eq!(count_of_item(&world, SELLER, ADENA), 1000 + PRICE_ADENA);
}

/// C4: using (149), dropping, destroying and crystallizing (150) are refused.
#[test]
fn items_cannot_be_used_dropped_destroyed_or_crystallized_during_a_trade() {
    use server_packets::sm_ids::{
        YOU_CANNOT_DISCARD_OR_DESTROY_AN_ITEM_WHILE_TRADING_AT_A_PRIVATE_STORE as CANNOT_DISCARD,
        YOU_CANNOT_PICK_UP_OR_USE_ITEMS_WHILE_TRADING as CANNOT_USE,
    };
    let OpenTrade {
        mut world,
        mut seller_rx,
        ..
    } = open_trade();
    world
        .objects
        .get_component_mut::<SkillBook>(&SELLER)
        .unwrap()
        .0
        .insert(248, 5);
    let boots = item_oid(&world, SELLER, LEATHER_BOOTS);
    let sword = item_oid(&world, SELLER, SHORT_SWORD);
    let Position { x, y, z, .. } = *world.objects.get_component::<Position>(&SELLER).unwrap();
    for (packet, refusal) in [
        (ints(cop::USE_ITEM, &[sword, 0]), CANNOT_USE),
        (
            ints(cop::REQUEST_DROP_ITEM, &[boots, 1, x, y, z]),
            CANNOT_DISCARD,
        ),
        (ints(cop::REQUEST_DESTROY_ITEM, &[boots, 1]), CANNOT_DISCARD),
        (
            ints(cop::REQUEST_CRYSTALLIZE_ITEM, &[boots, 1]),
            CANNOT_DISCARD,
        ),
    ] {
        let opcode = packet[0];
        drain(&mut seller_rx);
        on_packet(&mut world, SELLER_CLIENT, packet);
        assert!(
            has_system_message(&drain(&mut seller_rx), refusal),
            "packet {opcode:#x} is refused"
        );
        assert_eq!(count_of_item(&world, SELLER, LEATHER_BOOTS), 1);
        assert!(
            world
                .objects
                .get_component::<Inventory>(&SELLER)
                .unwrap()
                .paperdoll_slot_of(sword)
                .is_none(),
            "the sword stays unequipped"
        );
    }
    assert!(is_trading(&world, SELLER), "the trade stays open");
}

#[test]
fn a_private_store_cannot_be_opened_during_a_trade() {
    let OpenTrade { mut world, .. } = open_trade();
    let sword = item_oid(&world, SELLER, SHORT_SWORD);

    on_packet(
        &mut world,
        SELLER_CLIENT,
        ints(cop::SET_PRIVATE_STORE_LIST_SELL, &[0, 1, sword, 1, 100]),
    );

    assert_eq!(
        world
            .objects
            .get_component::<Player>(&SELLER)
            .unwrap()
            .store_type,
        0
    );
}

/// C4 `RequestMultiSellChoose` closes the trade instead of refusing.
#[test]
fn a_multisell_exchange_closes_the_trade() {
    let OpenTrade { mut world, .. } = open_trade();

    on_packet(
        &mut world,
        SELLER_CLIENT,
        ints(cop::MULTI_SELL_CHOOSE, &[1, 1, 1]),
    );

    assert!(!is_trading(&world, SELLER) && !is_trading(&world, BUYER));
}

#[test]
fn dying_closes_the_trade() {
    let OpenTrade {
        mut world,
        mut buyer_rx,
        ..
    } = open_trade();

    crate::game_loop::death::player_do_die(&mut world, SELLER, SELLER);

    assert!(!is_trading(&world, SELLER) && !is_trading(&world, BUYER));
    assert!(has_system_message(
        &drain(&mut buyer_rx),
        server_packets::sm_ids::S1_HAS_CANCELED_THE_TRADE
    ));
}

#[test]
fn leaving_the_world_closes_the_partners_trade() {
    let OpenTrade { mut world, .. } = open_trade();

    on_packet(&mut world, SELLER_CLIENT, vec![cop::LOGOUT]);

    assert!(!is_trading(&world, BUYER));
}

/// C4 refuses the warehouse and the merchants without a message.
#[test]
fn nothing_is_stored_or_sold_to_a_merchant_during_a_trade() {
    const KEEPER: i32 = NPC_OID + 1;
    let OpenTrade { mut world, .. } = open_trade();
    add_test_npc(&mut world, NPC_OID, 30001, "Merchant", 70, 0, 0, 0);
    add_test_npc(&mut world, KEEPER, 30002, "Warehouse", 70, 0, 0, 0);
    handle_action(&mut world, SELLER_CLIENT, &action_body(NPC_OID, 0));
    world.objects.add_components(
        &SELLER,
        crate::model::components::player::LastFolkNpc(KEEPER),
    );
    let adena = item_oid(&world, SELLER, ADENA);
    let sword = item_oid(&world, SELLER, SHORT_SWORD);
    let deposit = ints(cop::SEND_WARE_HOUSE_DEPOSIT_LIST, &[1, adena, 400]);
    let sell = ints(cop::REQUEST_SELL_ITEM, &[0, 1, sword, SHORT_SWORD, 1]);

    on_packet(&mut world, SELLER_CLIENT, deposit.clone());
    on_packet(&mut world, SELLER_CLIENT, sell.clone());

    assert_eq!(count_of_item(&world, SELLER, ADENA), 1000);
    assert_eq!(count_of_item(&world, SELLER, SHORT_SWORD), 1);

    on_packet(&mut world, SELLER_CLIENT, ints(cop::TRADE_DONE, &[0]));
    on_packet(&mut world, SELLER_CLIENT, sell);
    assert_eq!(
        count_of_item(&world, SELLER, SHORT_SWORD),
        0,
        "the same sale works after the trade"
    );
    let adena_before_deposit = count_of_item(&world, SELLER, ADENA);
    on_packet(&mut world, SELLER_CLIENT, deposit);
    assert!(
        count_of_item(&world, SELLER, ADENA) < adena_before_deposit,
        "and so does the same deposit"
    );
}

#[test]
fn a_trading_player_cannot_buy_from_a_private_store() {
    const SHOPKEEPER: i32 = 9702;
    const SHOPKEEPER_CLIENT: u32 = 3;
    let OpenTrade { mut world, .. } = open_trade();
    let _shopkeeper_rx = ingame_player_access(&mut world, SHOPKEEPER_CLIENT, SHOPKEEPER, 0);
    inventory::add_inventory_item(&mut world, SHOPKEEPER, SHORT_SWORD, 1).unwrap();
    let sword = item_oid(&world, SHOPKEEPER, SHORT_SWORD);
    on_packet(
        &mut world,
        SHOPKEEPER_CLIENT,
        ints(cop::SET_PRIVATE_STORE_LIST_SELL, &[0, 1, sword, 1, 100]),
    );
    let buy = ints(
        cop::REQUEST_PRIVATE_STORE_BUY,
        &[SHOPKEEPER, 1, sword, 1, 100],
    );

    on_packet(&mut world, BUYER_CLIENT, buy.clone());
    assert_eq!(count_of_item(&world, BUYER, ADENA), 1000);

    on_packet(&mut world, BUYER_CLIENT, ints(cop::TRADE_DONE, &[0]));
    on_packet(&mut world, BUYER_CLIENT, buy);
    assert_eq!(count_of_item(&world, BUYER, ADENA), 900);
}

/// An enchant scroll picked before the trade cannot be spent on the offer.
#[test]
fn an_offered_weapon_cannot_be_enchanted() {
    let OpenTrade {
        mut world,
        mut seller_rx,
        ..
    } = open_trade();
    offer(&mut world, SELLER_CLIENT, SELLER, SHORT_SWORD, 1);
    let sword = item_oid(&world, SELLER, SHORT_SWORD);
    let crystals = item_oid(&world, SELLER, CRYSTAL_D);
    world.objects.add_components(
        &SELLER,
        crate::model::components::commerce::EnchantRequest {
            scroll_oid: crystals,
        },
    );
    drain(&mut seller_rx);

    on_packet(
        &mut world,
        SELLER_CLIENT,
        ints(cop::REQUEST_ENCHANT_ITEM, &[sword]),
    );

    assert!(has_system_message(
        &drain(&mut seller_rx),
        server_packets::sm_ids::YOU_CANNOT_ENCHANT_WHILE_OPERATING_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP
    ));
    assert_eq!(count_of_item(&world, SELLER, SHORT_SWORD), 1);
}

#[test]
fn packages_withdrawals_and_fittings_are_refused_during_a_trade() {
    let OpenTrade {
        mut world,
        mut seller_rx,
        ..
    } = open_trade();
    let adena = item_oid(&world, SELLER, ADENA);
    for packet in [
        ints(cop::REQUEST_PACKAGE_SEND, &[BUYER, 1, adena, 400]),
        ints(cop::SEND_WARE_HOUSE_WITH_DRAW_LIST, &[1, adena, 400]),
        ints(cop::REQUEST_PREVIEW_ITEM, &[0, 1, 0]),
    ] {
        let opcode = packet[0];
        drain(&mut seller_rx);
        on_packet(&mut world, SELLER_CLIENT, packet);
        assert_eq!(
            drain(&mut seller_rx),
            [server_packets::action_failed()],
            "packet {opcode:#x} is refused"
        );
    }
}

#[test]
fn a_second_trade_request_does_not_replace_the_first_one() {
    use server_packets::sm_ids;
    let (mut world, ..) = test_world();
    let mut first_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut target_rx = ingame_player(&mut world, 2, 3002, 20, 0, 0);
    let mut second_rx = ingame_player(&mut world, 3, 3003, 40, 0, 0);
    let ask = |world: &mut World, client_id: u32, target: i32| {
        on_packet(world, client_id, ints(cop::TRADE_REQUEST, &[target]));
    };
    drain(&mut first_rx);
    ask(&mut world, 1, 3001);
    assert!(has_system_message(
        &drain(&mut first_rx),
        sm_ids::THAT_IS_THE_INCORRECT_TARGET
    ));

    ask(&mut world, 1, 3002);
    drain(&mut second_rx);
    ask(&mut world, 3, 3002);
    assert!(has_system_message(
        &drain(&mut second_rx),
        sm_ids::S1_IS_BUSY_PLEASE_TRY_AGAIN_LATER
    ));
    drain(&mut target_rx);
    ask(&mut world, 2, 3003);
    assert!(has_system_message(
        &drain(&mut target_rx),
        sm_ids::YOU_ARE_ALREADY_TRADING_WITH_SOMEONE
    ));

    on_packet(&mut world, 2, ints(cop::ANSWER_TRADE_REQUEST, &[1]));
    assert!(is_trading(&world, 3001) && is_trading(&world, 3002));
    assert!(!is_trading(&world, 3003));
}

#[test]
fn confirming_a_trade_puts_the_enchant_scroll_back() {
    let OpenTrade { mut world, .. } = open_trade();
    let scroll = item_oid(&world, SELLER, CRYSTAL_D);
    world.objects.add_components(
        &SELLER,
        crate::model::components::commerce::EnchantRequest { scroll_oid: scroll },
    );
    on_packet(&mut world, SELLER_CLIENT, ints(cop::TRADE_DONE, &[1]));
    assert!(!crate::game_loop::items::enchant::has_active_enchant(
        &world, SELLER
    ));
    let trade = world
        .objects
        .get_component::<crate::model::components::commerce::Trade>(&SELLER);
    assert!(trade.unwrap().confirmed);
}
