//! Player-to-player commerce: private sell and buy stores, package stores,
//! direct trade, and the shop bypass.

use super::*;

/// The amount healed is `power + sqrt(2 * mAtk)`.
#[test]
fn heal_on_other_restores_hp_with_formula() {
    let (mut world, ..) = cast_test_world();
    let mut _a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let mut b_rx = ingame_caster(&mut world, 2, 3002, 100, 0);
    world
        .objects
        .get_component_mut::<Vitals>(&3002)
        .unwrap()
        .cur_hp = 50.0;
    handle_action(&mut world, 1, &action_body(3002, 0));
    drain(&mut b_rx);

    // TARGET-type skills need no ctrl.
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1015, false));
    assert!(world.objects.has_component::<Casting>(&3001));
    drain(&mut b_rx); // ExRotation + MagicSkillUse

    advance_ticks(&mut world, 10); // hit 500 ms + cancel 500 ms

    let heal = formulas::heal::calc_heal(83.0, pcs(&world, 3001).m_atk, false, false, 0, false);
    assert!(
        heal > 50.0,
        "sanity: heal ({heal}) overflows the missing 50 HP"
    );
    assert_eq!(
        pvit(&world, 3002).cur_hp,
        100.0,
        "overheal clamped at max HP"
    );
    assert_eq!(
        b_rx.try_recv().unwrap()[0],
        server_packets::opcodes::MAGIC_SKILL_LAUNCHED
    );
    assert_eq!(
        sm_id(&b_rx.try_recv().unwrap()),
        server_packets::sm_ids::S2_HP_HAS_BEEN_RESTORED_BY_S1
    );
    assert_eq!(
        b_rx.try_recv().unwrap()[0],
        server_packets::opcodes::STATUS_UPDATE
    );
}

/// The window contains the adena, the list id and the products. Selling has its own command
/// and window.
#[test]
fn buy_bypass_opens_buy_and_sell_tabs() {
    let (mut world, _db_rx, mut rx) = shop_world();
    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_Buy 3"));
    let pkts = drain(&mut rx);
    let lists: Vec<_> = pkts
        .iter()
        .filter(|p| p[0] == server_packets::opcodes::BUY_LIST)
        .collect();
    assert_eq!(lists.len(), 1, "one BuyList window");
    let buy = lists[0];
    assert_eq!(
        i32::from_le_bytes(buy[1..5].try_into().unwrap()),
        1000,
        "money"
    );
    assert_eq!(
        i32::from_le_bytes(buy[5..9].try_into().unwrap()),
        3,
        "list id"
    );
    assert_eq!(
        i16::from_le_bytes(buy[9..11].try_into().unwrap()),
        2,
        "both products"
    );

    // A non-merchant NPC refuses the same bypass.
    add_test_npc(&mut world, NPC_OID + 1, 30002, "Folk", 5, 120, 0, 0);
    bypass_from_open_page(&mut world, 1, &format!("npc_{}_Buy 3", NPC_OID + 1));
    let pkts = drain(&mut rx);
    assert!(
        !pkts
            .iter()
            .any(|p| p[0] == server_packets::opcodes::BUY_LIST)
    );
}

