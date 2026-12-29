//! Warehouse, freight (including a send to an offline character) and
//! crystallizing.

use super::*;

/// A warehouse keeper next to the player, recorded as their last folk NPC:
/// what a deposit or withdrawal is made at.
fn keeper_beside(world: &mut World, player_oid: i32) {
    add_test_npc(world, NPC_OID, 30001, "Warehouse", 70, 0, 0, 0);
    world.objects.add_components(
        &player_oid,
        crate::model::components::player::LastFolkNpc(NPC_OID),
    );
}

/// Warehouse deposit → the item moves inventory→warehouse for a 30-adena fee;
/// withdraw moves it back; and the save gathers both containers with the right
/// `loc`s (so a deposit survives relog).
#[test]
fn warehouse_deposit_withdraw_and_persist() {
    use crate::model::inventory::{Inventory, Warehouse};
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0100;
    let mut rx = ingame_player_access(&mut world, 1, 9400, 0);
    keeper_beside(&mut world, 9400);
    drain(&mut rx);
    inventory::add_inventory_item(&mut world, 9400, 57, 1000).expect("adena");
    let inv_adena = |w: &World| {
        w.objects
            .get_component::<Inventory>(&9400)
            .unwrap()
            .count_of(57)
    };
    let wh_adena = |w: &World| {
        w.objects
            .get_component::<Warehouse>(&9400)
            .unwrap()
            .0
            .count_of(57)
    };
    let adena_oid = item_oid(&world, 9400, 57);

    // Deposit 400.
    let mut w = PacketWriter::new();
    w.write_u8(cop::SEND_WARE_HOUSE_DEPOSIT_LIST);
    w.write_i32(1);
    w.write_i32(adena_oid);
    w.write_i32(400);
    on_packet(&mut world, 1, w.into_bytes());
    assert_eq!(inv_adena(&world), 570, "400 left inventory, and the 30 fee");
    assert_eq!(wh_adena(&world), 400, "400 in warehouse");

    // The whole persisted set carries both containers with distinct locs.
    let save = build_save_data(&world, 9400).expect("save");
    let inv_row = save
        .items
        .iter()
        .find(|r| r.item_id == 57 && r.loc == "INVENTORY")
        .expect("inv adena row");
    let wh_row = save
        .items
        .iter()
        .find(|r| r.item_id == 57 && r.loc == "WAREHOUSE")
        .expect("wh adena row");
    assert_eq!((inv_row.count, wh_row.count), (570, 400));

    // Withdraw 150 back.
    let wh_oid = world
        .objects
        .get_component::<Warehouse>(&9400)
        .unwrap()
        .0
        .items()
        .iter()
        .find(|it| it.item_id == 57)
        .unwrap()
        .object_id;
    let mut w = PacketWriter::new();
    w.write_u8(cop::SEND_WARE_HOUSE_WITH_DRAW_LIST);
    w.write_i32(1);
    w.write_i32(wh_oid);
    w.write_i32(150);
    on_packet(&mut world, 1, w.into_bytes());
    assert_eq!(wh_adena(&world), 250, "150 withdrawn");
    assert_eq!(inv_adena(&world), 720, "back in inventory");
}

/// CT_0 `SendWareHouseDepositList` / `SendWareHouseWithDrawList` check the
/// keeper on every request: a window opened at one cannot be used from afar.
#[test]
fn the_warehouse_is_used_only_at_the_keeper() {
    use crate::model::inventory::{Inventory, Warehouse};
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0100;
    let mut rx = ingame_player_access(&mut world, 1, 9401, 0);
    add_test_npc(&mut world, NPC_OID, 30001, "Warehouse", 70, 5_000, 0, 0);
    world.objects.add_components(
        &9401,
        crate::model::components::player::LastFolkNpc(NPC_OID),
    );
    inventory::add_inventory_item(&mut world, 9401, 57, 1000).expect("adena");
    let adena_oid = item_oid(&world, 9401, 57);
    drain(&mut rx);

    let mut w = PacketWriter::new();
    w.write_u8(cop::SEND_WARE_HOUSE_DEPOSIT_LIST);
    w.write_i32(1);
    w.write_i32(adena_oid);
    w.write_i32(400);
    on_packet(&mut world, 1, w.into_bytes());

    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&9401)
            .unwrap()
            .count_of(57),
        1000,
        "nothing deposited, no fee"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Warehouse>(&9401)
            .unwrap()
            .0
            .count_of(57),
        0
    );
    assert!(has_system_message(
        &drain(&mut rx),
        server_packets::sm_ids::YOU_FAILED_AT_SENDING_THE_PACKAGE_BECAUSE_YOU_ARE_TOO_FAR_FROM_THE_WAREHOUSE
    ));
}

