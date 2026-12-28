//! Which items a multisell exchange may count and take (CT_0 `MultiSellChoose`).

use super::*;
use crate::data::item_data::kinds::ItemKind;
use crate::data::item_data::template::ItemTemplate;
use crate::data::multisell_data::{Ingredient, MultisellEntry, MultisellList, Product};
use crate::game_loop::commerce::multisell::{handle_multi_sell_choose, separate_and_send};
use crate::model::inventory::Inventory;

const PLAYER: i32 = 3001;
const LIST: i32 = 990_700;
const SWORD: i32 = 9101;
const DUAL_SWORD: i32 = 9102;
const RECIPE: i32 = 9103;
const HEMP: i32 = 9104;
const ADENA: i32 = 57;

fn exchange_world(list: MultisellList) -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db_rx, rx) = shop_world();
    for (item_id, kind, is_stackable) in [
        (SWORD, ItemKind::Weapon, false),
        (DUAL_SWORD, ItemKind::Weapon, false),
        (RECIPE, ItemKind::Etc, true),
        (HEMP, ItemKind::Etc, true),
    ] {
        world.data.item_data.insert_for_test(ItemTemplate {
            item_id,
            name: format!("Item {item_id}"),
            kind,
            body_part: if kind == ItemKind::Weapon {
                crate::data::item_data::SLOT_R_HAND
            } else {
                0
            },
            is_stackable,
            ..ItemTemplate::for_test()
        });
    }
    world.data.multisells.insert_for_test(list);
    (world, rx)
}

fn ingredient(id: i32, count: i64) -> Ingredient {
    Ingredient {
        id,
        count,
        enchant_level: 0,
        maintain: false,
        is_tax: false,
    }
}

fn one_entry_list(ingredients: Vec<Ingredient>, product: i32, stackable: bool) -> MultisellList {
    MultisellList {
        list_id: LIST,
        is_chance_multisell: false,
        apply_taxes: false,
        maintain_enchantment: false,
        no_augmented: false,
        ingredient_multiplier: 1.0,
        product_multiplier: 1.0,
        entries: vec![MultisellEntry {
            ingredients,
            products: vec![Product {
                id: product,
                count: 1,
                chance: None,
                enchant_level: 0,
            }],
            stackable,
        }],
        npcs_allowed: None,
    }
}

/// Gives the player a sword with this enchant and augmentation.
fn give_sword(world: &mut World, enchant: i32, augmentation_id: i32) -> i32 {
    let oid = inventory::add_inventory_item(world, PLAYER, SWORD, 1).unwrap()[0];
    let inv = world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap();
    inv.set_item_enchant(oid, enchant);
    if augmentation_id != 0 {
        inv.set_augmentation(oid, augmentation_id);
    }
    oid
}

fn has_object(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Inventory>(&PLAYER)
        .unwrap()
        .by_object_id(object_id)
        .is_some()
}

fn exchange(world: &mut World, inventory_only: bool, enchant: i32, amount: i64) {
    separate_and_send(world, 1, PLAYER, None, LIST, inventory_only);
    handle_multi_sell_choose(
        world,
        1,
        &multisell_choose_body(LIST, 100_000 + enchant, amount),
    );
}

#[test]
fn the_least_enchanted_copy_is_taken() {
    for inventory_only in [false, true] {
        let (mut world, _rx) = exchange_world(one_entry_list(
            vec![ingredient(SWORD, 1)],
            DUAL_SWORD,
            false,
        ));
        let enchanted = give_sword(&mut world, 10, 0);
        let plain = give_sword(&mut world, 0, 0);

        exchange(&mut world, inventory_only, 0, 1);

        assert_eq!(count_of_item(&world, PLAYER, DUAL_SWORD), 1);
        assert!(has_object(&world, enchanted), "the +10 sword is kept");
        assert!(!has_object(&world, plain));
    }
}

#[test]
fn a_worn_copy_is_neither_counted_nor_taken() {
    let (mut world, _rx) = exchange_world(one_entry_list(
        vec![ingredient(SWORD, 2)],
        DUAL_SWORD,
        false,
    ));
    let worn = give_sword(&mut world, 0, 0);
    let spare = give_sword(&mut world, 5, 0);
    let item_data = world.data.item_data.clone();
    world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap()
        .equip_item(&item_data, worn);

    exchange(&mut world, false, 0, 1);
    assert_eq!(
        count_of_item(&world, PLAYER, DUAL_SWORD),
        0,
        "one sword short"
    );
    assert!(has_object(&world, worn) && has_object(&world, spare));

    let second_spare = give_sword(&mut world, 5, 0);
    exchange(&mut world, false, 0, 1);
    assert_eq!(count_of_item(&world, PLAYER, DUAL_SWORD), 1);
    assert!(has_object(&world, worn), "the worn sword is kept");
    assert!(!has_object(&world, spare) && !has_object(&world, second_spare));
}