/// A private sell store: the owner sets a list (store activates + store byte),
/// and a buyer purchases — items move seller→buyer, adena buyer→seller.
#[test]
fn private_store_sell_and_buy() {
    use crate::model::inventory::Inventory;
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut seller_rx = ingame_player_access(&mut world, 1, 9600, 0);
    let mut buyer_rx = ingame_player_access(&mut world, 2, 9601, 0);
    drain(&mut seller_rx);
    drain(&mut buyer_rx);
    // Seller has 10 Crystal (D); buyer has 1000 adena.
    inventory::add_inventory_item(&mut world, 9600, 1458, 10).unwrap();
    inventory::add_inventory_item(&mut world, 9601, 57, 1000).unwrap();
    let crystal_oid = item_oid(&world, 9600, 1458);

    // Seller sets the store: sell 4 crystals at 100 adena each.
    let mut w = PacketWriter::new();
    w.write_u8(cop::SET_PRIVATE_STORE_LIST_SELL);
    w.write_i32(0); // not package
    w.write_i32(1); // one line
    w.write_i32(crystal_oid);
    w.write_i32(4);
    w.write_i32(100);
    on_packet(&mut world, 1, w.into_bytes());
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&9600)
            .unwrap()
            .store_type,
        1,
        "store active"
    );
    assert_eq!(
        world
            .objects
            .get_component::<model::components::commerce::PrivateStore>(&9600)
            .unwrap()
            .items
            .len(),
        1
    );

    // Buyer buys all 4.
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_PRIVATE_STORE_BUY);
    w.write_i32(9600); // seller
    w.write_i32(1);
    w.write_i32(crystal_oid);
    w.write_i32(4);
    w.write_i32(100);
    on_packet(&mut world, 2, w.into_bytes());

    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&9601)
            .unwrap()
            .count_of(1458),
        4,
        "buyer got 4 crystals"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&9601)
            .unwrap()
            .count_of(57),
        600,
        "buyer paid 400"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&9600)
            .unwrap()
            .count_of(1458),
        6,
        "seller has 6 left"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&9600)
            .unwrap()
            .count_of(57),
        400,
        "seller earned 400"
    );
    // Store emptied of its offered stock → closed.
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&9600)
            .unwrap()
            .store_type,
        0,
        "store closed when sold out"
    );
}

/// A full player-to-player trade: request → accept → both add items → both
/// confirm → the offered items swap.
#[test]
fn player_trade_swaps_items() {
    use crate::model::inventory::Inventory;
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut a_rx = ingame_player_access(&mut world, 1, 9700, 0);
    let mut b_rx = ingame_player_access(&mut world, 2, 9701, 0);
    drain(&mut a_rx);
    drain(&mut b_rx);
    inventory::add_inventory_item(&mut world, 9700, 1458, 10).unwrap(); // A: Crystal D
    inventory::add_inventory_item(&mut world, 9701, 1459, 10).unwrap(); // B: Crystal C
    let a_oid = item_oid(&world, 9700, 1458);
    let b_oid = item_oid(&world, 9701, 1459);
    let one_int = |op: u8, v: i32| {
        let mut w = PacketWriter::new();
        w.write_u8(op);
        w.write_i32(v);
        w.into_bytes()
    };
    let add = |oid: i32, n: i64| {
        let mut w = PacketWriter::new();
        w.write_u8(cop::ADD_TRADE_ITEM);
        w.write_i32(0);
        w.write_i32(oid);
        w.write_i32(n as i32);
        w.into_bytes()
    };

    // A requests, B accepts → both in a trade.
    on_packet(&mut world, 1, one_int(cop::TRADE_REQUEST, 9701));
    assert_eq!(
        world
            .objects
            .get_component::<model::components::commerce::PendingTrade>(&9701)
            .map(|p| p.from),
        Some(9700)
    );
    on_packet(&mut world, 2, one_int(cop::ANSWER_TRADE_REQUEST, 1));
    assert_eq!(
        world
            .objects
            .get_component::<model::components::commerce::Trade>(&9700)
            .unwrap()
            .partner,
        9701
    );

    // A offers 4 Crystal D, B offers 3 Crystal C.
    on_packet(&mut world, 1, add(a_oid, 4));
    on_packet(&mut world, 2, add(b_oid, 3));
    assert_eq!(
        world
            .objects
            .get_component::<model::components::commerce::Trade>(&9700)
            .unwrap()
            .items[0]
            .count,
        4
    );

    // Both confirm → swap.
    on_packet(&mut world, 1, one_int(cop::TRADE_DONE, 1));
    on_packet(&mut world, 2, one_int(cop::TRADE_DONE, 1));

    let a_inv = |w: &World, id: i32| {
        w.objects
            .get_component::<Inventory>(&9700)
            .unwrap()
            .count_of(id)
    };
    let b_inv = |w: &World, id: i32| {
        w.objects
            .get_component::<Inventory>(&9701)
            .unwrap()
            .count_of(id)
    };
    assert_eq!(
        (a_inv(&world, 1458), a_inv(&world, 1459)),
        (6, 3),
        "A: -4 D, +3 C"
    );
    assert_eq!(
        (b_inv(&world, 1458), b_inv(&world, 1459)),
        (4, 7),
        "B: +4 D, -3 C"
    );
    assert!(
        !world
            .objects
            .has_component::<model::components::commerce::Trade>(&9700),
        "trade closed"
    );
    assert!(
        !world
            .objects
            .has_component::<model::components::commerce::Trade>(&9701),
        "trade closed"
    );
}

