//! The clan warehouse and the privilege that gates withdrawal.

use super::*;

/// A member with the right for it can look into the clan warehouse. Without the right, or
/// when the warehouse is empty, there is a message instead of the window.
#[test]
fn the_clan_warehouse_opens_for_members_with_the_right() {
    use crate::game_loop::commerce::warehouse;
    use crate::model::clan::Clan;
    let (mut world, _tx, _db_rx, _lrx) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let _leader_rx = ingame_player_access(&mut world, 1, 3001, 0);
    let mut member_rx = ingame_player_access(&mut world, 2, 3002, 0);

    let clan_id = 0x7000_0009;
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "WhGate".into(),
            leader_id: 3001,
            level: 1,
            reputation_score: 0,
            castle_id: 0,
            members: vec![clan_member_p(3001), clan_member_p(3002)],
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
        },
    );
    for oid in [3001, 3002] {
        world
            .objects
            .get_component_mut::<Player>(&oid)
            .unwrap()
            .clan_id = clan_id;
    }
    let set_privileges = |world: &mut World, privileges: i32| {
        world
            .objects
            .get_component_mut::<Player>(&3002)
            .unwrap()
            .clan_privs = privileges;
    };
    let mut open = |world: &mut World| {
        drain(&mut member_rx);
        warehouse::open_clan(world, 2, 3002, true);
        let packets = drain(&mut member_rx);
        let has_window = packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::WAREHOUSE_WITHDRAW_LIST);
        (
            has_window,
            ids_after_opcode(&packets, server_packets::opcodes::SYSTEM_MESSAGE),
        )
    };
    use crate::network::server_packets::sm_ids;

    set_privileges(&mut world, 0);
    assert_eq!(
        open(&mut world),
        (
            false,
            vec![sm_ids::YOU_DO_NOT_HAVE_THE_RIGHT_TO_USE_THE_CLAN_WAREHOUSE]
        )
    );

    set_privileges(&mut world, model::clan::CL_VIEW_WAREHOUSE);
    assert_eq!(
        open(&mut world),
        (
            false,
            vec![sm_ids::YOU_HAVE_NOT_DEPOSITED_ANY_ITEMS_IN_YOUR_WAREHOUSE]
        )
    );

    let World { clans, data, .. } = &mut world;
    let clan = clans.get_mut(&clan_id).unwrap();
    clan.warehouse
        .0
        .add_item(&data.item_data, 0x4000_0300, 57, 100);
    assert_eq!(open(&mut world), (true, vec![]));

    world.clans.get_mut(&clan_id).unwrap().level = 0;
    assert_eq!(
        open(&mut world),
        (
            false,
            vec![sm_ids::ONLY_CLANS_OF_CLAN_LEVEL_1_OR_HIGHER_CAN_USE_A_CLAN_WAREHOUSE]
        )
    );
}