/// Crystallizing a D-grade item destroys it and yields its `crystal_count` of
/// Crystal (D-grade) (1458) — but only with the Crystallize skill.
#[test]
fn crystallize_item_yields_crystals_when_skilled() {
    use crate::model::inventory::Inventory;
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0100;
    // Leather Boots (40): D-grade with a crystal count.
    let cc = world.data.item_data.get(40).unwrap().crystal_count;
    assert!(cc > 0, "test item is crystallizable");

    let mut rx = ingame_player_access(&mut world, 1, 9500, 0);
    drain(&mut rx);
    inventory::add_inventory_item(&mut world, 9500, 40, 1).expect("boots");
    let boots_oid = item_oid(&world, 9500, 40);
    let crystallize = |oid: i32| -> Vec<u8> {
        let mut w = PacketWriter::new();
        w.write_u8(cop::REQUEST_CRYSTALLIZE_ITEM);
        w.write_i32(oid);
        w.write_i32(1);
        w.into_bytes()
    };

    // No skill → refused, boots keep.
    on_packet(&mut world, 1, crystallize(boots_oid));
    assert!(has_system_message(
        &drain(&mut rx),
        server_packets::sm_ids::YOU_MAY_NOT_CRYSTALLIZE_THIS_ITEM_YOUR_CRYSTALLIZATION_SKILL_LEVEL_IS_TOO_LOW
    ));
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&9500)
            .unwrap()
            .count_of(40),
        1,
        "no skill, no crystallize"
    );

    // Grant Crystallize (248) level 1, then crystallize.
    world
        .objects
        .get_component_mut::<SkillBook>(&9500)
        .unwrap()
        .0
        .insert(248, 1);
    for wrong_count in [0, 2] {
        let mut w = PacketWriter::new();
        w.write_u8(cop::REQUEST_CRYSTALLIZE_ITEM);
        w.write_i32(boots_oid);
        w.write_i32(wrong_count);
        on_packet(&mut world, 1, w.into_bytes());
        assert_eq!(count_of_item(&world, 9500, 40), 1);
        assert!(has_system_message(
            &drain(&mut rx),
            server_packets::sm_ids::YOU_CANNOT_DESTROY_IT_BECAUSE_THE_NUMBER_IS_INCORRECT
        ));
    }
    let set_dead = |world: &mut World, dead: bool| {
        let vitals = world.objects.get_component_mut::<Vitals>(&9500);
        vitals.unwrap().dead = dead;
    };
    set_dead(&mut world, true);
    on_packet(&mut world, 1, crystallize(boots_oid));
    assert_eq!(
        count_of_item(&world, 9500, 40),
        1,
        "dead players keep the boots"
    );
    set_dead(&mut world, false);
    drain(&mut rx);
    on_packet(&mut world, 1, crystallize(boots_oid));
    let out = drain(&mut rx);
    assert!(has_system_message(
        &out,
        server_packets::sm_ids::S1_HAS_BEEN_CRYSTALLIZED
    ));
    assert!(has_system_message(
        &out,
        server_packets::sm_ids::YOU_HAVE_EARNED_S2_S1_S
    ));
    let inv = world.objects.get_component::<Inventory>(&9500).unwrap();
    assert_eq!(inv.count_of(40), 0, "boots crystallized away");
    assert_eq!(
        inv.count_of(1458),
        cc as i64,
        "got crystal_count Crystal (D-grade)"
    );
}

