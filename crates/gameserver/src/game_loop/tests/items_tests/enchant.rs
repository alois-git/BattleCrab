//! Enchanting: the scroll's success and failure (CT_0 flow: use the scroll →
//! `ChooseInventoryItem` → `RequestEnchantItem(target)`; Interlude has no
//! support items, random-range scrolls or `RequestEx*Enchant*` window packets).

use super::*;
use crate::network::server_packets::{opcodes as sop, sm_ids};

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
    // CT_0: `Item.getCrystalCount()` (with the +4 weapon bonus) minus half
    // the template's crystals.
    let bonus = world.data.item_data.get(69).unwrap().crystal_count_at(4) - sword_cc;
    assert_eq!(bonus, 90 * (2 * 4 - 3), "D-grade weapon bonus past +3");
    let expected_crystals = i64::from(sword_cc + bonus - (sword_cc + 1) / 2);
    assert_eq!(
        inv.count_of(crystal_id),
        expected_crystals,
        "crystals returned on break"
    );
    assert_eq!(inv.count_of(955), 3, "second scroll consumed");
}

/// A world with the real item and enchant data, one player (9800, client 1)
/// holding `scrolls` D-grade weapon scrolls (955) and a Bastard Sword (69).
/// Returns the world, the player's packets, and the sword's object id.
fn enchant_world(scrolls: i64) -> (World, UnboundedReceiver<bytes::Bytes>, i32) {
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.data.enchant = crate::data::EnchantData::load_from(crate::data::DIST_GAME);
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut rx = ingame_player_access(&mut world, 1, 9800, 0);
    inventory::add_inventory_item(&mut world, 9800, 955, scrolls).unwrap();
    inventory::add_inventory_item(&mut world, 9800, 69, 1).unwrap();
    let sword = item_oid(&world, 9800, 69);
    drain(&mut rx);
    (world, rx, sword)
}

fn use_scroll(world: &mut World, item_id: i32) {
    let scroll = item_oid(world, 9800, item_id);
    on_packet(world, 1, use_item_packet(scroll));
}

/// `EnchantScrolls.onItemUse`: `ChooseInventoryItem` then
/// `SELECT_ITEM_TO_ENCHANT`; a second scroll replaces the first.
#[test]
fn using_a_scroll_asks_for_the_item() {
    use crate::model::components::commerce::EnchantRequest;
    let (mut world, mut rx, _) = enchant_world(2);
    use_scroll(&mut world, 955);
    let pkts = drain(&mut rx);
    assert!(pkts.iter().any(|p| p[0] == sop::CHOOSE_INVENTORY_ITEM));
    assert!(has_system_message(&pkts, sm_ids::SELECT_ITEM_TO_ENCHANT));
    let first = world.objects.get_component::<EnchantRequest>(&9800).unwrap().scroll_oid;
    let second: i32 = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&9800)
        .unwrap()
        .items()
        .iter()
        .find(|i| i.item_id == 955 && i.object_id != first)
        .unwrap()
        .object_id;
    on_packet(&mut world, 1, use_item_packet(second));
    assert_eq!(
        world.objects.get_component::<EnchantRequest>(&9800).unwrap().scroll_oid,
        second,
        "no 'another enchantment' refusal: CT_0 never sets isEnchanting"
    );
}

/// No scroll picked: CT_0 finds no scroll and cancels.
#[test]
fn enchant_without_a_scroll_is_cancelled() {
    let (mut world, mut rx, sword) = enchant_world(1);
    on_packet(&mut world, 1, do_enchant_packet(sword));
    let pkts = drain(&mut rx);
    assert!(has_system_message(&pkts, sm_ids::YOU_HAVE_CANCELLED_THE_ENCHANTING_PROCESS));
    assert!(pkts.iter().any(|p| p[0] == sop::ENCHANT_RESULT));
    assert_eq!(enchant_level(&world, 9800, sword), Some(0));
}

/// A private store refuses the enchant and keeps the scroll.
#[test]
fn enchant_in_a_private_store_is_refused() {
    use crate::model::components::commerce::EnchantRequest;
    let (mut world, mut rx, sword) = enchant_world(1);
    use_scroll(&mut world, 955);
    world.objects.get_component_mut::<crate::model::Player>(&9800).unwrap().store_type = 1;
    drain(&mut rx);
    on_packet(&mut world, 1, do_enchant_packet(sword));
    let pkts = drain(&mut rx);
    assert!(has_system_message(
        &pkts,
        sm_ids::YOU_CANNOT_ENCHANT_WHILE_OPERATING_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP
    ));
    assert!(!world.objects.has_component::<EnchantRequest>(&9800));
    assert_eq!(
        world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&9800)
            .unwrap()
            .count_of(955),
        1,
        "scroll kept"
    );
}