#[test]
fn clan_warehouse_shared_deposit_withdraw_and_privilege() {
    use crate::model::clan::Clan;
    use crate::model::inventory::Inventory;
    let (mut world, _tx, mut db_rx, _lrx) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut leader_rx = ingame_player_access(&mut world, 1, 3001, 0);
    let mut member_rx = ingame_player_access(&mut world, 2, 3002, 0);
    drain(&mut leader_rx);
    drain(&mut member_rx);

    // A level-1 clan: 3001 leader, 3002 plain member (no privileges).
    let clan_id = 0x7000_0001;
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "WhClan".into(),
            leader_id: 3001,
            level: 1,
            reputation_score: 0,
            castle_id: 0,
            members: vec![clan_member_p(3001), clan_member_p(3002)],
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
        },
    );
    for oid in [3001, 3002] {
        world
            .objects
            .get_component_mut::<Player>(&oid)
            .unwrap()
            .clan_id = clan_id;
    }
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .clan_privs = model::clan::ALL_CLAN_PRIVILEGES;
    world
        .objects
        .get_component_mut::<Player>(&3002)
        .unwrap()
        .clan_privs = 0;

    // A keeper beside both: deposits and withdrawals are made at one.
    add_test_npc(&mut world, NPC_OID, 30001, "Warehouse", 70, 0, 0, 0);
    for oid in [3001, 3002] {
        world
            .objects
            .add_components(&oid, crate::model::components::player::LastFolkNpc(NPC_OID));
    }

    // Leader deposits 500 adena into the shared clan warehouse, paying the
    // 30-adena fee from the rest.
    inventory::add_inventory_item(&mut world, 3001, 57, 530).unwrap();
    let adena_oid = item_oid(&world, 3001, 57);
    warehouse::open_clan(&mut world, 1, 3001, false); // keeper bypass → active = clan
    let deposit = {
        let mut w = PacketWriter::new();
        w.write_u8(cop::SEND_WARE_HOUSE_DEPOSIT_LIST);
        w.write_i32(1);
        w.write_i32(adena_oid);
        w.write_i32(500);
        w.into_bytes()
    };
    on_packet(&mut world, 1, deposit);
    assert_eq!(
        world.clans[&clan_id].warehouse.0.count_of(57),
        500,
        "deposited into clan warehouse"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&3001)
            .unwrap()
            .count_of(57),
        0,
        "left leader inventory"
    );
    // Persistence flush emitted for the clan.
    let cmds = drain_db(&mut db_rx);
    assert!(cmds.iter().any(|c| matches!(c, db::DbCommand::StoreClanWarehouse { clan_id: cid, items } if *cid == clan_id && items.iter().any(|r| r.item_id == 57 && r.count == 500 && r.loc == "CLANWH"))), "clan warehouse persisted");

    // An unprivileged member cannot open the withdraw window.
    drain(&mut member_rx);
    warehouse::open_clan(&mut world, 2, 3002, true);
    let denied = drain(&mut member_rx);
    assert!(
        !denied
            .iter()
            .any(|p| p[0] == server_packets::opcodes::WAREHOUSE_WITHDRAW_LIST),
        "member without CL_VIEW_WAREHOUSE is denied"
    );

    // The leader withdraws 200 back — the shared container drops to 300.
    let wh_oid = world.clans[&clan_id]
        .warehouse
        .0
        .items()
        .iter()
        .find(|it| it.item_id == 57)
        .unwrap()
        .object_id;
    warehouse::open_clan(&mut world, 1, 3001, true);
    let withdraw = {
        let mut w = PacketWriter::new();
        w.write_u8(cop::SEND_WARE_HOUSE_WITH_DRAW_LIST);
        w.write_i32(1);
        w.write_i32(wh_oid);
        w.write_i32(200);
        w.into_bytes()
    };
    on_packet(&mut world, 1, withdraw);
    assert_eq!(
        world.clans[&clan_id].warehouse.0.count_of(57),
        300,
        "300 remains in clan warehouse"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&3001)
            .unwrap()
            .count_of(57),
        200,
        "200 withdrawn to leader"
    );
}

/// The right is checked again when the items are taken, because the member may have lost it
/// while the window was open.
#[test]
fn a_clan_warehouse_withdrawal_rechecks_the_right() {
    use crate::game_loop::commerce::warehouse;
    use crate::model::clan::Clan;
    use crate::model::components::commerce::ActiveWarehouse;
    use crate::model::components::player::LastFolkNpc;
    use crate::model::inventory::Inventory;
    let (mut world, _tx, _db_rx, _lrx) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut member_rx = ingame_player_access(&mut world, 2, 3002, 0);
    let clan_id = 0x7000_000A;
    let mut clan = Clan {
        id: clan_id,
        name: "WhRecheck".into(),
        leader_id: 3001,
        level: 1,
        reputation_score: 0,
        castle_id: 0,
        members: vec![clan_member_p(3001), clan_member_p(3002)],
        skills: Default::default(),
        warehouse: Default::default(),
        char_penalty_expiry_time: 0,
        dissolving_expiry_time: 0,
        rank_privs: Default::default(),
        new_leader_id: 0,
        sub_pledges: Default::default(),
        ally_id: 0,
        ally_name: String::new(),
        ally_penalty_expiry_time: 0,
        ally_penalty_type: 0,
        crest_id: 0,
        crest_large_id: 0,
        ally_crest_id: 0,
    };
    let stored_oid = world.alloc_object_id().unwrap();
    clan.warehouse
        .0
        .add_item(&world.data.item_data, stored_oid, 57, 1_000);
    world.clans.insert(clan_id, clan);
    world
        .objects
        .get_component_mut::<Player>(&3002)
        .unwrap()
        .clan_id = clan_id;
    add_test_npc(&mut world, NPC_OID, 30001, "Warehouse", 70, 0, 0, 0);
    world.objects.add_components(&3002, LastFolkNpc(NPC_OID));
    warehouse::set_active(&mut world, 3002, ActiveWarehouse::Clan);
    drain(&mut member_rx);

    let mut w = PacketWriter::new();
    w.write_u8(cop::SEND_WARE_HOUSE_WITH_DRAW_LIST);
    w.write_i32(1);
    w.write_i32(stored_oid);
    w.write_i32(1_000);
    on_packet(&mut world, 2, w.into_bytes());

    assert_eq!(
        world.clans[&clan_id].warehouse.0.count_of(57),
        1_000,
        "nothing left the clan warehouse"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&3002)
            .unwrap()
            .count_of(57),
        0
    );
    assert!(has_system_message(
        &drain(&mut member_rx),
        server_packets::sm_ids::ITEMS_LEFT_AT_THE_CLAN_HALL_WAREHOUSE_CAN_ONLY_BE_RETRIEVED_BY_THE_CLAN_LEADER_DO_YOU_WANT_TO_CONTINUE
    ));
}