/// Each enchant level adds crystals: the C4 server (`ItemCrystallizePacket`)
/// and CT_0 share the table, 11 per armour or jewel level and 90 per weapon
/// level for the D grade. Levels past +3 count triple, or double on a weapon.
#[test]
fn crystallizing_an_enchanted_item_adds_the_enchant_bonus() {
    const PLAYER: i32 = 9500;
    const CRYSTAL_D: i32 = 1458;
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0100;
    let _rx = ingame_player_access(&mut world, 1, PLAYER, 0);
    world
        .objects
        .get_component_mut::<SkillBook>(&PLAYER)
        .unwrap()
        .0
        .insert(248, 1);
    const LEATHER_BOOTS: i32 = 40;
    const RED_CRESCENT_EARRING: i32 = 847;
    const BASTARD_SWORD: i32 = 69;
    const SALAMANDER_SKIN_MAIL: i32 = 396;

    for (item_id, enchant_level, bonus) in [
        (LEATHER_BOOTS, 0, 0),
        (LEATHER_BOOTS, 3, 3 * 11),
        (LEATHER_BOOTS, 5, 9 * 11),
        (RED_CRESCENT_EARRING, 4, 6 * 11),
        (BASTARD_SWORD, 3, 3 * 90),
        (BASTARD_SWORD, 5, 7 * 90),
        (SALAMANDER_SKIN_MAIL, 3, 3 * 11),
        (SALAMANDER_SKIN_MAIL, 4, 4 * 11),
        (SALAMANDER_SKIN_MAIL, 5, 7 * 11),
    ] {
        let base = i64::from(world.data.item_data.get(item_id).unwrap().crystal_count);
        inventory::add_inventory_item(&mut world, PLAYER, item_id, 1).unwrap();
        let object_id = item_oid(&world, PLAYER, item_id);
        world
            .objects
            .get_component_mut::<crate::model::inventory::Inventory>(&PLAYER)
            .unwrap()
            .set_enchant_level(object_id, enchant_level);
        let crystals_before = count_of_item(&world, PLAYER, CRYSTAL_D);

        let mut w = PacketWriter::new();
        w.write_u8(cop::REQUEST_CRYSTALLIZE_ITEM);
        w.write_i32(object_id);
        w.write_i32(1);
        on_packet(&mut world, 1, w.into_bytes());

        assert_eq!(
            count_of_item(&world, PLAYER, CRYSTAL_D) - crystals_before,
            base + bonus,
            "item {item_id} at +{enchant_level}"
        );
    }
}

/// CT_0 `RequestCrystallizeItem`: `isInStoreMode()` refuses.
#[test]
fn nothing_is_crystallized_while_the_players_own_store_is_open() {
    const PLAYER: i32 = 9500;
    const LEATHER_BOOTS: i32 = 40;
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0100;
    let mut rx = ingame_player_access(&mut world, 1, PLAYER, 0);
    world
        .objects
        .get_component_mut::<SkillBook>(&PLAYER)
        .unwrap()
        .0
        .insert(248, 1);
    inventory::add_inventory_item(&mut world, PLAYER, LEATHER_BOOTS, 1).unwrap();
    let boots = item_oid(&world, PLAYER, LEATHER_BOOTS);
    let mut open_store = PacketWriter::new();
    open_store.write_u8(cop::SET_PRIVATE_STORE_LIST_SELL);
    for value in [0, 1, boots, 1, 100] {
        open_store.write_i32(value);
    }
    on_packet(&mut world, 1, open_store.into_bytes());
    drain(&mut rx);

    let mut crystallize = PacketWriter::new();
    crystallize.write_u8(cop::REQUEST_CRYSTALLIZE_ITEM);
    crystallize.write_i32(boots);
    crystallize.write_i32(1);
    on_packet(&mut world, 1, crystallize.into_bytes());

    assert_eq!(count_of_item(&world, PLAYER, LEATHER_BOOTS), 1);
    assert!(has_system_message(
        &drain(&mut rx),
        server_packets::sm_ids::WHILE_OPERATING_A_PRIVATE_STORE_OR_WORKSHOP_YOU_CANNOT_DISCARD_DESTROY_OR_TRADE_AN_ITEM
    ));
}

