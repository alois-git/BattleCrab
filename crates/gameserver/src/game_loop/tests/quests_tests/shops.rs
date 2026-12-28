//! The NPC shop window: buying and selling (Interlude has no refund tab).

use super::*;

/// A purchase debits adena, adds the items, and answers with CT_0's
/// `StatusUpdate(CUR_LOAD)` / `ItemList` / "The transaction is complete." tail;
/// the guards
/// (wrong quantity, empty purse, no merchant target) refuse cleanly.
#[test]
fn request_buy_item_purchases_and_guards() {
    let (mut world, _db_rx, mut rx) = shop_world();

    // 1 Cloth Cap (100) + 5 potions (50) = 150 adena.
    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(41, 1), (1061, 5)]));
    assert_eq!(adena_of(&world, 3001), 850);
    assert_eq!(count_of_item(&world, 3001, 41), 1);
    assert_eq!(count_of_item(&world, 3001, 1061), 5);
    let pkts = drain(&mut rx);
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::ITEM_LIST),
        "ItemList"
    );
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::STATUS_UPDATE),
        "CUR_LOAD StatusUpdate"
    );
    assert!(
        ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::THE_TRANSACTION_IS_COMPLETE)
    );

    // Non-stackable quantity > 1: SM 1036, nothing purchased.
    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(41, 2)]));
    assert!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED)
    );
    assert_eq!(adena_of(&world, 3001), 850);

    // Too expensive: SM 279.
    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(1061, 100)]));
    assert!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA)
    );
    assert_eq!(adena_of(&world, 3001), 850);

    // Off-list item: no charge, and the probe now punishes (the illegal-action
    // warning line is the only reply — no inventory or trade packet).
    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(702, 1)]));
    let pkts = drain(&mut rx);
    assert!(
        !pkts
            .iter()
            .any(|p| p[0] == server_packets::opcodes::ITEM_LIST),
        "no ItemList"
    );
    assert_eq!(adena_of(&world, 3001), 850);

    // No merchant targeted: ActionFailed.
    handle_request_target_canceld(&mut world, 1, &target_canceld_body(true));
    drain(&mut rx);
    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(1061, 1)]));
    let pkts = drain(&mut rx);
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::ACTION_FAIL)
    );
    assert_eq!(adena_of(&world, 3001), 850);
}

/// A non-sellable item (`is_sellable=false`, e.g. the event Agathion
/// bracelets) is hidden from CT_0's `SellList` and refused by
/// `RequestSellItem`; sellable items sell for reference-price/2. (Interlude has
/// no refund tab, so nothing can be bought back.)
#[test]
fn sell_list_hides_unsellable_and_pays_half_price() {
    let (mut world, _db_rx, mut rx) = shop_world();
    for (item_id, name, sellable, stackable, price) in [
        (9001, "Agathion - Shiny (Event)", false, false, 0i64),
        (9002, "Sword of Test", true, false, 200),
        (9003, "Test Potion", true, true, 60),
    ] {
        world
            .data
            .item_data
            .insert_for_test(crate::data::item_data::template::ItemTemplate {
                item_id,
                name: name.into(),
                kind: crate::data::item_data::kinds::ItemKind::Etc,
                is_stackable: stackable,
                is_infinite: false,
                is_sellable: sellable,
                is_freightable: false,
                price,
                ..Default::default()
            });
    }
    inventory::add_inventory_item(&mut world, 3001, 9001, 1);
    inventory::add_inventory_item(&mut world, 3001, 9002, 1);
    inventory::add_inventory_item(&mut world, 3001, 9003, 10);
    let obj_of = |world: &World, item_id: i32| {
        world
            .objects
            .get_component::<Inventory>(&3001)
            .unwrap()
            .items()
            .iter()
            .find(|i| i.item_id == item_id)
            .unwrap()
            .object_id
    };
    let sword_oid = obj_of(&world, 9002);
    world
        .objects
        .get_component_mut::<Inventory>(&3001)
        .unwrap()
        .set_item_enchant(sword_oid, 5);
    drain(&mut rx);

    // The bracelet is invisible in the SellList; the sellables are priced /2.
    shop::show_sell_window(&mut world, 1, 3001);
    let sell = parse_sell_list(&sell_list_of(&drain(&mut rx)));
    assert!(!sell.iter().any(|&(id, _)| id == 9001), "unsellable hidden");
    assert!(sell.contains(&(9002, 100)), "sword at price/2");
    assert!(sell.contains(&(9003, 30)), "potion at price/2");

    // Selling the non-sellable bracelet is refused (Java skips it silently;
    // CT_0 still answers with the load/ItemList refresh and "transaction
    // complete", so only the inventory and adena prove nothing was sold).
    let bracelet_oid = obj_of(&world, 9001);
    shop::handle_request_sell_item(&mut world, 1, &sell_body(3, &[(bracelet_oid, 9001, 1)]));
    drain(&mut rx);
    assert_eq!(count_of_item(&world, 3001, 9001), 1);
    assert_eq!(adena_of(&world, 3001), 1000);

    // Sell the +5 sword and 4 potions: 100 + 4*30 = 220 adena.
    let potion_oid = obj_of(&world, 9003);
    shop::handle_request_sell_item(
        &mut world,
        1,
        &sell_body(3, &[(sword_oid, 9002, 1), (potion_oid, 9003, 4)]),
    );
    assert_eq!(adena_of(&world, 3001), 1220);
    assert_eq!(count_of_item(&world, 3001, 9002), 0);
    assert_eq!(count_of_item(&world, 3001, 9003), 6);
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::ITEM_LIST),
        "the sale refreshes the inventory"
    );
}

