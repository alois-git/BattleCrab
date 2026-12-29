//! Augmenting (CT_0 refine packets): the make and cancel windows, the costs
//! and checks, the roll, and the options an augmentation grants while worn.

use super::*;
use crate::model::inventory::Inventory;

/// Samurai Longsword: a C-grade sword with 2452 crystals.
const LONGSWORD: i32 = 135;
/// Life Stone: level 46 (no grade, level 0).
const LIFE_STONE_46: i32 = 8723;
const GEMSTONE_D: i32 = 2130;
const PLAYER: i32 = 9900;
const SMITH: i32 = NPC_OID;

/// No skill, no glow, no base stat, yellow, then the first of every choice:
/// the options 1 and 7281.
const FIRST_STATS: [i32; 8] = [99, 99, 99, 100, 0, 0, 0, 0];

/// A level-46 player holding a Samurai Longsword, a level-46 life stone,
/// `gemstones` Gemstone D and `adena`, who has just spoken to a smith, with CT_0's item and augmentation
/// tables loaded. Returns the weapon, life stone and gemstone object ids.
fn augment_world(
    gemstones: i64,
    adena: i64,
) -> (World, UnboundedReceiver<bytes::Bytes>, i32, i32, i32) {
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.data.augmentation =
        crate::data::augmentation_data::AugmentationData::load_from(crate::data::DIST_GAME);
    world.id_pool = 0x4000_0000..0x4000_0200;
    let mut rx = ingame_player_access(&mut world, 1, PLAYER, 0);
    set_level(&mut world, PLAYER, 46);
    add_test_npc(&mut world, SMITH, 30678, "Folk", 70, 0, 0, 0);
    let last_npc = crate::model::components::player::LastFolkNpc(SMITH);
    world.objects.add_components(&PLAYER, last_npc);
    // A level-46 character's B-grade expertise: an augment bonus only works
    // within it (CT_0 `refreshExpertisePenalty`).
    world
        .objects
        .get_component_mut::<crate::model::components::skills::SkillBook>(&PLAYER)
        .unwrap()
        .0
        .insert(239, 3);
    inventory::add_inventory_item(&mut world, PLAYER, LONGSWORD, 1).unwrap();
    inventory::add_inventory_item(&mut world, PLAYER, LIFE_STONE_46, 1).unwrap();
    inventory::add_inventory_item(&mut world, PLAYER, GEMSTONE_D, gemstones).unwrap();
    if adena > 0 {
        inventory::add_inventory_item(&mut world, PLAYER, 57, adena).unwrap();
    }
    let ids = (
        item_oid(&world, PLAYER, LONGSWORD),
        item_oid(&world, PLAYER, LIFE_STONE_46),
        item_oid(&world, PLAYER, GEMSTONE_D),
    );
    drain(&mut rx);
    (world, rx, ids.0, ids.1, ids.2)
}

fn refine_body(weapon: i32, stone: i32, gem: i32, count: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(weapon);
    w.write_i32(stone);
    w.write_i32(gem);
    w.write_i32(count);
    w.into_bytes()
}

fn one_oid_body(object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(object_id);
    w.into_bytes()
}

/// The i32 payload fields of the first Ex packet with sub-opcode `sub`.
fn ex_ints(pkts: &[Vec<u8>], sub: i16) -> Vec<i32> {
    let p = pkts.iter().find(|p| is_ex(p, sub)).expect("ex packet sent");
    p[3..]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| i32::from_le_bytes(*c))
        .collect()
}

fn augmentation_of(world: &World, weapon: i32) -> Option<i32> {
    world
        .objects
        .get_component::<Inventory>(&PLAYER)
        .and_then(|inv| inv.augmentation_of(weapon))
}

fn count_of(world: &World, item_id: i32) -> i64 {
    world
        .objects
        .get_component::<Inventory>(&PLAYER)
        .map_or(0, |inv| inv.count_of(item_id))
}