/// Freight (the account-package warehouse): the `package_withdraw` half. Seed
/// the container as if another character had sent items, withdraw part of it,
/// and confirm it persists with `loc="FREIGHT"`.
#[test]
fn freight_withdraw_and_persist() {
    use crate::model::inventory::{Freight, Inventory};
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0100;
    let mut rx = ingame_player_access(&mut world, 1, 9600, 0);
    keeper_beside(&mut world, 9600);
    drain(&mut rx);

    // Seed 300 adena into the freight (as if sent by another character).
    let fr_oid = world.alloc_object_id().unwrap();
    {
        let World { objects, data, .. } = &mut world;
        objects
            .get_component_mut::<Freight>(&9600)
            .unwrap()
            .0
            .add_item(&data.item_data, fr_oid, 57, 300);
    }

    // package_withdraw → active = freight, window opens.
    warehouse::open_freight_withdraw(&mut world, 1);
    let withdraw = {
        let mut w = PacketWriter::new();
        w.write_u8(cop::SEND_WARE_HOUSE_WITH_DRAW_LIST);
        w.write_i32(1);
        w.write_i32(fr_oid);
        w.write_i32(120);
        w.into_bytes()
    };
    on_packet(&mut world, 1, withdraw);

    assert_eq!(
        world
            .objects
            .get_component::<Freight>(&9600)
            .unwrap()
            .0
            .count_of(57),
        180,
        "180 left in freight"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&9600)
            .unwrap()
            .count_of(57),
        120,
        "120 withdrawn to inventory"
    );

    // Persisted with its own loc alongside inventory + warehouse.
    let save = build_save_data(&world, 9600).expect("save");
    let fr_row = save
        .items
        .iter()
        .find(|r| r.item_id == 57 && r.loc == "FREIGHT")
        .expect("freight row");
    assert_eq!(fr_row.count, 180);
    assert!(
        save.items
            .iter()
            .any(|r| r.item_id == 57 && r.loc == "INVENTORY" && r.count == 120),
        "inventory row"
    );
}

/// CT_0 `PlayerFreight.isCollectableAt`: a package waits at the warehouse it
/// was sent from (outside a town, the keeper's NPC id). Elsewhere the window
/// refuses with `THE_PACKAGE_THAT_ARRIVED_IS_IN_ANOTHER_WAREHOUSE`; at the
/// right keeper only its packages are listed, and the location survives a save.
#[test]
fn freight_packages_are_collected_where_they_were_sent() {
    use crate::model::components::player::LastFolkNpc;
    use crate::model::inventory::Freight;
    const KEEPER: i32 = 0x2000_0001;
    const KEEPER_NPC: i32 = 30_080;
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0100;
    let mut rx = ingame_player_access(&mut world, 1, 9600, 0);
    add_test_npc(&mut world, KEEPER, KEEPER_NPC, "Warehouse", 20, 60, 0, 0);
    world.objects.add_components(&9600, LastFolkNpc(KEEPER));
    drain(&mut rx);

    let elsewhere = world.alloc_object_id().unwrap();
    {
        let World { objects, data, .. } = &mut world;
        let freight = objects.get_component_mut::<Freight>(&9600).unwrap();
        freight.insert_at(&data.item_data, elsewhere, 57, 300, 0, -1, 99_999);
    }
    warehouse::open_freight_withdraw(&mut world, 1);
    assert!(has_system_message(
        &drain(&mut rx),
        server_packets::sm_ids::THE_PACKAGE_THAT_ARRIVED_IS_IN_ANOTHER_WAREHOUSE
    ));

    let here = world.alloc_object_id().unwrap();
    {
        let World { objects, data, .. } = &mut world;
        let freight = objects.get_component_mut::<Freight>(&9600).unwrap();
        // Adena sent from another warehouse does not join the first stack.
        freight.insert_at(&data.item_data, here, 57, 50, 0, -1, KEEPER_NPC);
        assert_eq!(freight.0.items().len(), 2, "one stack per location");
    }
    warehouse::open_freight_withdraw(&mut world, 1);
    let list = drain(&mut rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::WAREHOUSE_WITHDRAW_LIST)
        .expect("withdraw list");
    // whType (h), adena (d), count (h).
    assert_eq!(i16::from_le_bytes([list[7], list[8]]), 1, "only the package sent from here");

    let save = build_save_data(&world, 9600).expect("save");
    let row = save.items.iter().find(|r| r.object_id == elsewhere).unwrap();
    assert_eq!((row.loc.as_str(), row.loc_data), ("FREIGHT", 99_999));
}

