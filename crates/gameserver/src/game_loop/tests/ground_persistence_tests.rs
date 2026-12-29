//! The settings of `General.ini` for items on the ground and for saving items.
//! `SaveDroppedItem` is off by default. When it is on, items on the ground survive a
//! restart.

use super::*;
use crate::db::GroundItemRow;
use crate::game_loop::character::inventory;
use crate::game_loop::items::ground_items;
use crate::model::components::commerce::GroundItem;
use crate::model::components::space::Position;

/// `Adena` — stackable, and in the real item table.
const STACKABLE: i32 = 57;
/// `Darin's Letter` — non-stackable.
const NON_STACKABLE: i32 = 687;

fn ground_world() -> (World, db::CmdRx) {
    let (mut world, _tx, db_rx, _link) = test_world();
    world.data.item_data = crate::data::dist::items_owned();
    world.cfg.general.save_dropped_item = true;
    // `add_inventory_item` allocates from the runtime id pool, which a fresh
    // test world leaves empty.
    world.id_pool = 0x6000_0000..0x6000_0100;
    (world, db_rx)
}

fn ground_ids(world: &mut World) -> Vec<i32> {
    let mut v = Vec::new();
    world
        .objects
        .for_each_mut::<(&GroundItem,)>(|(g,)| v.push(g.object_id));
    v.sort_unstable();
    v
}

/// A restart round-trip: what `store_all` gathers is what `restore_from_db`
/// puts back, in the same place with the same stack.
#[test]
fn a_stored_ground_item_comes_back_where_it_lay() {
    let (mut world, mut db_rx) = ground_world();
    let oid = ground_items::spawn_ground_item(
        &mut world,
        STACKABLE,
        1234,
        0,
        11_000,
        22_000,
        -3_000,
        0,
        ground_items::DropSource::Npc,
    );
    assert!(world.objects.has_component::<GroundItem>(&oid));

    ground_items::store_all(&mut world);
    let rows = match db_rx.try_recv() {
        Ok(crate::db::DbCommand::StoreGroundItems { items }) => items,
        _ => panic!("expected a StoreGroundItems command"),
    };
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].item_id, rows[0].count), (STACKABLE, 1234));
    assert_eq!((rows[0].x, rows[0].y, rows[0].z), (11_000, 22_000, -3_000));

    // A fresh world — the restart.
    let (mut world, _db_rx) = ground_world();
    assert_eq!(ground_items::restore_from_db(&mut world, &rows), 1);
    let restored = ground_ids(&mut world);
    assert_eq!(restored.len(), 1);
    let (item_id, count) = world
        .objects
        .get_component::<GroundItem>(&restored[0])
        .map(|g| (g.item_id, g.count))
        .unwrap();
    assert_eq!((item_id, count), (STACKABLE, 1234));
    let pos = world
        .objects
        .get_component::<Position>(&restored[0])
        .map(|p| (p.x, p.y, p.z))
        .unwrap();
    assert_eq!(pos, (11_000, 22_000, -3_000));
}

/// `drop_time` is a real date, because ticks start again with the server. An item that was
/// on the ground for a long time therefore disappears soon after the restart.
#[test]
fn a_restored_item_keeps_only_the_lifetime_it_had_left() {
    let (mut world, _db_rx) = ground_world();
    world.cfg.general.autodestroy_item_after = 600;
    let now = commons::util::now_millis();

    let nearly_spent = GroundItemRow {
        object_id: 90_001,
        item_id: STACKABLE,
        count: 1,
        enchant_level: 0,
        x: 100,
        y: 100,
        z: 0,
        // 590 s of a 600 s life already gone.
        drop_time_ms: now - 590_000,
        equipable: false,
    };
    let fresh = GroundItemRow {
        object_id: 90_002,
        drop_time_ms: now,
        ..nearly_spent
    };
    assert_eq!(
        ground_items::restore_from_db(&mut world, &[nearly_spent, fresh]),
        2
    );

    let due = world.scheduler.pending_ticks_for_test();
    assert_eq!(due.len(), 2, "both rows armed a decay");
    let (soon, late) = (due.iter().min().unwrap(), due.iter().max().unwrap());
    assert!(
        *soon <= world.tick + 110,
        "the nearly-spent item decays within ~11 s, not 600 (tick {soon})"
    );
    assert!(
        *late > world.tick + 5_000,
        "the fresh one keeps most of its term (tick {late})"
    );
}