#[test]
fn refine_stamps_the_retail_roll_and_consumes_the_stone_and_gemstones() {
    let (mut world, mut rx, weapon, stone, gem) = augment_world(20, 0);
    world.force_rolls(FIRST_STATS);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_REFINE,
            &refine_body(weapon, stone, gem, 20),
        ),
    );
    let pkts = drain(&mut rx);

    assert_eq!(
        ex_ints(&pkts, server_packets::opcodes::EX_VARIATION_RESULT),
        [1, 7281, 1],
        "ExVariationResult carries stat12, stat34 and success"
    );
    assert_eq!(augmentation_of(&world, weapon), Some((7281 << 16) + 1));
    assert_eq!(count_of(&world, LIFE_STONE_46), 0, "life stone consumed");
    assert_eq!(count_of(&world, GEMSTONE_D), 0, "20 gemstones consumed");
}

#[test]
fn an_augmentation_persists_as_its_item_augmentations_id_and_restores() {
    let (mut world, _rx, weapon, ..) = augment_world(20, 0);
    let id = (7281 << 16) + 1;
    world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap()
        .set_augmentation(weapon, id);

    let save = build_save_data(&world, PLAYER).expect("save");
    let row = save
        .items
        .iter()
        .find(|r| r.object_id == weapon)
        .expect("weapon row");
    assert_eq!(row.augmentation_id, id, "augAttributes on the row");
    assert_eq!(
        Inventory::from_rows(&save.items).augmentation_of(weapon),
        Some(id),
        "restored on reload"
    );
}

#[test]
fn refine_with_the_wrong_gemstone_count_fails_and_consumes_nothing() {
    let (mut world, mut rx, weapon, stone, gem) = augment_world(20, 0);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_REFINE,
            &refine_body(weapon, stone, gem, 19),
        ),
    );
    let pkts = drain(&mut rx);

    assert_eq!(
        ex_ints(&pkts, server_packets::opcodes::EX_VARIATION_RESULT),
        [0, 0, 0]
    );
    assert!(
        ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::AUGMENTATION_FAILED_DUE_TO_INAPPROPRIATE_CONDITIONS)
    );
    assert_eq!(augmentation_of(&world, weapon), None);
    assert_eq!(count_of(&world, LIFE_STONE_46), 1);
    assert_eq!(count_of(&world, GEMSTONE_D), 20);
}

#[test]
fn refine_fails_when_the_player_is_below_the_life_stone_level() {
    let (mut world, mut rx, weapon, stone, gem) = augment_world(20, 0);
    set_level(&mut world, PLAYER, 45);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_REFINE,
            &refine_body(weapon, stone, gem, 20),
        ),
    );

    let pkts = drain(&mut rx);
    assert_eq!(
        ex_ints(&pkts, server_packets::opcodes::EX_VARIATION_RESULT),
        [0, 0, 0]
    );
    assert!(
        ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::THE_LEVEL_OF_THE_HARDENER_IS_TOO_HIGH_TO_BE_USED)
    );
    assert_eq!(count_of(&world, LIFE_STONE_46), 1, "nothing consumed");
}

#[test]
fn refine_fails_without_enough_gemstones_in_the_bag() {
    let (mut world, mut rx, weapon, stone, gem) = augment_world(10, 0);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_REFINE,
            &refine_body(weapon, stone, gem, 20),
        ),
    );

    assert_eq!(
        ex_ints(
            &drain(&mut rx),
            server_packets::opcodes::EX_VARIATION_RESULT
        ),
        [0, 0, 0]
    );
    assert_eq!(count_of(&world, GEMSTONE_D), 10);
}

#[test]
fn refining_a_worn_weapon_takes_it_off_first() {
    let (mut world, mut rx, weapon, stone, gem) = augment_world(20, 0);
    items::handle_use_item(&mut world, 1, &use_item_body(weapon));
    drain(&mut rx);
    world.force_rolls(FIRST_STATS);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_REFINE,
            &refine_body(weapon, stone, gem, 20),
        ),
    );

    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    assert!(inv.paperdoll_slot_of(weapon).is_none(), "unequipped");
    assert!(inv.is_augmented(weapon));
}