/// **Freighting items to another character on the account.** `package_deposit`
/// offers the account's other characters, the send window lists only
/// `is_freightable` items, and the send itself charges `FreightPrice` per slot
/// and writes the items to the (offline) recipient's freight rows.
#[test]
fn freight_send_delivers_to_an_offline_character() {
    use crate::model::components::player::LastFolkNpc;
    use crate::model::inventory::Inventory;

    let (mut world, mut db, _link) = quest_test_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4400_0000..0x4400_0200;

    // The sender, with a second character (9902 "Alt") on the account.
    let chr = dummy_char(9901, "Sender");
    let bundle = Player::from_char(&world.data, &chr);
    let mut rx = ingame_bundle(
        &mut world,
        1,
        vec![dummy_char(9901, "Sender"), dummy_char(9902, "Alt")],
        bundle,
    );

    // A freight manager in range (the send checks the last folk NPC).
    add_test_npc(&mut world, NPC_OID, 30001, "Warehouse", 70, 0, 0, 0);
    world.objects.add_components(&9901, LastFolkNpc(NPC_OID));

    // CT_0's freight gate is `item.isTradeable() && !item.isQuestItem()`
    // (`RequestPackageSend.java`; the sendable list is
    // `getAvailableItems(true, false, false)`, not the freightable filter), and
    // no CT_0 item declares `is_freightable`. Crystal: D-Grade 1458 is an
    // ordinary tradeable, stackable cargo.
    const FREIGHTABLE: i32 = 1458;
    let cargo = world.data.item_data.get(FREIGHTABLE).unwrap();
    assert!(
        cargo.is_tradable() && !cargo.is_quest_item,
        "fixture assumption: 1458 is tradeable and not a quest item"
    );
    inventory::add_inventory_item(&mut world, 9901, FREIGHTABLE, 10).unwrap();
    inventory::add_inventory_item(&mut world, 9901, 57, 5_000).unwrap();
    let crystal = item_oid(&world, 9901, FREIGHTABLE);
    drain(&mut rx);

    // `package_deposit` → the account's other characters.
    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_package_deposit"));
    let list = drain(&mut rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::PACKAGE_TO_LIST)
        .expect("the send-to list");
    assert_eq!(
        i32::from_le_bytes([list[1], list[2], list[3], list[4]]),
        1,
        "one other character on the account"
    );

    // The send window lists the freightable item.
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_PACKAGE_SENDABLE_ITEM_LIST);
    w.write_i32(9902);
    on_packet(&mut world, 1, w.into_bytes());
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::PACKAGE_SENDABLE_LIST),
        "the sendable-item window opens"
    );

    // Send 4 crystals: they leave the inventory, the 1000-adena slot fee is
    // charged, and the delivery is written to the offline recipient's rows.
    drain_db(&mut db);
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_PACKAGE_SEND);
    w.write_i32(9902);
    w.write_i32(1);
    w.write_i32(crystal);
    w.write_i32(4);
    on_packet(&mut world, 1, w.into_bytes());

    let inv = world.objects.get_component::<Inventory>(&9901).unwrap();
    assert_eq!(inv.count_of(FREIGHTABLE), 6, "4 items left the sender");
    assert_eq!(inv.count_of(57), 4_000, "the 1000-adena fee was charged");
    let delivered = drain_db(&mut db).into_iter().find_map(|c| match c {
        db::DbCommand::AddFreightItems {
            owner_id: 9902,
            items,
        } => Some(items),
        _ => None,
    });
    let items = delivered.expect("the freight rows were written");
    assert_eq!(items.len(), 1);
    assert_eq!((items[0].item_id, items[0].count), (FREIGHTABLE, 4));
}