#[test]
fn a_no_augmented_list_refuses_augmented_copies() {
    for inventory_only in [false, true] {
        let mut list = one_entry_list(vec![ingredient(SWORD, 1)], DUAL_SWORD, false);
        list.no_augmented = true;
        let (mut world, _rx) = exchange_world(list);
        let augmented = give_sword(&mut world, 0, 77);

        exchange(&mut world, inventory_only, 0, 1);
        assert_eq!(count_of_item(&world, PLAYER, DUAL_SWORD), 0);
        assert!(has_object(&world, augmented));

        let plain = give_sword(&mut world, 3, 0);
        exchange(&mut world, inventory_only, 0, 1);
        assert_eq!(count_of_item(&world, PLAYER, DUAL_SWORD), 1);
        assert!(has_object(&world, augmented) && !has_object(&world, plain));
    }
}

#[test]
fn a_maintain_enchantment_list_hands_on_enchant_and_augmentation() {
    let mut list = one_entry_list(vec![ingredient(SWORD, 1)], DUAL_SWORD, false);
    list.maintain_enchantment = true;
    let (mut world, _rx) = exchange_world(list);
    let enchanted = give_sword(&mut world, 7, 77);
    let plain = give_sword(&mut world, 0, 0);

    exchange(&mut world, true, 7, 1);

    let product = inv_item(&world, PLAYER, DUAL_SWORD).expect("exchanged");
    assert_eq!((product.enchant_level, product.augmentation_id), (7, 77));
    assert!(!has_object(&world, enchanted) && has_object(&world, plain));
}

#[test]
fn crafting_needs_the_recipe_and_consumes_one_each_time() {
    let recipe = Ingredient {
        maintain: true,
        ..ingredient(RECIPE, 1)
    };
    let list = one_entry_list(vec![recipe, ingredient(HEMP, 5)], 1061, true);
    let (mut world, _rx) = exchange_world(list);
    inventory::add_inventory_item(&mut world, PLAYER, HEMP, 100);
    let crafted = |world: &World| count_of_item(world, PLAYER, 1061);

    exchange(&mut world, false, 0, 1);
    assert_eq!(crafted(&world), 0, "no recipe");

    inventory::add_inventory_item(&mut world, PLAYER, RECIPE, 3);
    exchange(&mut world, false, 0, 4);
    assert_eq!(crafted(&world), 0, "four crafts need four recipes");

    exchange(&mut world, false, 0, 2);
    assert_eq!(crafted(&world), 2);
    assert_eq!(count_of_item(&world, PLAYER, RECIPE), 1);
    assert_eq!(count_of_item(&world, PLAYER, HEMP), 90);

    // `AltBlacksmithUseRecipes = False`: the recipe is still needed, but kept.
    world.cfg.character.alt_blacksmith_use_recipes = false;
    exchange(&mut world, false, 0, 4);
    assert_eq!(crafted(&world), 6);
    assert_eq!(count_of_item(&world, PLAYER, RECIPE), 1);
}

#[test]
fn clan_reputation_is_kept_when_the_adena_is_missing() {
    const CLAN: i32 = 70;
    let list = one_entry_list(
        vec![ingredient(-200, 500), ingredient(ADENA, 5_000)],
        DUAL_SWORD,
        false,
    );
    let (mut world, _rx) = exchange_world(list);
    let mut clan = test_clan(CLAN, PLAYER);
    clan.reputation_score = 800;
    world.clans.insert(CLAN, clan);
    let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    player.clan_id = CLAN;
    player.clan_leader = true;

    exchange(&mut world, false, 0, 1);
    assert_eq!(world.clans[&CLAN].reputation_score, 800);

    inventory::add_inventory_item(&mut world, PLAYER, ADENA, 5_000);
    exchange(&mut world, false, 0, 1);
    assert_eq!(world.clans[&CLAN].reputation_score, 300);
    assert_eq!(count_of_item(&world, PLAYER, DUAL_SWORD), 1);
}

#[test]
fn the_shipped_lists_carry_the_no_augmented_flag() {
    let lists = crate::data::multisell_data::MultisellData::load_from(
        crate::data::DIST_GAME,
        dist::items(),
        true,
        true,
    );
    assert!(lists.get(1006).unwrap().no_augmented);
    assert!(!lists.get(1002).unwrap().no_augmented);
}