#[test]
fn confirm_refiner_quotes_gemstone_d_times_twenty_for_a_c_grade_weapon() {
    let (mut world, mut rx, weapon, stone, _) = augment_world(20, 0);
    let mut w = PacketWriter::new();
    w.write_i32(weapon);
    w.write_i32(stone);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_CONFIRM_REFINER_ITEM,
            &w.into_bytes(),
        ),
    );

    assert_eq!(
        ex_ints(
            &drain(&mut rx),
            server_packets::opcodes::EX_PUT_INTENSIVE_RESULT_FOR_VARIATION_MAKE
        ),
        [stone, LIFE_STONE_46, GEMSTONE_D, 20, 1]
    );
}

#[test]
fn confirm_target_item_echoes_a_c_grade_weapon() {
    let (mut world, mut rx, weapon, ..) = augment_world(20, 0);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_CONFIRM_TARGET_ITEM,
            &one_oid_body(weapon),
        ),
    );

    assert_eq!(
        ex_ints(
            &drain(&mut rx),
            server_packets::opcodes::EX_PUT_ITEM_RESULT_FOR_VARIATION_MAKE
        ),
        [weapon, LONGSWORD, 1]
    );
}

#[test]
fn confirm_target_item_refuses_a_non_weapon_as_unsuitable() {
    let (mut world, mut rx, _, _, gem) = augment_world(20, 0);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_CONFIRM_TARGET_ITEM,
            &one_oid_body(gem),
        ),
    );
    let pkts = drain(&mut rx);

    assert!(!pkts.iter().any(|p| is_ex(
        p,
        server_packets::opcodes::EX_PUT_ITEM_RESULT_FOR_VARIATION_MAKE
    )));
    assert!(
        ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::THIS_IS_NOT_A_SUITABLE_ITEM)
    );
}

#[test]
fn confirm_target_item_refuses_an_augmented_weapon_with_its_own_message() {
    let (mut world, mut rx, weapon, ..) = augment_world(20, 0);
    world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap()
        .set_augmentation(weapon, (7281 << 16) + 1);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_CONFIRM_TARGET_ITEM,
            &one_oid_body(weapon),
        ),
    );

    assert!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE).contains(
            &server_packets::sm_ids::ONCE_AN_ITEM_IS_AUGMENTED_IT_CANNOT_BE_AUGMENTED_AGAIN
        )
    );
}

#[test]
fn confirm_target_item_while_running_a_private_store_sends_the_store_message() {
    let (mut world, mut rx, weapon, ..) = augment_world(20, 0);
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .store_type = 1;
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_CONFIRM_TARGET_ITEM,
            &one_oid_body(weapon),
        ),
    );

    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        [
            server_packets::sm_ids::YOU_CANNOT_AUGMENT_ITEMS_WHILE_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP_IS_IN_OPERATION,
            server_packets::sm_ids::THIS_IS_NOT_A_SUITABLE_ITEM,
        ]
    );
}

#[test]
fn confirm_gemstone_echoes_the_exact_count() {
    let (mut world, mut rx, weapon, stone, gem) = augment_world(25, 0);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_CONFIRM_GEM_STONE,
            &refine_body(weapon, stone, gem, 20),
        ),
    );

    assert_eq!(
        ex_ints(
            &drain(&mut rx),
            server_packets::opcodes::EX_PUT_COMMISSION_RESULT_FOR_VARIATION_MAKE
        ),
        [gem, 0, 20, 0, 1]
    );
}

#[test]
fn confirm_gemstone_with_the_wrong_count_says_the_quantity_is_incorrect() {
    let (mut world, mut rx, weapon, stone, gem) = augment_world(25, 0);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_CONFIRM_GEM_STONE,
            &refine_body(weapon, stone, gem, 25),
        ),
    );

    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        [server_packets::sm_ids::GEMSTONE_QUANTITY_IS_INCORRECT]
    );
}