/// A `SetPrivateStoreListBuy` packet. Each line has the item id, two shorts, the count and
/// the price.
fn set_buy_list(lines: &[(i32, i64, i64)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(cop::SET_PRIVATE_STORE_LIST_BUY);
    w.write_i32(lines.len() as i32);
    for &(item_id, count, price) in lines {
        w.write_i32(item_id);
        w.write_i16(0); // enchant
        w.write_i16(0); // unknown
        w.write_i32(count as i32);
        w.write_i32(price as i32);
    }
    w.into_bytes()
}

/// A `RequestPrivateStoreSell` packet. It has the owner of the store and lines with object
/// id, item id, two shorts, count and price.
fn store_sell_body(store_player: i32, lines: &[(i32, i32, i64, i64)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_PRIVATE_STORE_SELL);
    w.write_i32(store_player);
    w.write_i32(lines.len() as i32);
    for &(object_id, item_id, count, price) in lines {
        w.write_i32(object_id);
        w.write_i32(item_id);
        w.write_i16(0); // enchant
        w.write_i16(0); // unknown
        w.write_i32(count as i32);
        w.write_i32(price as i32);
    }
    w.into_bytes()
}

/// The owner posts the wanted items, and customers sell to the store.
#[test]
fn private_buy_store_takes_items_and_pays_out() {
    use crate::model::inventory::Inventory;
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut owner_rx = ingame_player_access(&mut world, 1, 9610, 0);
    let mut seller_rx = ingame_player_access(&mut world, 2, 9611, 0);
    drain(&mut owner_rx);
    drain(&mut seller_rx);
    // The buyer has 1000 adena to spend; the seller has 10 D-grade crystals.
    inventory::add_inventory_item(&mut world, 9610, 57, 1000).unwrap();
    inventory::add_inventory_item(&mut world, 9611, 1458, 10).unwrap();
    let crystal_oid = item_oid(&world, 9611, 1458);

    // Wanted: 4 crystals at 100 adena each (400 total, affordable).
    on_packet(&mut world, 1, set_buy_list(&[(1458, 4, 100)]));
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&9610)
            .unwrap()
            .store_type,
        3,
        "the buy store is open"
    );

    // The customer offers ten, but only four are wanted — the rest stay put.
    on_packet(
        &mut world,
        2,
        store_sell_body(9610, &[(crystal_oid, 1458, 10, 100)]),
    );
    {
        let seller_inv = world.objects.get_component::<Inventory>(&9611).unwrap();
        assert_eq!(
            seller_inv.count_of(1458),
            6,
            "only the four wanted changed hands"
        );
        assert_eq!(
            seller_inv.count_of(57),
            400,
            "and were paid for at 100 each"
        );
    }
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&9610)
            .unwrap()
            .store_type,
        0,
        "a filled buy store closes"
    );

    // Re-open a smaller store and fill it in two goes.
    on_packet(&mut world, 1, set_buy_list(&[(1458, 4, 100)]));
    on_packet(
        &mut world,
        2,
        store_sell_body(9610, &[(crystal_oid, 1458, 3, 100)]),
    );
    let seller_inv = world.objects.get_component::<Inventory>(&9611).unwrap();
    assert_eq!(
        seller_inv.count_of(1458),
        3,
        "three more crystals handed over"
    );
    assert_eq!(seller_inv.count_of(57), 700, "paid 300 more adena");
    let owner_inv = world.objects.get_component::<Inventory>(&9610).unwrap();
    assert_eq!(owner_inv.count_of(1458), 7, "the owner received them");
    assert_eq!(owner_inv.count_of(57), 300, "and spent 300 more");
    // One line still wanted, so the store stays open.
    assert_eq!(
        world
            .objects
            .get_component::<model::components::commerce::PrivateBuyStore>(&9610)
            .unwrap()
            .items[0]
            .count,
        1,
        "one crystal still wanted"
    );

    // Filling the last one closes the store.
    on_packet(
        &mut world,
        2,
        store_sell_body(9610, &[(crystal_oid, 1458, 1, 100)]),
    );
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&9610)
            .unwrap()
            .store_type,
        0,
        "a filled buy store closes"
    );
}