/// A `drop_time` of -1 marks an item that never disappears.
#[test]
fn a_protected_row_is_restored_without_a_decay() {
    let (mut world, _db_rx) = ground_world();
    world.cfg.general.autodestroy_item_after = 600;
    let row = GroundItemRow {
        object_id: 90_003,
        item_id: STACKABLE,
        count: 1,
        enchant_level: 0,
        x: 100,
        y: 100,
        z: 0,
        drop_time_ms: -1,
        equipable: false,
    };
    assert_eq!(ground_items::restore_from_db(&mut world, &[row]), 1);
    assert!(
        world.scheduler.pending_ticks_for_test().is_empty(),
        "a protected item lies there forever"
    );
}

/// Nobody could pick up an item without a template.
#[test]
fn a_row_for_an_unknown_item_is_discarded() {
    let (mut world, _db_rx) = ground_world();
    let row = GroundItemRow {
        object_id: 90_004,
        item_id: 999_001,
        count: 1,
        enchant_level: 0,
        x: 100,
        y: 100,
        z: 0,
        drop_time_ms: commons::util::now_millis(),
        equipable: false,
    };
    assert_eq!(ground_items::restore_from_db(&mut world, &[row]), 0);
    assert!(ground_ids(&mut world).is_empty());
}

#[test]
fn nothing_is_stored_while_the_key_is_off() {
    let (mut world, mut db_rx) = ground_world();
    world.cfg.general.save_dropped_item = false;
    ground_items::spawn_ground_item(
        &mut world,
        STACKABLE,
        1,
        0,
        100,
        100,
        0,
        0,
        ground_items::DropSource::Npc,
    );
    ground_items::store_all(&mut world);
    assert!(
        db_rx.try_recv().is_err(),
        "no DB command while SaveDroppedItem is off"
    );
}

/// With `MultipleItemDrop` off, only one piece of an item that does not stack is created
/// and the rest is lost. Items that stack are not affected.
#[test]
fn multiple_item_drop_splits_non_stackables_and_its_off_branch_loses_the_rest() {
    for (key, expect_units) in [(true, 5), (false, 1)] {
        let (mut world, _db_rx) = ground_world();
        world.cfg.general.multiple_item_drop = key;
        let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);

        let created =
            inventory::add_inventory_item(&mut world, 100, NON_STACKABLE, 5).expect("added");
        assert_eq!(
            created.len(),
            expect_units,
            "MultipleItemDrop = {key}: instance count"
        );
        assert_eq!(
            inv_count(&world, NON_STACKABLE),
            expect_units as i64,
            "MultipleItemDrop = {key}: total units held"
        );

        // A stackable is one instance of N regardless.
        let created = inventory::add_inventory_item(&mut world, 100, STACKABLE, 5).expect("added");
        assert_eq!(created.len(), 1, "a stackable never splits");
        assert_eq!(inv_count(&world, STACKABLE), 5);
    }
}

/// Saving items deletes the old rows first. An empty item list would therefore delete
/// everything the character owns, so the save needs a flag. This only tests the flag and
/// not the database.
#[test]
fn update_items_on_char_store_selects_whether_the_save_carries_items() {
    for key in [true, false] {
        let (mut world, mut db_rx) = ground_world();
        world.cfg.general.update_items_on_char_store = key;
        let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
        inventory::add_inventory_item(&mut world, 100, STACKABLE, 10);

        crate::game_loop::net::store_player_now(&mut world, 100);
        let save = loop {
            match db_rx.try_recv() {
                Ok(crate::db::DbCommand::StorePlayer { save }) => break save,
                Ok(_) => continue,
                Err(_) => panic!("no StorePlayer queued"),
            }
        };
        assert_eq!(save.store_items, key, "UpdateItemsOnCharStore = {key}");
        assert!(
            !save.items.is_empty(),
            "the item list is gathered either way — the flag, not an empty \
             list, is what suppresses the write"
        );
    }
}