#[test]
fn confirm_cancel_item_quotes_the_price_from_the_weapons_crystal_count() {
    let (mut world, mut rx, weapon, ..) = augment_world(20, 0);
    world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap()
        .set_augmentation(weapon, (7281 << 16) + 1);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_CONFIRM_CANCEL_ITEM,
            &one_oid_body(weapon),
        ),
    );

    // C grade with 2452 crystals is the top C bracket: 210 000 adena, written
    // as an i64 after the three constants.
    let fields = ex_ints(
        &drain(&mut rx),
        server_packets::opcodes::EX_PUT_ITEM_RESULT_FOR_VARIATION_CANCEL,
    );
    assert_eq!(fields, [0x40A9_7712, weapon, 0x27, 0x2006, 210_000, 0, 1]);
}

#[test]
fn confirm_cancel_item_refuses_an_unaugmented_weapon() {
    let (mut world, mut rx, weapon, ..) = augment_world(20, 0);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_CONFIRM_CANCEL_ITEM,
            &one_oid_body(weapon),
        ),
    );

    assert_eq!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE),
        [server_packets::sm_ids::AUGMENTATION_REMOVAL_CAN_ONLY_BE_DONE_ON_AN_AUGMENTED_ITEM]
    );
}

#[test]
fn refine_cancel_charges_the_price_and_strips_the_augmentation() {
    let (mut world, mut rx, weapon, ..) = augment_world(20, 300_000);
    world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap()
        .set_augmentation(weapon, (7281 << 16) + 1);
    on_packet(
        &mut world,
        1,
        ex_packet(cp::ex_opcodes::REQUEST_REFINE_CANCEL, &one_oid_body(weapon)),
    );
    let pkts = drain(&mut rx);

    assert_eq!(
        ex_ints(&pkts, server_packets::opcodes::EX_VARIATION_CANCEL_RESULT),
        [1, 1]
    );
    assert!(
        ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::S1_ADENA_DISAPPEARED)
    );
    assert!(has_sm(
        &pkts,
        server_packets::sm_ids::AUGMENTATION_HAS_BEEN_SUCCESSFULLY_REMOVED_FROM_YOUR_S1
    ));
    assert_eq!(augmentation_of(&world, weapon), None);
    assert_eq!(count_of(&world, 57), 300_000 - 210_000);
}

#[test]
fn refine_cancel_without_the_adena_fails_and_keeps_the_augmentation() {
    let (mut world, mut rx, weapon, ..) = augment_world(20, 100_000);
    world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap()
        .set_augmentation(weapon, (7281 << 16) + 1);
    on_packet(
        &mut world,
        1,
        ex_packet(cp::ex_opcodes::REQUEST_REFINE_CANCEL, &one_oid_body(weapon)),
    );
    let pkts = drain(&mut rx);

    assert_eq!(
        ex_ints(&pkts, server_packets::opcodes::EX_VARIATION_CANCEL_RESULT),
        [1, 0]
    );
    assert!(
        ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA)
    );
    assert_eq!(augmentation_of(&world, weapon), Some((7281 << 16) + 1));
    assert_eq!(count_of(&world, 57), 100_000);
}

/// An option granting a flat stat, for the equip tests.
fn stat_option(
    id: i32,
    stat: crate::model::stats::Stat,
    amount: f64,
) -> crate::data::option_data::OptionEntry {
    crate::data::option_data::OptionEntry {
        id,
        effects: vec![crate::model::skill::effects::StatModifierEffect {
            stat,
            mode: crate::model::stats::StatModifierType::Diff,
            amount,
            armor_condition: 0,
            weapon_condition: 0,
            qualifier: None,
            two_handed: false,
            hp_percent: 0,
        }],
        ..Default::default()
    }
}