/// A buy store may not ask for more than the owner can pay for.
#[test]
fn private_buy_store_refuses_an_unaffordable_list() {
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut rx = ingame_player_access(&mut world, 1, 9612, 0);
    drain(&mut rx);
    inventory::add_inventory_item(&mut world, 9612, 57, 100).unwrap();

    // 10 × 100 = 1000 adena wanted, but only 100 in the purse.
    on_packet(&mut world, 1, set_buy_list(&[(1458, 10, 100)]));

    assert_eq!(
        world
            .objects
            .get_component::<Player>(&9612)
            .unwrap()
            .store_type,
        0,
        "the store never opened"
    );
    assert!(
        has_system_message(
            &drain(&mut rx),
            server_packets::sm_ids::THE_PURCHASE_PRICE_IS_HIGHER_THAN_THE_AMOUNT_OF_MONEY_THAT_YOU_HAVE_AND_SO_YOU_CANNOT_OPEN_A_PERSONAL_STORE
        ),
        "and the client is told why"
    );
}

/// The wanted list is capped by `MaxPvtStoreBuySlots*` (4 for a non-Dwarf).
#[test]
fn private_buy_store_enforces_the_slot_limit() {
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut rx = ingame_player_access(&mut world, 1, 9613, 0);
    drain(&mut rx);
    inventory::add_inventory_item(&mut world, 9613, 57, 1_000_000).unwrap();

    let five = [
        (1458, 1, 100),
        (1459, 1, 100),
        (1460, 1, 100),
        (1461, 1, 100),
        (1462, 1, 100),
    ];
    on_packet(&mut world, 1, set_buy_list(&five));
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&9613)
            .unwrap()
            .store_type,
        0,
        "five lines is one over the limit"
    );

    on_packet(&mut world, 1, set_buy_list(&five[..4]));
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&9613)
            .unwrap()
            .store_type,
        3,
        "four lines is fine"
    );
}

/// A package store sells all its items together. Buying only some of them is refused.
#[test]
fn package_store_is_all_or_nothing() {
    use crate::model::components::commerce::PrivateStore;
    use crate::model::inventory::Inventory;

    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4300_0000..0x4300_0200;
    let mut seller_rx = ingame_player_access(&mut world, 1, 9700, 0);
    let mut buyer_rx = ingame_player_access(&mut world, 2, 9701, 0);
    // Two distinct items so the package has two lines.
    inventory::add_inventory_item(&mut world, 9700, 1458, 5).unwrap(); // Crystal (D)
    inventory::add_inventory_item(&mut world, 9700, 1459, 5).unwrap(); // Crystal (C)
    inventory::add_inventory_item(&mut world, 9701, 57, 10_000).unwrap();
    let (a, b) = (item_oid(&world, 9700, 1458), item_oid(&world, 9700, 1459));
    drain(&mut seller_rx);
    drain(&mut buyer_rx);

    // The window opens with action 10. The client sets the package flag when it sends the
    // list.
    let mut act = PacketWriter::new();
    act.write_u8(cop::REQUEST_ACTION_USE);
    act.write_i32(10);
    act.write_i32(0);
    act.write_u8(0);
    on_packet(&mut world, 1, act.into_bytes());
    let manage = drain(&mut seller_rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::PRIVATE_STORE_MANAGE_LIST_SELL)
        .expect("the manage window");
    assert_eq!(
        i32::from_le_bytes([manage[5], manage[6], manage[7], manage[8]]),
        0,
        "opens the plain sell window"
    );

    // Open the package store with both lines.
    let mut w = PacketWriter::new();
    w.write_u8(cop::SET_PRIVATE_STORE_LIST_SELL);
    w.write_i32(1); // package sale
    w.write_i32(2);
    w.write_i32(a);
    w.write_i32(5);
    w.write_i32(100);
    w.write_i32(b);
    w.write_i32(5);
    w.write_i32(200);
    on_packet(&mut world, 1, w.into_bytes());
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&9700)
            .unwrap()
            .store_type,
        8,
        "PACKAGE_SELL"
    );
    assert!(
        world
            .objects
            .get_component::<PrivateStore>(&9700)
            .unwrap()
            .packaged
    );

    // Buying only one of the two lines is refused — nothing moves.
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_PRIVATE_STORE_BUY);
    w.write_i32(9700);
    w.write_i32(1);
    w.write_i32(a);
    w.write_i32(5);
    w.write_i32(100);
    on_packet(&mut world, 2, w.into_bytes());
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&9701)
            .unwrap()
            .count_of(57),
        10_000,
        "a partial package purchase pays nothing"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&9701)
            .unwrap()
            .count_of(1458),
        0,
        "…and delivers nothing"
    );

    // Taking the whole package works: 5×100 + 5×200 = 1500 adena.
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_PRIVATE_STORE_BUY);
    w.write_i32(9700);
    w.write_i32(2);
    w.write_i32(a);
    w.write_i32(5);
    w.write_i32(100);
    w.write_i32(b);
    w.write_i32(5);
    w.write_i32(200);
    on_packet(&mut world, 2, w.into_bytes());

    let buyer = world.objects.get_component::<Inventory>(&9701).unwrap();
    assert_eq!(buyer.count_of(1458), 5, "first line delivered");
    assert_eq!(buyer.count_of(1459), 5, "second line delivered");
    assert_eq!(
        buyer.count_of(57),
        10_000 - 1_500,
        "and paid for as one lot"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&9700)
            .unwrap()
            .store_type,
        0,
        "the emptied store closes"
    );
}