/// A C-grade scroll on a D-grade sword: `INAPPROPRIATE_ENCHANT_CONDITIONS`,
/// the scroll stays.
#[test]
fn a_wrong_grade_scroll_is_refused() {
    let (mut world, mut rx, sword) = enchant_world(0);
    inventory::add_inventory_item(&mut world, 9800, 951, 1).unwrap();
    use_scroll(&mut world, 951);
    drain(&mut rx);
    on_packet(&mut world, 1, do_enchant_packet(sword));
    let pkts = drain(&mut rx);
    assert!(has_system_message(&pkts, sm_ids::INAPPROPRIATE_ENCHANT_CONDITIONS));
    assert_eq!(
        world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&9800)
            .unwrap()
            .count_of(951),
        1
    );
}

/// Success messages: `YOUR_S1_HAS_BEEN_SUCCESSFULLY_ENCHANTED` from +0,
/// `YOUR_S1_S2_…` above.
#[test]
fn success_names_the_item_and_its_old_level() {
    let (mut world, mut rx, sword) = enchant_world(2);
    use_scroll(&mut world, 955);
    world.force_roll(0);
    on_packet(&mut world, 1, do_enchant_packet(sword));
    assert!(has_system_message(&drain(&mut rx), sm_ids::YOUR_S1_HAS_BEEN_SUCCESSFULLY_ENCHANTED));
    use_scroll(&mut world, 955);
    world.force_roll(0);
    on_packet(&mut world, 1, do_enchant_packet(sword));
    assert!(has_system_message(&drain(&mut rx), sm_ids::YOUR_S1_S2_HAS_BEEN_SUCCESSFULLY_ENCHANTED));
    assert_eq!(enchant_level(&world, 9800, sword), Some(2));
}

/// A weapon reaching +7 is announced with the firework (CT_0's hard-coded
/// 7 / 15 for weapons).
#[test]
fn a_plus_seven_weapon_shows_the_firework() {
    let (mut world, mut rx, sword) = enchant_world(1);
    world.data.skill_data = dist::skills_owned();
    world
        .objects
        .get_component_mut::<crate::model::inventory::Inventory>(&9800)
        .unwrap()
        .set_item_enchant(sword, 6);
    use_scroll(&mut world, 955);
    world.force_roll(0);
    on_packet(&mut world, 1, do_enchant_packet(sword));
    assert_eq!(enchant_level(&world, 9800, sword), Some(7));
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == sop::MAGIC_SKILL_USE && i32::from_le_bytes(p[9..13].try_into().unwrap()) == 2024),
        "firework 2024 shown to the enchanter"
    );
}

/// Blessed scroll failure: the item stays, back at +0, with the blessed
/// message.
#[test]
fn a_blessed_failure_resets_to_zero() {
    let (mut world, mut rx, sword) = enchant_world(0);
    // Blessed Scroll: Enchant Weapon (Grade D).
    const BLESSED_D_WEAPON: i32 = 6575;
    inventory::add_inventory_item(&mut world, 9800, BLESSED_D_WEAPON, 1).unwrap();
    world
        .objects
        .get_component_mut::<crate::model::inventory::Inventory>(&9800)
        .unwrap()
        .set_item_enchant(sword, 5);
    use_scroll(&mut world, BLESSED_D_WEAPON);
    world.force_roll(900_000);
    on_packet(&mut world, 1, do_enchant_packet(sword));
    assert!(has_system_message(
        &drain(&mut rx),
        sm_ids::FAILED_IN_BLESSED_ENCHANT_THE_ENCHANT_VALUE_OF_THE_ITEM_BECAME_0
    ));
    assert_eq!(enchant_level(&world, 9800, sword), Some(0));
}

/// A picked scroll blocks a restart (`RequestRestart` / `canLogout`).
#[test]
fn a_picked_scroll_blocks_restart() {
    let (mut world, mut rx, _) = enchant_world(1);
    use_scroll(&mut world, 955);
    drain(&mut rx);
    handle_request_restart(&mut world, 1);
    assert!(world.objects.has_component::<crate::model::Player>(&9800), "still in the world");
    assert!(drain(&mut rx).iter().any(|p| p[0] == sop::RESTART_RESPONSE));
}

// ---------------------------------------------------------------------------
// Item handlers restored with row 6 (`Book`, `RollingDice`, `PetFood`)
// ---------------------------------------------------------------------------