#[test]
fn refine_cancel_on_a_worn_weapon_unequips_it_and_drops_its_option_bonuses() {
    use crate::model::stats::Stat;
    let (mut world, mut rx, weapon, ..) = augment_world(20, 300_000);
    world
        .data
        .options
        .insert_for_test(stat_option(4001, Stat::PhysicalDefence, 200.0));
    world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap()
        .set_augmentation(weapon, 4001);
    let base_p_def = pcs(&world, PLAYER).p_def;
    items::handle_use_item(&mut world, 1, &use_item_body(weapon));
    assert!(
        // The template-less fixture's naked P.Def sits on CT_0's floor of 1
        // (`validateValue(…, 1, …)`), which the +200 lifts it off.
        pcs(&world, PLAYER).p_def >= base_p_def + 199.0,
        "worn: bonus on"
    );
    drain(&mut rx);

    on_packet(
        &mut world,
        1,
        ex_packet(cp::ex_opcodes::REQUEST_REFINE_CANCEL, &one_oid_body(weapon)),
    );

    let inv = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    assert!(inv.paperdoll_slot_of(weapon).is_none(), "unequipped");
    assert!(!inv.is_augmented(weapon));
    assert_eq!(pcs(&world, PLAYER).p_def, base_p_def, "bonus gone");
}

/// **An augmented weapon's options pump the wearer's stats while it is worn.**
/// CT_0's equip listener calls `Augmentation.applyBonus` before the stat
/// recompute, and the unequip listener `removeBonus` — so the two option ids
/// behave like a pair of passive buffs tied to the item.
#[test]
fn augment_options_apply_while_the_item_is_equipped() {
    use crate::data::item_data::SLOT_R_HAND;
    use crate::data::item_data::kinds::{CrystalType, ItemHandler, ItemKind};
    use crate::data::item_data::template::{ItemStats, ItemTemplate};
    use crate::model::stats::Stat;

    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    world.id_pool = 0x4200_0000..0x4200_0100;

    // A plain weapon…
    world.data.item_data.insert_for_test(ItemTemplate {
        item_id: 600,
        name: "Augmented Blade".into(),
        kind: ItemKind::Weapon,
        body_part: SLOT_R_HAND,
        time: -1,
        duration: -1,
        crystal_type: CrystalType::None,
        handler: ItemHandler::None,
        default_action: crate::data::item_data::kinds::ActionType::Other,
        attack_radius: 40,
        is_sellable: true,
        ..Default::default()
    });
    world.data.item_data.set_item_stats_for_test(
        600,
        ItemStats {
            bonuses: vec![(Stat::PhysicalAttack, 100.0)],
            ..Default::default()
        },
    );
    // …and two options: +200 P.Def flat (stat12), and +100 P.Atk flat (stat34).
    world
        .data
        .options
        .insert_for_test(stat_option(4001, Stat::PhysicalDefence, 200.0));
    world
        .data
        .options
        .insert_for_test(stat_option(4002, Stat::PhysicalAttack, 100.0));
    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&3001).unwrap();
        inv.add_item(&data.item_data, 9500, 600, 1);
        inv.set_augmentation(9500, (4002 << 16) + 4001);
    }
    drain(&mut rx);

    let base_p_def = pcs(&world, 3001).p_def;
    let base_p_atk = pcs(&world, 3001).p_atk;

    // Equip: both options land.
    items::handle_use_item(&mut world, 1, &use_item_body(9500));
    let equipped_p_def = pcs(&world, 3001).p_def;
    let equipped_p_atk = pcs(&world, 3001).p_atk;
    // The template-less fixture's naked P.Def/P.Atk sit on CT_0's floor of 1
    // (`validateValue(…, 1, …)`), which the options lift them off.
    assert!(
        equipped_p_def >= base_p_def + 199.0,
        "the +200 P.Def option applied (was {base_p_def}, now {equipped_p_def})"
    );
    assert!(
        equipped_p_atk >= base_p_atk + 99.0,
        "…and the +100 P.Atk one (was {base_p_atk}, now {equipped_p_atk})"
    );

    // Unequip: both come back off, exactly.
    items::handle_use_item(&mut world, 1, &use_item_body(9500));
    assert_eq!(
        pcs(&world, 3001).p_def,
        base_p_def,
        "P.Def returns to its unaugmented value"
    );
    assert_eq!(pcs(&world, 3001).p_atk, base_p_atk, "and so does P.Atk");
}