/// **The freight refuses what it may not carry.** A non-freightable item and a
/// recipient who isn't on the account both leave everything where it is.
#[test]
fn freight_send_refuses_bad_items_and_strangers() {
    use crate::model::components::player::LastFolkNpc;
    use crate::model::inventory::Inventory;

    let (mut world, _db, _link) = quest_test_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4500_0000..0x4500_0200;
    let chr = dummy_char(9903, "Sender");
    let bundle = Player::from_char(&world.data, &chr);
    let mut rx = ingame_bundle(
        &mut world,
        1,
        vec![dummy_char(9903, "Sender"), dummy_char(9904, "Alt")],
        bundle,
    );
    add_test_npc(&mut world, NPC_OID, 30001, "Warehouse", 70, 0, 0, 0);
    world.objects.add_components(&9903, LastFolkNpc(NPC_OID));

    // CT_0 `RequestPackageSend`: a line that is not tradeable, or is a quest
    // item, aborts the whole send. Book of Aklantoth - Part 4 (1001) is a
    // non-tradeable quest item; Crystal: D-Grade (1458) is legal cargo.
    const QUEST_ITEM: i32 = 1001;
    const CARGO: i32 = 1458;
    inventory::add_inventory_item(&mut world, 9903, 57, 5_000).unwrap();
    inventory::add_inventory_item(&mut world, 9903, QUEST_ITEM, 1).unwrap();
    inventory::add_inventory_item(&mut world, 9903, CARGO, 5).unwrap();
    let book = world.data.item_data.get(QUEST_ITEM).unwrap();
    assert!(
        book.is_quest_item && !book.is_tradable(),
        "fixture assumption: 1001 is a non-tradeable quest item"
    );
    let (book_oid, crystal) = (
        item_oid(&world, 9903, QUEST_ITEM),
        item_oid(&world, 9903, CARGO),
    );
    drain(&mut rx);

    // A refused line aborts the whole send.
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_PACKAGE_SEND);
    w.write_i32(9904);
    w.write_i32(1);
    w.write_i32(book_oid);
    w.write_i32(1);
    on_packet(&mut world, 1, w.into_bytes());
    let inv = world.objects.get_component::<Inventory>(&9903).unwrap();
    assert_eq!(inv.count_of(QUEST_ITEM), 1, "a quest item is refused");
    assert_eq!(inv.count_of(57), 5_000, "fee included");

    // A recipient who isn't on the account is refused too.
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_PACKAGE_SEND);
    w.write_i32(7777);
    w.write_i32(1);
    w.write_i32(crystal);
    w.write_i32(5);
    on_packet(&mut world, 1, w.into_bytes());
    let inv = world.objects.get_component::<Inventory>(&9903).unwrap();
    assert_eq!(inv.count_of(CARGO), 5, "nothing was sent to a stranger");
    assert_eq!(inv.count_of(57), 5_000, "and no fee was taken");
}

/// A freight line repeated in one packet used to pass the check twice:
/// `(crystal, 5)` and `(crystal, 10)` with 10 held delivered 15. The lines
/// together may not send more than the stack holds, and a line of 0 is
/// refused; either way nothing is sent and no fee is taken.
#[test]
fn freight_send_refuses_lines_that_send_more_than_is_held() {
    use crate::model::components::player::LastFolkNpc;
    use crate::model::inventory::Inventory;

    let (mut world, mut db, _link) = quest_test_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4600_0000..0x4600_0200;
    let chr = dummy_char(9905, "Sender");
    let bundle = Player::from_char(&world.data, &chr);
    let _rx = ingame_bundle(
        &mut world,
        1,
        vec![dummy_char(9905, "Sender"), dummy_char(9906, "Alt")],
        bundle,
    );
    add_test_npc(&mut world, NPC_OID, 30001, "Warehouse", 70, 0, 0, 0);
    world.objects.add_components(&9905, LastFolkNpc(NPC_OID));
    const CARGO: i32 = 1458;
    inventory::add_inventory_item(&mut world, 9905, CARGO, 10).unwrap();
    inventory::add_inventory_item(&mut world, 9905, 57, 5_000).unwrap();
    let crystal = item_oid(&world, 9905, CARGO);
    let send = |lines: &[(i32, i32)]| {
        let mut w = PacketWriter::new();
        w.write_u8(cop::REQUEST_PACKAGE_SEND);
        w.write_i32(9906);
        w.write_i32(lines.len() as i32);
        for &(object_id, count) in lines {
            w.write_i32(object_id);
            w.write_i32(count);
        }
        w.into_bytes()
    };
    drain_db(&mut db);

    on_packet(&mut world, 1, send(&[(crystal, 5), (crystal, 10)]));
    on_packet(&mut world, 1, send(&[(crystal, 0)]));

    let inv = world.objects.get_component::<Inventory>(&9905).unwrap();
    assert_eq!(inv.count_of(CARGO), 10, "nothing left the sender");
    assert_eq!(inv.count_of(57), 5_000, "and no fee was taken");
    assert!(
        !drain_db(&mut db)
            .iter()
            .any(|c| matches!(c, db::DbCommand::AddFreightItems { .. })),
        "nothing was delivered"
    );
}