/// The client asks for its item list while a shop window opens. An answer would draw the
/// inventory over the shop, so these requests are ignored for 1.5 s.
#[test]
fn a_shop_window_suppresses_item_list_refreshes_briefly() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);

    // Not blocked to begin with: a plain request is answered.
    drain(&mut rx);
    items::handle_request_item_list(&mut world, 1);
    assert!(
        !drain(&mut rx).is_empty(),
        "an unblocked item-list request is answered"
    );

    // Block, as opening a shop/warehouse does.
    inventory::block_inventory(&mut world, 3001);
    items::handle_request_item_list(&mut world, 1);
    assert!(
        drain(&mut rx).is_empty(),
        "the request is dropped while the window is opening"
    );

    // The block ends 1.5 s after the first window, even if a second one was opened
    // meanwhile.
    advance_ticks(&mut world, 16); // 1.6 s at 10 ticks/s
    assert!(
        !world.inventory_blocked.contains(&3001),
        "InventoryEnableTask lifted the block"
    );
    items::handle_request_item_list(&mut world, 1);
    assert!(
        !drain(&mut rx).is_empty(),
        "refreshes are answered again once the window has settled"
    );
}

/// The owner of a store sits until it closes.
#[test]
fn the_owner_of_a_private_store_sits() {
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let _rx = ingame_player_access(&mut world, 1, 9600, 0);
    inventory::add_inventory_item(&mut world, 9600, 1458, 10).unwrap();
    inventory::add_inventory_item(&mut world, 9600, 57, 1000).unwrap();
    let crystal_oid = item_oid(&world, 9600, 1458);
    let is_sitting = |world: &World| {
        world
            .objects
            .get_component::<Player>(&9600)
            .unwrap()
            .sitting
    };

    let sell_list = [0, 1, crystal_oid, 4, 100];
    let buy_list = [1, 1458, 0, 1, 100];
    for (open, list, close) in [
        (
            cop::SET_PRIVATE_STORE_LIST_SELL,
            &sell_list[..],
            cop::REQUEST_PRIVATE_STORE_QUIT_SELL,
        ),
        (
            cop::SET_PRIVATE_STORE_LIST_BUY,
            &buy_list[..],
            cop::REQUEST_PRIVATE_STORE_QUIT_BUY,
        ),
    ] {
        let mut w = PacketWriter::new();
        w.write_u8(open);
        list.iter().for_each(|&value| w.write_i32(value));
        on_packet(&mut world, 1, w.into_bytes());
        assert!(is_sitting(&world), "opened with {open:#x}");

        on_packet(&mut world, 1, vec![close]);
        advance_ticks(&mut world, 40);
        assert!(!is_sitting(&world), "closed with {close:#x}");
    }
}