#[test]
fn the_augment_bypass_opens_the_make_or_cancel_window() {
    let (mut world, mut rx, ..) = augment_world(20, 0);
    crate::game_loop::items::augment::open_window(&mut world, 1, 1);
    crate::game_loop::items::augment::open_window(&mut world, 1, 2);
    crate::game_loop::items::augment::open_window(&mut world, 1, 3);
    let pkts = drain(&mut rx);

    assert_eq!(pkts.len(), 2, "an unknown argument opens nothing");
    assert!(is_ex(
        &pkts[0],
        server_packets::opcodes::EX_SHOW_VARIATION_MAKE_WINDOW
    ));
    assert!(is_ex(
        &pkts[1],
        server_packets::opcodes::EX_SHOW_VARIATION_CANCEL_WINDOW
    ));
}

/// Scroll: Enchant Weapon (C-grade).
const ENCHANT_WEAPON_C: i32 = 951;

fn world_with_an_open_enchant_window() -> (World, UnboundedReceiver<bytes::Bytes>, i32, i32, i32) {
    let (mut world, mut rx, weapon, stone, gem) = augment_world(20, 0);
    world.data.enchant = crate::data::EnchantData::load_from(crate::data::DIST_GAME);
    inventory::add_inventory_item(&mut world, PLAYER, ENCHANT_WEAPON_C, 1).unwrap();
    let scroll = item_oid(&world, PLAYER, ENCHANT_WEAPON_C);
    on_packet(&mut world, 1, use_item_packet(scroll));
    drain(&mut rx);
    (world, rx, weapon, stone, gem)
}

fn enchant_packet(weapon: i32) -> Vec<u8> {
    [vec![cop::REQUEST_ENCHANT_ITEM], one_oid_body(weapon)].concat()
}

fn refine_packet(weapon: i32, stone: i32, gem: i32) -> Vec<u8> {
    ex_packet(
        cp::ex_opcodes::REQUEST_REFINE,
        &refine_body(weapon, stone, gem, 20),
    )
}

#[test]
fn a_weapon_can_be_augmented_and_then_enchanted_with_the_scroll_used_before() {
    let (mut world, _rx, weapon, stone, gem) = world_with_an_open_enchant_window();
    world.force_rolls(FIRST_STATS);
    on_packet(&mut world, 1, refine_packet(weapon, stone, gem));
    assert_eq!(augmentation_of(&world, weapon), Some((7281 << 16) + 1));
    assert_eq!(count_of(&world, LIFE_STONE_46), 0);
    assert_eq!(count_of(&world, ENCHANT_WEAPON_C), 1, "not used yet");

    world.force_rolls([0]);
    on_packet(&mut world, 1, enchant_packet(weapon));
    assert_eq!(enchant_level(&world, PLAYER, weapon), Some(1));
    assert_eq!(augmentation_of(&world, weapon), Some((7281 << 16) + 1));
    assert_eq!(count_of(&world, ENCHANT_WEAPON_C), 0);
    assert_eq!(count_of(&world, LONGSWORD), 1);
}