/// A sale that would pass 2,000,000,000 adena is refused as a whole.
#[test]
fn a_sale_over_the_adena_limit_sells_nothing() {
    const GEM: i32 = 9010;
    let (mut world, _db_rx, mut rx) = shop_world();
    world
        .data
        .item_data
        .insert_for_test(crate::data::item_data::template::ItemTemplate {
            item_id: GEM,
            name: "Gem".into(),
            kind: crate::data::item_data::kinds::ItemKind::Etc,
            is_stackable: true,
            is_sellable: true,
            price: 2_000_000,
            ..crate::data::item_data::template::ItemTemplate::for_test()
        });
    inventory::add_inventory_item(&mut world, 3001, GEM, 2_000);
    let gem_oid = item_oid(&world, 3001, GEM);
    drain(&mut rx);

    // 2,000 gems at 1,000,000 each, on top of the 1,000 adena already held.
    shop::handle_request_sell_item(&mut world, 1, &sell_body(3, &[(gem_oid, GEM, 2_000)]));
    assert_eq!(count_of_item(&world, 3001, GEM), 2_000);
    assert_eq!(adena_of(&world, 3001), 1_000);
    assert!(has_system_message(
        &drain(&mut rx),
        server_packets::sm_ids::YOU_HAVE_EXCEEDED_YOUR_OUT_OF_POCKET_ADENA_LIMIT
    ));

    shop::handle_request_sell_item(&mut world, 1, &sell_body(3, &[(gem_oid, GEM, 1_999)]));
    assert_eq!(count_of_item(&world, 3001, GEM), 1);
    assert_eq!(adena_of(&world, 3001), 1_999_001_000);
}

/// The CT_0 `SellList` among the drained packets.
fn sell_list_of(pkts: &[Vec<u8>]) -> Vec<u8> {
    pkts.iter()
        .find(|p| p[0] == server_packets::opcodes::SELL_LIST)
        .expect("SellList")
        .clone()
}

/// Parse a CT_0 `SellList` into `(item_id, unit price)` rows: opcode, adena
/// (i32), 0 (i32), count (i16), then per row type1(h) oid(d) itemId(d)
/// count(d) type2(h) custom1(h) bodyPart(d) enchant(h) custom2(h) 0(h)
/// price(d).
fn parse_sell_list(p: &[u8]) -> Vec<(i32, i32)> {
    let mut r = commons::network::PacketReader::new(&p[1..]);
    r.read_i32().unwrap();
    r.read_i32().unwrap();
    let n = r.read_i16().unwrap();
    (0..n)
        .map(|_| {
            r.read_i16().unwrap();
            r.read_i32().unwrap();
            let item_id = r.read_i32().unwrap();
            r.read_i32().unwrap();
            r.read_i16().unwrap();
            r.read_i16().unwrap();
            r.read_i32().unwrap();
            r.read_i16().unwrap();
            r.read_i16().unwrap();
            r.read_i16().unwrap();
            (item_id, r.read_i32().unwrap())
        })
        .collect()
}

/// `RequestSellItem` (0x37) sells inventory items to the targeted merchant for
/// reference-price/2 adena each.
#[test]
fn request_sell_item_pays_adena() {
    let (mut world, _db_rx, mut rx) = shop_world();
    world
        .data
        .item_data
        .insert_for_test(crate::data::item_data::template::ItemTemplate {
            trade_flags: Default::default(),
            pre_conditions: Vec::new(),
            is_oly_restricted: false,
            is_event_restricted: false,
            for_npc: false,
            change_weapon_id: 0,
            time: -1,
            duration: -1,
            immediate_effect: false,
            ex_immediate_effect: false,
            default_action: crate::data::item_data::kinds::ActionType::Other,
            item_id: 5000,
            name: "Trophy".into(),
            kind: crate::data::item_data::kinds::ItemKind::Etc,
            body_part: 0,
            weight: 0,
            is_stackable: true,
            is_infinite: false,
            type1: 4,
            type2: 5,
            is_quest_item: false,
            is_sellable: true,
            is_freightable: false,
            price: 200, // sells for 100 each
            handler: crate::data::item_data::kinds::ItemHandler::None,
            crystal_type: crate::data::item_data::kinds::CrystalType::None,
            crystal_count: 0,
            attack_radius: 40,
            attack_angle: 0,
            mp_consume: 0,
            reduced_mp_consume: 0,
            reduced_mp_consume_chance: 0,
            reuse_delay: 0,
            capsuled_items: Vec::new(),
            extractable_count_min: 0,
            extractable_count_max: 0,
            item_skills: Vec::new(),
            etc_item_type: crate::data::item_data::kinds::EtcItemType::Other,
            enchant_enabled: false,
            is_magic_weapon: false,
        });
    inventory::add_inventory_item(&mut world, 3001, 5000, 10).expect("trophies");
    let oid = item_oid(&world, 3001, 5000);
    drain(&mut rx);

    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_SELL_ITEM);
    w.write_i32(3); // list id
    w.write_i32(1); // one line
    w.write_i32(oid);
    w.write_i32(5000);
    w.write_i32(4);
    on_packet(&mut world, 1, w.into_bytes());

    assert_eq!(count_of_item(&world, 3001, 5000), 6, "4 sold");
    assert_eq!(adena_of(&world, 3001), 1000 + 400, "paid 4 × (200/2)");
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::ITEM_LIST),
        "ItemList sent"
    );
}