/// The private warehouse accepts these items.
#[test]
fn the_clan_warehouse_refuses_augmented_and_shadow_items() {
    use crate::game_loop::commerce::warehouse;
    use crate::model::inventory::Inventory;
    const CLAN: i32 = 0x7000_000B;
    const SWORD: i32 = 1;
    let (mut world, _tx, _db_rx, _lrx) = admin_world();
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let _rx = ingame_player_access(&mut world, 1, 3001, 0);
    world.clans.insert(CLAN, test_clan(CLAN, 3001));
    let player = world.objects.get_component_mut::<Player>(&3001).unwrap();
    player.clan_id = CLAN;
    player.clan_privs = model::clan::ALL_CLAN_PRIVILEGES;
    add_test_npc(&mut world, NPC_OID, 30001, "Warehouse", 70, 0, 0, 0);
    world.objects.add_components(
        &3001,
        crate::model::components::player::LastFolkNpc(NPC_OID),
    );
    inventory::add_inventory_item(&mut world, 3001, 57, 10_000).unwrap();
    let sword =
        |world: &mut World| inventory::add_inventory_item(world, 3001, SWORD, 1).unwrap()[0];
    let (plain, augmented, shadow) = (sword(&mut world), sword(&mut world), sword(&mut world));
    {
        let inv = world.objects.get_component_mut::<Inventory>(&3001).unwrap();
        inv.set_augmentation(augmented, 77);
        inv.set_mana_left(shadow, 60);
    }
    let deposit = |world: &mut World, object_id: i32| {
        let mut w = PacketWriter::new();
        w.write_u8(cop::SEND_WARE_HOUSE_DEPOSIT_LIST);
        w.write_i32(1);
        w.write_i32(object_id);
        w.write_i32(1);
        on_packet(world, 1, w.into_bytes());
        world
            .objects
            .get_component::<Inventory>(&3001)
            .unwrap()
            .by_object_id(object_id)
            .is_none()
    };

    warehouse::open_clan(&mut world, 1, 3001, false);
    assert!(!deposit(&mut world, augmented), "augmented");
    assert!(!deposit(&mut world, shadow), "shadow");
    assert!(deposit(&mut world, plain), "an ordinary sword goes in");

    warehouse::set_active(
        &mut world,
        3001,
        crate::model::components::commerce::ActiveWarehouse::Private,
    );
    assert!(deposit(&mut world, augmented) && deposit(&mut world, shadow));
}

/// Saving the clan warehouse writes the augmentations of its items too.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_clan_warehouse_save_keeps_augmentations() {
    use models::sea_orm::{ConnectionTrait, Statement};
    let test_db = migrated_db("clan_warehouse_augments").await;
    let (db_tx, db_cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (db_event_tx, _db_event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        test_db.url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        db_cmd_rx,
        db::EventTx(db_event_tx),
    );
    let mut augmented = item_row_at(9001, 1, 1, "CLANWH", 0);
    augmented.augmentation_id = 77;
    let plain = item_row_at(9002, 1, 1, "CLANWH", 0);
    // Saved twice, because every save rewrites the rows of the one before.
    for _ in 0..2 {
        db_tx
            .send(db::DbCommand::StoreClanWarehouse {
                clan_id: 0x7000_000C,
                items: vec![augmented.clone(), plain.clone()],
            })
            .unwrap();
    }
    drop(db_tx);
    tokio::task::spawn_blocking(move || handle.join().unwrap())
        .await
        .unwrap();

    let conn = commons::db::connect(&test_db.url, 1).await.unwrap();
    let rows = conn
        .query_all_raw(Statement::from_string(
            conn.get_database_backend(),
            "SELECT \"itemId\", \"augAttributes\" FROM item_augmentations",
        ))
        .await
        .unwrap();
    let stored: Vec<(i32, i32)> = rows
        .iter()
        .map(|row| {
            (
                row.try_get("", "itemId").unwrap(),
                row.try_get("", "augAttributes").unwrap(),
            )
        })
        .collect();
    assert_eq!(stored, vec![(9001, 77)]);
}