#[test]
fn a_weapon_broken_by_an_enchant_cannot_be_augmented_and_costs_nothing_more() {
    let (mut world, _rx, weapon, stone, gem) = world_with_an_open_enchant_window();
    world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap()
        .set_item_enchant(weapon, 4);
    world.force_rolls([999_999]);
    on_packet(&mut world, 1, enchant_packet(weapon));
    assert_eq!(count_of(&world, LONGSWORD), 0, "the enchant broke it");

    on_packet(&mut world, 1, refine_packet(weapon, stone, gem));
    assert_eq!(count_of(&world, LONGSWORD), 0);
    assert_eq!(count_of(&world, LIFE_STONE_46), 1);
    assert_eq!(count_of(&world, GEMSTONE_D), 20);
}

fn refine_fails(world: &mut World, rx: &mut UnboundedReceiver<bytes::Bytes>, packet: Vec<u8>) {
    on_packet(world, 1, packet);
    assert_eq!(
        ex_ints(&drain(rx), server_packets::opcodes::EX_VARIATION_RESULT),
        [0, 0, 0]
    );
    assert_eq!(count_of(world, LIFE_STONE_46), 1);
}

#[test]
fn the_smith_must_be_near() {
    let (mut world, mut rx, weapon, stone, gem) = augment_world(20, 0);
    world
        .objects
        .get_component_mut::<Position>(&PLAYER)
        .unwrap()
        .x = 1000;
    refine_fails(&mut world, &mut rx, refine_packet(weapon, stone, gem));
}

#[test]
fn a_stunned_player_cannot_augment() {
    let (mut world, mut rx, weapon, stone, gem) = augment_world(20, 0);
    let mut stun = crate::game_loop::tests::test_buff();
    stun.effect_flags = crate::model::skill::effect_flag::BLOCK_ACTIONS;
    let buffs = crate::model::components::skills::Buffs(vec![stun]);
    world.objects.add_components(&PLAYER, buffs);
    refine_fails(&mut world, &mut rx, refine_packet(weapon, stone, gem));
}

/// A top stone gives a skill far more often than a plain one: 60 % and 15 %.
#[test]
fn the_grade_of_the_stone_sets_the_chance_of_a_skill() {
    const TOP_LIFE_STONE_46: i32 = 8753;
    const FIRST_SKILL_OPTION: i32 = 14_561;
    let is_skill_rolled = |stone_id: i32| {
        let (mut world, _rx, weapon, plain_stone, gem) = augment_world(20, 0);
        inventory::add_inventory_item(&mut world, PLAYER, TOP_LIFE_STONE_46, 1).unwrap();
        let stone = if stone_id == LIFE_STONE_46 {
            plain_stone
        } else {
            item_oid(&world, PLAYER, stone_id)
        };
        world.force_rolls([59, 99, 50, 0, 0, 0, 0, 0]);
        on_packet(&mut world, 1, refine_packet(weapon, stone, gem));
        augmentation_of(&world, weapon).unwrap() >> 16 >= FIRST_SKILL_OPTION
    };
    assert!(is_skill_rolled(TOP_LIFE_STONE_46));
    assert!(!is_skill_rolled(LIFE_STONE_46));
}

/// The price goes by the crystals of the plain weapon, not by its enchant.
#[test]
fn the_removal_price_ignores_the_enchant() {
    const KATANA: i32 = 74;
    let (mut world, mut rx, ..) = augment_world(20, 0);
    inventory::add_inventory_item(&mut world, PLAYER, KATANA, 1).unwrap();
    let katana = item_oid(&world, PLAYER, KATANA);
    let inventory = world.objects.get_component_mut::<Inventory>(&PLAYER);
    let inventory = inventory.unwrap();
    inventory.set_augmentation(katana, 1);
    inventory.set_item_enchant(katana, 16);
    on_packet(
        &mut world,
        1,
        ex_packet(
            cp::ex_opcodes::REQUEST_CONFIRM_CANCEL_ITEM,
            &one_oid_body(katana),
        ),
    );
    let fields = ex_ints(
        &drain(&mut rx),
        server_packets::opcodes::EX_PUT_ITEM_RESULT_FOR_VARIATION_CANCEL,
    );
    assert_eq!(fields[4], 115_000);
}
