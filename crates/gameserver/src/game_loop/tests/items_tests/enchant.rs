//! Enchanting: the scroll's success and failure (CT_0 flow: use the scroll →
//! `ChooseInventoryItem` → `RequestEnchantItem(target)`; Interlude has no
//! support items, random-range scrolls or `RequestEx*Enchant*` window packets).

use super::*;

/// `RequestEnchantItem` — CT_0 reads only the target (`_supportId` is
/// commented out upstream).
fn do_enchant_packet(target_oid: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_ENCHANT_ITEM);
    w.write_i32(target_oid);
    w.into_bytes()
}

/// Full enchant flow with real data: use scroll → enchant the chosen target.
/// Success bumps +1; a forced failure at +4 destroys the weapon and returns
/// crystals.
#[test]
fn enchant_scroll_success_and_failure() {
    use crate::model::components::commerce::EnchantRequest;
    use crate::model::inventory::Inventory;
    const DIST: &str = crate::data::DIST_GAME;
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.data.enchant = crate::data::EnchantData::load_from(DIST);
    world.id_pool = 0x4000_0000..0x4000_0200;

    // Scroll: Enchant Weapon (D-grade) 955; Bastard Sword 69 (D weapon, enchantable).
    let sword_cc = world.data.item_data.get(69).unwrap().crystal_count;
    let crystal_id = world
        .data
        .item_data
        .get(69)
        .unwrap()
        .crystal_type
        .crystal_item_id()
        .unwrap();

    let mut rx = ingame_player_access(&mut world, 1, 9800, 0);
    drain(&mut rx);
    inventory::add_inventory_item(&mut world, 9800, 955, 5).unwrap();
    inventory::add_inventory_item(&mut world, 9800, 69, 1).unwrap();
    let scroll_oid = item_oid(&world, 9800, 955);
    let sword_oid = item_oid(&world, 9800, 69);

    // Use the scroll → opens the enchant request.
    on_packet(&mut world, 1, use_item_packet(scroll_oid));
    assert!(
        world.objects.has_component::<EnchantRequest>(&9800),
        "enchant window opened"
    );

    // +0 weapon is a guaranteed (100%) success → +1.
    world.tick += 20;
    world.force_roll(0); // roll_f64 = 0.0 < 100
    on_packet(&mut world, 1, do_enchant_packet(sword_oid));
    let level = |w: &World| enchant_level(w, 9800, sword_oid);
    assert_eq!(level(&world), Some(1), "success: +0 → +1");
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&9800)
            .unwrap()
            .count_of(955),
        4,
        "one scroll consumed"
    );

    // Bump to +4 (66.67% group chance), then force a failing roll (90%) →
    // weapon destroyed, crystals returned.
    world
        .objects
        .get_component_mut::<Inventory>(&9800)
        .unwrap()
        .set_item_enchant(sword_oid, 4);
    // CT_0's enchant scrolls are `is_stackable=false` (`stats/items/00900-00999.xml`
    // 955), so the five are five objects and the first one was spent: pick the
    // next.
    let scroll_oid = item_oid(&world, 9800, 955);
    on_packet(&mut world, 1, use_item_packet(scroll_oid));
    world.tick += 20;
    world.force_roll(900_000); // roll_f64 = 90.0 > 66.67 → fail
    on_packet(&mut world, 1, do_enchant_packet(sword_oid));
    let inv = world.objects.get_component::<Inventory>(&9800).unwrap();
    assert_eq!(inv.count_of(69), 0, "failed enchant destroyed the sword");
    let expected_crystals = (sword_cc - (sword_cc + 1) / 2).max(0) as i64;
    assert_eq!(
        inv.count_of(crystal_id),
        expected_crystals,
        "crystals returned on break"
    );
    assert_eq!(inv.count_of(955), 3, "second scroll consumed");
}

// ---------------------------------------------------------------------------
// Item handlers restored with row 6 (`Book`, `RollingDice`, `PetFood`)
// ---------------------------------------------------------------------------
