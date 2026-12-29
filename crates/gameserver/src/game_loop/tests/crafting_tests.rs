use super::*;

use crate::data::item_data::SLOT_R_HAND;
use crate::data::item_data::kinds::{CrystalType, EtcItemType, ItemHandler, ItemKind};
use crate::data::item_data::template::ItemTemplate;
use crate::data::recipe_data::{RareProduction, RecipeList};
use crate::game_loop::commerce::crafting;
use crate::model::components::commerce::RecipeBook;
use crate::model::components::skills::SkillBook;
use crate::model::inventory::Inventory;

const MATERIAL: i32 = 1869; // Iron Ore (stackable)
const PRODUCT: i32 = 3; // Broadsword (weapon)
const RECIPE_ITEM: i32 = 1786; // "Recipe: Broadsword" etc item
const RECIPE_LIST: i32 = 2; // dwarven, 100% success
const RECIPE_LIST_FAIL: i32 = 20; // dwarven, 0% success
const RECIPE_LIST_RARE: i32 = 30; // dwarven, has a masterwork rare
const RARE_PRODUCT: i32 = 4;

fn etc_template(item_id: i32, name: &str, stackable: bool, handler: ItemHandler) -> ItemTemplate {
    ItemTemplate {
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
        item_id,
        name: name.into(),
        kind: ItemKind::Etc,
        body_part: 0,
        weight: 0,
        is_stackable: stackable,
        is_infinite: false,
        type1: 0,
        type2: 0,
        is_quest_item: false,
        is_sellable: true,
        is_freightable: false,
        price: 10,
        handler,
        crystal_type: CrystalType::None,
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
        etc_item_type: EtcItemType::Other,
        enchant_enabled: false,
        is_magic_weapon: false,
    }
}

fn weapon_template(item_id: i32, name: &str) -> ItemTemplate {
    ItemTemplate {
        kind: ItemKind::Weapon,
        body_part: SLOT_R_HAND,
        ..etc_template(item_id, name, false, ItemHandler::None)
    }
}

fn recipe(id: i32, success_rate: i32, rare: Option<RareProduction>) -> RecipeList {
    RecipeList {
        id,
        level: 1,
        recipe_item_id: RECIPE_ITEM,
        name: format!("mk_{id}"),
        success_rate,
        item_id: PRODUCT,
        count: 1,
        rare,
        is_dwarven: true,
        ingredients: vec![(MATERIAL, 2)],
        mp_use: 30,
        hp_use: 0,
        alt_exp: None,
        alt_sp: None,
        alt_gim: 1,
    }
}
/// Insert the item + recipe fixtures into a `cast_test_world`, and give the
/// world a live object-id pool so crafted items can be allocated.
fn install_fixtures(world: &mut World) {
    world.id_pool = 0x4000_0000..0x4000_0100;
    world
        .data
        .item_data
        .insert_for_test(etc_template(57, "Adena", true, ItemHandler::None));
    world.data.item_data.insert_for_test(etc_template(
        MATERIAL,
        "Iron Ore",
        true,
        ItemHandler::None,
    ));
    world.data.item_data.insert_for_test(etc_template(
        RECIPE_ITEM,
        "Recipe: Broadsword",
        false,
        ItemHandler::Recipes,
    ));
    world
        .data
        .item_data
        .insert_for_test(weapon_template(PRODUCT, "Broadsword"));
    world
        .data
        .item_data
        .insert_for_test(weapon_template(RARE_PRODUCT, "Broadsword*"));
    world
        .data
        .recipes
        .insert_for_test(recipe(RECIPE_LIST, 100, None));
    world
        .data
        .recipes
        .insert_for_test(recipe(RECIPE_LIST_FAIL, 0, None));
    world.data.recipes.insert_for_test(recipe(
        RECIPE_LIST_RARE,
        100,
        Some(RareProduction {
            item_id: RARE_PRODUCT,
            count: 1,
            rarity: 100,
        }),
    ));
    // The recipe item (1786) teaches whichever list `by_recipe_item_id` resolves;
    // insert_for_test keys `by_item` by the last recipe with that recipe_item_id.
    // Re-insert the canonical teaching target so learning maps to RECIPE_LIST.
    world
        .data
        .recipes
        .insert_for_test(recipe(RECIPE_LIST, 100, None));
}

fn learn_skill(world: &mut World, oid: i32, skill_id: i32) {
    world
        .objects
        .get_component_mut::<SkillBook>(&oid)
        .unwrap()
        .0
        .insert(skill_id, 1);
}

/// Using a recipe item registers it and consumes the item.
#[test]
fn using_recipe_item_registers_recipe() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    learn_skill(&mut world, 3001, 172); // Create Dwarven
    give_item(&mut world, 3001, 9001, RECIPE_ITEM, 1);
    drain(&mut rx);

    items::handle_use_item(&mut world, 1, &use_item_body(9001));

    assert!(
        world
            .objects
            .get_component::<RecipeBook>(&3001)
            .unwrap()
            .dwarven
            .contains(&RECIPE_LIST),
        "recipe registered"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&3001)
            .unwrap()
            .count_of(RECIPE_ITEM),
        0,
        "recipe item consumed"
    );
    let out = drain(&mut rx);
    assert!(
        out.iter()
            .any(|p| p[0] == server_packets::opcodes::SYSTEM_MESSAGE
                && sm_id(p) == server_packets::sm_ids::S1_HAS_BEEN_ADDED),
        "S1_HAS_BEEN_ADDED sent"
    );
}

/// Learning without the craft skill is refused (no book change).
#[test]
fn learn_refused_without_craft_ability() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    give_item(&mut world, 3001, 9001, RECIPE_ITEM, 1);
    drain(&mut rx);

    items::handle_use_item(&mut world, 1, &use_item_body(9001));

    assert!(
        world
            .objects
            .get_component::<RecipeBook>(&3001)
            .unwrap()
            .dwarven
            .is_empty(),
        "not registered"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&3001)
            .unwrap()
            .count_of(RECIPE_ITEM),
        1,
        "recipe item kept"
    );
    let out = drain(&mut rx);
    assert!(has_sm(&out, server_packets::sm_ids::THE_RECIPE_CANNOT_BE_REGISTERED_YOU_DO_NOT_HAVE_THE_ABILITY_TO_CREATE_ITEMS));
}

/// Self-craft success: materials + MP consumed, product created, make-info +
/// earned message sent.
#[test]
fn self_craft_success_consumes_and_rewards() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    learn_skill(&mut world, 3001, 172);
    world
        .objects
        .get_component_mut::<RecipeBook>(&3001)
        .unwrap()
        .dwarven
        .push(RECIPE_LIST);
    give_item(&mut world, 3001, 9001, MATERIAL, 10);
    let mp0 = pvit(&world, 3001).cur_mp;
    drain(&mut rx);

    crafting::handle_make_self(&mut world, 1, RECIPE_LIST);

    let inv = world.objects.get_component::<Inventory>(&3001).unwrap();
    assert_eq!(inv.count_of(PRODUCT), 1, "product crafted");
    assert_eq!(inv.count_of(MATERIAL), 8, "2 materials consumed");
    assert_eq!(pvit(&world, 3001).cur_mp, mp0 - 30.0, "MP consumed");
    let out = drain(&mut rx);
    assert!(
        out.iter()
            .any(|p| p[0] == server_packets::opcodes::RECIPE_ITEM_MAKE_INFO && p[17] == 1),
        "RecipeItemMakeInfo success=1 sent"
    );
    assert!(
        has_sm(&out, server_packets::sm_ids::YOU_HAVE_EARNED_S1),
        "earned message"
    );
}

/// A missing material aborts before any consumption.
#[test]
fn self_craft_missing_material_aborts() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    learn_skill(&mut world, 3001, 172);
    world
        .objects
        .get_component_mut::<RecipeBook>(&3001)
        .unwrap()
        .dwarven
        .push(RECIPE_LIST);
    give_item(&mut world, 3001, 9001, MATERIAL, 1); // need 2, only 1
    let mp0 = pvit(&world, 3001).cur_mp;
    drain(&mut rx);

    crafting::handle_make_self(&mut world, 1, RECIPE_LIST);

    let inv = world.objects.get_component::<Inventory>(&3001).unwrap();
    assert_eq!(inv.count_of(PRODUCT), 0, "nothing crafted");
    assert_eq!(inv.count_of(MATERIAL), 1, "material not consumed");
    assert_eq!(pvit(&world, 3001).cur_mp, mp0, "MP not consumed");
    let out = drain(&mut rx);
    assert!(
        has_sm(
            &out,
            server_packets::sm_ids::YOU_ARE_MISSING_S2_S1_REQUIRED_TO_CREATE_THAT
        ),
        "need-more message"
    );
}

/// Failure roll (0% success) still consumes materials but produces nothing.
#[test]
fn self_craft_failure_consumes_materials_no_product() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    learn_skill(&mut world, 3001, 172);
    world
        .objects
        .get_component_mut::<RecipeBook>(&3001)
        .unwrap()
        .dwarven
        .push(RECIPE_LIST_FAIL);
    give_item(&mut world, 3001, 9001, MATERIAL, 10);
    drain(&mut rx);

    crafting::handle_make_self(&mut world, 1, RECIPE_LIST_FAIL);

    let inv = world.objects.get_component::<Inventory>(&3001).unwrap();
    assert_eq!(inv.count_of(PRODUCT), 0, "no product on failure");
    assert_eq!(inv.count_of(MATERIAL), 8, "materials still consumed");
    let out = drain(&mut rx);
    assert!(
        has_sm(&out, server_packets::sm_ids::YOU_FAILED_AT_MIXING_THE_ITEM),
        "mixing-failed message"
    );
}

/// Masterwork: a recipe with a rare production and a rolled hit yields the rare item.
#[test]
fn self_craft_rolls_masterwork_rare() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    learn_skill(&mut world, 3001, 172);
    world
        .objects
        .get_component_mut::<RecipeBook>(&3001)
        .unwrap()
        .dwarven
        .push(RECIPE_LIST_RARE);
    give_item(&mut world, 3001, 9001, MATERIAL, 10);
    // roll order: success (< 100) then masterwork (<= 100). Force both to hit.
    world.force_rolls([0, 0]);
    drain(&mut rx);

    crafting::handle_make_self(&mut world, 1, RECIPE_LIST_RARE);

    let inv = world.objects.get_component::<Inventory>(&3001).unwrap();
    assert_eq!(inv.count_of(RARE_PRODUCT), 1, "rare masterwork crafted");
    assert_eq!(inv.count_of(PRODUCT), 0, "normal product not also given");
}

/// Manufacture store end-to-end: a customer buys a craft from another player's
/// store — product + materials on the customer, adena to the manufacturer, MP
/// off the manufacturer.
#[test]
fn manufacture_store_craft_for_customer() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    let mut m_rx = ingame_caster(&mut world, 1, 3001, 0, 0); // manufacturer
    let mut c_rx = ingame_caster(&mut world, 2, 3002, 20, 0); // customer nearby
    learn_skill(&mut world, 3001, 172);
    world
        .objects
        .get_component_mut::<RecipeBook>(&3001)
        .unwrap()
        .dwarven
        .push(RECIPE_LIST);
    give_item(&mut world, 3002, 9101, MATERIAL, 10); // customer holds materials
    give_item(&mut world, 3002, 9102, 57, 5000); // customer adena
    let mp0 = pvit(&world, 3001).cur_mp;

    // Manufacturer opens a store selling the craft at 1000 adena.
    crafting::handle_list_set(
        &mut world,
        1,
        vec![cp::commerce::ManufactureLine {
            recipe_id: RECIPE_LIST,
            cost: 1000,
        }],
    );
    assert!(crafting::is_manufacture_owner(&world, 3001), "store active");
    drain(&mut m_rx);
    drain(&mut c_rx);

    on_packet(&mut world, 2, shop_make_item_packet(RECIPE_LIST, 1000));

    let cust = world.objects.get_component::<Inventory>(&3002).unwrap();
    assert_eq!(cust.count_of(PRODUCT), 1, "product delivered to customer");
    assert_eq!(cust.count_of(MATERIAL), 8, "customer materials consumed");
    assert_eq!(cust.adena(), 4000, "customer paid 1000 adena");
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&3001)
            .unwrap()
            .adena(),
        1000,
        "manufacturer received fee"
    );
    assert_eq!(
        pvit(&world, 3001).cur_mp,
        mp0 - 30.0,
        "manufacturer MP consumed"
    );
    // Customer sees the earned message.
    assert!(has_sm(
        &drain(&mut c_rx),
        server_packets::sm_ids::YOU_HAVE_EARNED_S1
    ));
}

/// G19 `EnlargeSlot`: Expand Dwarven Craft (1368, real dist data) raises
/// `dwarf_recipe_limit` via `Stat::RecipeDwarven`. Before this slice the
/// effect fell through (unregistered `<effect name>`) and the skill did
/// nothing — a book capped at the config base stayed capped forever.
/// Learning it goes through the same `recompute_conditioned_passives` path
/// `handle_request_acquire_skill` now calls, so this also exercises that a
/// freshly learned passive contributes its stat immediately.
#[test]
fn enlarge_slot_expand_dwarven_craft_raises_recipe_limit() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    world.data.skill_data = dist::skills_owned();
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    learn_skill(&mut world, 3001, 172); // Create Dwarven
    give_item(&mut world, 3001, 9001, RECIPE_ITEM, 1);

    // Fill the book to the config base limit with unrelated ids.
    let base = world.cfg.character.dwarf_recipe_limit;
    world
        .objects
        .get_component_mut::<RecipeBook>(&3001)
        .unwrap()
        .dwarven = (100..100 + base).collect();
    drain(&mut rx);

    items::handle_use_item(&mut world, 1, &use_item_body(9001));
    assert!(
        !world
            .objects
            .get_component::<RecipeBook>(&3001)
            .unwrap()
            .dwarven
            .contains(&RECIPE_LIST),
        "refused at the base limit"
    );
    assert!(has_sm(
        &drain(&mut rx),
        server_packets::sm_ids::UP_TO_S1_RECIPES_CAN_BE_REGISTERED
    ));

    // Learn Expand Dwarven Craft lvl1 (+6, real dist data) and retry.
    learn_skill(&mut world, 3001, 1368);
    crate::game_loop::stats::passive_skills::recompute_conditioned_passives(&mut world, 3001);
    give_item(&mut world, 3001, 9002, RECIPE_ITEM, 1);
    drain(&mut rx);

    items::handle_use_item(&mut world, 1, &use_item_body(9002));
    assert!(
        world
            .objects
            .get_component::<RecipeBook>(&3001)
            .unwrap()
            .dwarven
            .contains(&RECIPE_LIST),
        "registered once the passive raises the limit past the book's current size"
    );
}

/// Two `UserInfo` fields that were hard-coded 0 while the state backing them
/// existed: the **large clan crest** (read off the player's clan) and the
/// **cursed-weapon stage** that colours a wielder's name. (CT_0's `UserInfo`
/// carries no raid-boss points.)
///
/// Build the packet twice and compare, so no byte offsets are baked in.
#[test]
fn user_info_carries_the_large_crest_and_cursed_stage() {
    const OID: i32 = 7402;

    let build = |world: &World| {
        let v = model::PlayerView::of_world(world, OID).expect("a live player");
        crate::network::user_info::user_info(
            &v,
            &world.data,
            &crate::game_loop::character::player_info::char_info_state(world, OID),
        )
    };
    let one_byte_diff = |before: &[u8], after: &[u8]| -> Vec<usize> {
        assert_eq!(before.len(), after.len(), "same packet shape");
        (0..before.len())
            .filter(|&i| before[i] != after[i])
            .collect()
    };

    // --- the large clan crest ---
    let (mut world, ..) = cast_test_world();
    let _rx = ingame_caster(&mut world, 1, OID, 0, 0);
    world.clans.insert(77, test_clan(77, OID));
    world
        .objects
        .get_component_mut::<Player>(&OID)
        .unwrap()
        .clan_id = 77;
    let before = build(&world);
    world.clans.get_mut(&77).unwrap().crest_large_id = 0x0A0B_0C0D;
    assert_eq!(
        one_byte_diff(&before, &build(&world)).len(),
        4,
        "the large crest is a dword of its own"
    );

    // --- the cursed-weapon stage ---
    let (mut world, ..) = cast_test_world();
    let _rx = ingame_caster(&mut world, 1, OID, 0, 0);
    let before = build(&world);
    world
        .objects
        .get_component_mut::<Player>(&OID)
        .unwrap()
        .cursed_weapon_equipped_id = 8190;
    // Equipped but the weapon is not in the world's list yet → still stage 0.
    assert!(
        one_byte_diff(&before, &build(&world)).is_empty(),
        "an unknown cursed weapon reports no stage"
    );
    // Load the real Zariche/Akamanah definitions, then mark one wielded.
    world.data.cursed_weapons = crate::data::CursedWeaponData::load_from(crate::data::DIST_GAME);
    world.cursed_weapons = world.data.cursed_weapons.weapons.clone();
    let cw = world
        .cursed_weapons
        .iter_mut()
        .find(|c| c.item_id == 8190)
        .expect("Zariche 8190 is in the dist");
    cw.is_activated = true;
    cw.nb_kills = 12;
    cw.stage_kills = 3;
    cw.skill_max_level = 10;
    let diffs = one_byte_diff(&before, &build(&world));
    assert_eq!(diffs.len(), 1, "the stage (an int) differs in one byte");
    let after = build(&world);
    assert_eq!(after[diffs[0]], 5, "1 + 12/3 = stage 5");
}

/// **`AltGameCreation = True` stages the craft** (G33): the session parks on
/// the crafter (`isCrafting` — the offline-mode gate observes it), nothing is
/// consumed up front, each pass pays its share of the stat use and "equips" a
/// grab of materials with SM 368, and the finish settles: materials taken,
/// product granted, session gone.
#[test]
fn alt_game_creation_stages_the_craft() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    world.cfg.character.alt_game_creation = true;
    // Zero the XP/SP knobs: the award path would level the test player against
    // this world's EMPTY exp tables, whose recompute clamps vitals to a
    // missing template (see the empty-fixture-tables trap).
    world.cfg.character.alt_game_creation_xp_rate = 0.0;
    world.cfg.character.alt_game_creation_sp_rate = 0.0;
    let mut rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    learn_skill(&mut world, 3001, 172); // create-dwarven lvl 1 → grab 1/pass → 2 passes
    world
        .objects
        .get_component_mut::<RecipeBook>(&3001)
        .unwrap()
        .dwarven
        .push(RECIPE_LIST);
    give_item(&mut world, 3001, 9001, MATERIAL, 10);
    let mp0 = pvit(&world, 3001).cur_mp;
    drain(&mut rx);

    crafting::handle_make_self(&mut world, 1, RECIPE_LIST);
    assert!(
        crafting::is_crafting(&world, 3001),
        "the staged session parked on the crafter"
    );
    {
        let inv = world.objects.get_component::<Inventory>(&3001).unwrap();
        assert_eq!(inv.count_of(MATERIAL), 10, "nothing consumed up front");
        assert_eq!(inv.count_of(PRODUCT), 0);
    }

    // First pass: half the stat use (30 / 2 passes), one material grabbed.
    advance_ticks(&mut world, 1);
    assert_eq!(pvit(&world, 3001).cur_mp, mp0 - 15.0, "per-pass stat share");
    assert!(crafting::is_crafting(&world, 3001), "still crafting");
    assert!(
        has_sm(&drain(&mut rx), server_packets::sm_ids::EQUIPPED_S1_S2),
        "the grab announced itself"
    );

    // Second pass + the finish settle.
    advance_ticks(&mut world, 6);
    assert!(!crafting::is_crafting(&world, 3001), "session closed");
    let inv = world.objects.get_component::<Inventory>(&3001).unwrap();
    assert_eq!(inv.count_of(PRODUCT), 1, "product crafted");
    assert_eq!(inv.count_of(MATERIAL), 8, "materials settled at the finish");
    assert_eq!(pvit(&world, 3001).cur_mp, mp0 - 30.0, "full stat use paid");
    assert!(
        has_sm(&drain(&mut rx), server_packets::sm_ids::YOU_HAVE_EARNED_S1),
        "earned message"
    );
}

/// **`RequestRecipeShopManagePrev` (0xC0) re-opens the seller's list.** The
/// browse window's back button — the customer already has the store open and
/// asks for the list again.
#[test]
fn the_manufacture_browse_back_button_resends_the_list() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    let _m_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let mut c_rx = ingame_caster(&mut world, 2, 3002, 20, 0);
    learn_skill(&mut world, 3001, 172);
    world
        .objects
        .get_component_mut::<RecipeBook>(&3001)
        .unwrap()
        .dwarven
        .push(RECIPE_LIST);
    crafting::handle_list_set(
        &mut world,
        1,
        vec![cp::commerce::ManufactureLine {
            recipe_id: RECIPE_LIST,
            cost: 1000,
        }],
    );
    // The customer is targeting the shop owner, which is what Java reads.
    world.objects.add_components(&3002, TargetRef(Some(3001)));
    drain(&mut c_rx);

    on_packet(&mut world, 2, vec![cop::REQUEST_RECIPE_SHOP_MANAGE_PREV]);

    assert!(
        has_opcode(
            &drain(&mut c_rx),
            server_packets::opcodes::RECIPE_SHOP_SELL_LIST
        ),
        "the sell list goes back out"
    );
}

/// **With no target the back button is refused**, not answered with an empty
/// window — Java's `getTarget() == null` arm sends `ActionFailed`.
#[test]
fn the_manufacture_back_button_needs_a_targeted_player() {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    let mut c_rx = ingame_caster(&mut world, 2, 3002, 20, 0);
    drain(&mut c_rx);

    on_packet(&mut world, 2, vec![cop::REQUEST_RECIPE_SHOP_MANAGE_PREV]);

    let out = drain(&mut c_rx);
    assert!(
        !has_opcode(&out, server_packets::opcodes::RECIPE_SHOP_SELL_LIST),
        "no list without a target"
    );
    assert!(
        has_opcode(&out, server_packets::opcodes::ACTION_FAIL),
        "the click is answered"
    );
}

const MAKER: i32 = 3001;
const CUSTOMER: i32 = 3002;
const MAKER_CLIENT: u32 = 1;
const CUSTOMER_CLIENT: u32 = 2;
/// `FloodProtectorManufactureInterval` is 3 ticks between two crafts.
const FLOOD_PROTECTION_TICKS: u64 = 4;

fn craft_packet(opcode: u8, values: &[i32]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcode);
    for &value in values {
        w.write_i32(value);
    }
    w.into_bytes()
}

fn shop_make_item_packet(recipe_id: i32, price_seen: i32) -> Vec<u8> {
    craft_packet(
        cop::REQUEST_RECIPE_SHOP_MAKE_ITEM,
        &[MAKER, recipe_id, price_seen],
    )
}

fn set_workshop_price(world: &mut World, price: i32) {
    on_packet(
        world,
        MAKER_CLIENT,
        craft_packet(cop::REQUEST_RECIPE_SHOP_LIST_SET, &[1, RECIPE_LIST, price]),
    );
}

/// The maker knows the recipe, the customer holds 10 materials and 5000 adena.
fn maker_and_customer() -> (
    World,
    UnboundedReceiver<bytes::Bytes>,
    UnboundedReceiver<bytes::Bytes>,
) {
    let (mut world, ..) = cast_test_world();
    install_fixtures(&mut world);
    let maker_rx = ingame_caster(&mut world, MAKER_CLIENT, MAKER, 0, 0);
    let customer_rx = ingame_caster(&mut world, CUSTOMER_CLIENT, CUSTOMER, 20, 0);
    learn_skill(&mut world, MAKER, 172);
    world
        .objects
        .get_component_mut::<RecipeBook>(&MAKER)
        .unwrap()
        .dwarven
        .push(RECIPE_LIST);
    give_item(&mut world, MAKER, 9001, MATERIAL, 10);
    give_item(&mut world, CUSTOMER, 9101, MATERIAL, 10);
    give_item(&mut world, CUSTOMER, 9102, 57, 5000);
    (world, maker_rx, customer_rx)
}

fn refill_maker_mp(world: &mut World) {
    let vitals = world.objects.get_component_mut::<Vitals>(&MAKER).unwrap();
    vitals.cur_mp = f64::from(vitals.max_mp);
}

/// The numbers after the opcode of a packet that holds only ints.
fn ints_of(packet: &[u8]) -> Vec<i32> {
    packet[1..]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|int_bytes| i32::from_le_bytes(*int_bytes))
        .collect()
}

fn ints_of_opcode(rx: &mut UnboundedReceiver<bytes::Bytes>, opcode: u8) -> Vec<i32> {
    let packets = drain(rx);
    let packet = packets.iter().rev().find(|p| p[0] == opcode);
    ints_of(packet.unwrap_or_else(|| panic!("no packet {opcode:#x}")))
}

/// Opens the recipe in the workshop and returns the price that the window shows.
fn price_in_the_window(world: &mut World, rx: &mut UnboundedReceiver<bytes::Bytes>) -> i32 {
    drain(rx);
    on_packet(
        world,
        CUSTOMER_CLIENT,
        craft_packet(cop::REQUEST_RECIPE_SHOP_MAKE_INFO, &[MAKER, RECIPE_LIST]),
    );
    let max_mp = pvit(world, MAKER).max_mp;
    let shown = ints_of_opcode(rx, server_packets::opcodes::RECIPE_SHOP_ITEM_INFO);
    let nothing_tried = -1;
    assert_eq!(shown[..2], [MAKER, RECIPE_LIST]);
    assert_eq!(shown[3..5], [max_mp, nothing_tried]);
    shown[5]
}

/// The customer pays the price that the window shows, or nothing.
#[test]
fn a_workshop_price_changed_after_the_customer_saw_it_is_refused() {
    for changed_price in [3000, 500] {
        let (mut world, _maker_rx, mut customer_rx) = maker_and_customer();
        set_workshop_price(&mut world, 1000);
        let price_seen = price_in_the_window(&mut world, &mut customer_rx);
        assert_eq!(price_seen, 1000);
        set_workshop_price(&mut world, changed_price);

        on_packet(
            &mut world,
            CUSTOMER_CLIENT,
            shop_make_item_packet(RECIPE_LIST, price_seen),
        );

        assert_eq!(adena_of(&world, CUSTOMER), 5000, "nothing paid");
        assert_eq!(count_of_item(&world, CUSTOMER, MATERIAL), 10);
        assert!(has_sm(
            &drain(&mut customer_rx),
            server_packets::sm_ids::THE_OWNER_OF_THE_PRIVATE_MANUFACTURING_STORE_HAS_CHANGED_THE_PRICE_FOR_CREATING_THIS_ITEM_PLEASE_CHECK_THE_NEW_PRICE_BEFORE_TRYING_AGAIN
        ));

        let price_seen = price_in_the_window(&mut world, &mut customer_rx);
        advance_ticks(&mut world, FLOOD_PROTECTION_TICKS);
        on_packet(
            &mut world,
            CUSTOMER_CLIENT,
            shop_make_item_packet(RECIPE_LIST, price_seen),
        );
        assert_eq!(
            adena_of(&world, CUSTOMER),
            5000 - i64::from(changed_price),
            "the new price is paid once the customer has seen it"
        );
        let status_and_price = &ints_of_opcode(
            &mut customer_rx,
            server_packets::opcodes::RECIPE_SHOP_ITEM_INFO,
        )[4..];
        assert_eq!(status_and_price, [1, changed_price]);
    }
}

#[test]
fn a_customer_can_order_twice_from_the_same_price_list() {
    let (mut world, _maker_rx, _customer_rx) = maker_and_customer();
    set_workshop_price(&mut world, 1000);

    for _ in 0..2 {
        refill_maker_mp(&mut world);
        on_packet(
            &mut world,
            CUSTOMER_CLIENT,
            shop_make_item_packet(RECIPE_LIST, 1000),
        );
        advance_ticks(&mut world, FLOOD_PROTECTION_TICKS);
    }

    assert_eq!(adena_of(&world, CUSTOMER), 3000);
    assert_eq!(count_of_item(&world, CUSTOMER, PRODUCT), 2);
}

fn open_trade_between_maker_and_customer(world: &mut World) {
    on_packet(
        world,
        CUSTOMER_CLIENT,
        craft_packet(cop::TRADE_REQUEST, &[MAKER]),
    );
    on_packet(
        world,
        MAKER_CLIENT,
        craft_packet(cop::ANSWER_TRADE_REQUEST, &[1]),
    );
    assert!(
        world
            .objects
            .has_component::<crate::model::components::commerce::Trade>(&MAKER)
    );
}

/// C4 `RequestRecipeBookItemMake` and `RequestRecipeShopSetList` answer 1125.
#[test]
fn nothing_is_crafted_during_a_trade() {
    let (mut world, mut maker_rx, _customer_rx) = maker_and_customer();
    open_trade_between_maker_and_customer(&mut world);

    for packet in [
        craft_packet(cop::REQUEST_RECIPE_ITEM_MAKE_SELF, &[RECIPE_LIST]),
        craft_packet(cop::REQUEST_RECIPE_SHOP_LIST_SET, &[1, RECIPE_LIST, 1000]),
    ] {
        drain(&mut maker_rx);
        on_packet(&mut world, MAKER_CLIENT, packet);
        assert!(has_sm(
            &drain(&mut maker_rx),
            server_packets::sm_ids::AN_ITEM_MAY_NOT_BE_CREATED_WHILE_ENGAGED_IN_TRADING
        ));
    }

    assert_eq!(count_of_item(&world, MAKER, MATERIAL), 10);
    assert!(!crafting::is_manufacture_owner(&world, MAKER));
}

/// C4 `RequestRecipeShopItemMake` answers 1125 too.
#[test]
fn a_trading_customer_cannot_order_from_a_workshop() {
    const PARTNER: i32 = 3003;
    const PARTNER_CLIENT: u32 = 3;
    let (mut world, _maker_rx, mut customer_rx) = maker_and_customer();
    let _partner_rx = ingame_caster(&mut world, PARTNER_CLIENT, PARTNER, 40, 0);
    set_workshop_price(&mut world, 1000);
    on_packet(
        &mut world,
        CUSTOMER_CLIENT,
        craft_packet(cop::TRADE_REQUEST, &[PARTNER]),
    );
    on_packet(
        &mut world,
        PARTNER_CLIENT,
        craft_packet(cop::ANSWER_TRADE_REQUEST, &[1]),
    );
    drain(&mut customer_rx);

    on_packet(
        &mut world,
        CUSTOMER_CLIENT,
        shop_make_item_packet(RECIPE_LIST, 1000),
    );

    assert_eq!(adena_of(&world, CUSTOMER), 5000);
    assert!(has_sm(
        &drain(&mut customer_rx),
        server_packets::sm_ids::AN_ITEM_MAY_NOT_BE_CREATED_WHILE_ENGAGED_IN_TRADING
    ));
}

fn enter_attack_stance(world: &mut World, player: i32) {
    let stance_until_tick = world.tick + 150;
    world.objects.add_components(
        &player,
        crate::model::components::combat::AttackState {
            stance_until_tick,
            ..Default::default()
        },
    );
}

/// CT_0 `RecipeManager.requestMakeItem` with `CraftingInCombat`.
#[test]
fn crafting_in_combat_follows_the_setting() {
    for (allowed_in_combat, materials_left) in [(false, 10), (true, 8)] {
        let (mut world, mut maker_rx, _customer_rx) = maker_and_customer();
        world.cfg.character.crafting_in_combat = allowed_in_combat;
        enter_attack_stance(&mut world, MAKER);
        drain(&mut maker_rx);

        on_packet(
            &mut world,
            MAKER_CLIENT,
            craft_packet(cop::REQUEST_RECIPE_ITEM_MAKE_SELF, &[RECIPE_LIST]),
        );

        assert_eq!(count_of_item(&world, MAKER, MATERIAL), materials_left);
        assert_eq!(
            has_sm(
                &drain(&mut maker_rx),
                server_packets::sm_ids::WHILE_YOU_ARE_ENGAGED_IN_COMBAT_YOU_CANNOT_OPERATE_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP
            ),
            !allowed_in_combat
        );
    }
}

/// The stance lasts 15 seconds after the last blow, not only during a swing.
#[test]
fn a_workshop_cannot_be_opened_in_attack_stance() {
    let (mut world, _maker_rx, _customer_rx) = maker_and_customer();
    enter_attack_stance(&mut world, MAKER);

    set_workshop_price(&mut world, 1000);

    assert!(!crafting::is_manufacture_owner(&world, MAKER));
}

fn order_at_the_workshop(world: &mut World) {
    advance_ticks(world, FLOOD_PROTECTION_TICKS);
    on_packet(
        world,
        CUSTOMER_CLIENT,
        shop_make_item_packet(RECIPE_LIST, 1000),
    );
}

fn open_setup_window(world: &mut World) {
    const DWARVEN_MANUFACTURE: i32 = 37;
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_ACTION_USE);
    w.write_i32(DWARVEN_MANUFACTURE);
    w.write_i32(0);
    w.write_u8(0);
    on_packet(world, MAKER_CLIENT, w.into_bytes());
}

/// The setup window: book, MP and max MP, the known recipes, the chosen ones. The list
/// is still there after the workshop was closed.
#[test]
fn the_setup_window_remembers_the_last_workshop() {
    let (mut world, mut maker_rx, _customer_rx) = maker_and_customer();
    let (max_mp, dwarven) = (pvit(&world, MAKER).max_mp, 0);
    world
        .objects
        .get_component_mut::<Vitals>(&MAKER)
        .unwrap()
        .cur_mp = 50.0;
    open_setup_window(&mut world);
    assert_eq!(
        ints_of_opcode(
            &mut maker_rx,
            server_packets::opcodes::RECIPE_SHOP_MANAGE_LIST
        ),
        [dwarven, 50, max_mp, 1, RECIPE_LIST, 1, 0]
    );

    set_workshop_price(&mut world, 1000);
    on_packet(
        &mut world,
        MAKER_CLIENT,
        vec![cop::REQUEST_RECIPE_SHOP_MANAGE_QUIT],
    );
    assert!(!crafting::is_manufacture_owner(&world, MAKER));
    drain(&mut maker_rx);
    open_setup_window(&mut world);
    assert_eq!(
        ints_of_opcode(
            &mut maker_rx,
            server_packets::opcodes::RECIPE_SHOP_MANAGE_LIST
        )[6..],
        [1, RECIPE_LIST, 0, 1000]
    );
}

/// A refused list says why and shows the setup window again.
#[test]
fn a_workshop_list_that_cannot_be_offered_is_refused() {
    use server_packets::sm_ids;
    const KEY_OF_TITAN: i32 = 314;
    let list = |lines: &[(i32, i32)]| {
        let mut values = vec![lines.len() as i32];
        values.extend(lines.iter().flat_map(|&(id, price)| [id, price]));
        craft_packet(cop::REQUEST_RECIPE_SHOP_LIST_SET, &values)
    };
    let known: Vec<(i32, i32)> = (1000..1021).map(|id| (id, 5)).collect();
    let (mut world, mut maker_rx, _customer_rx) = maker_and_customer();
    let book = world.objects.get_component_mut::<RecipeBook>(&MAKER);
    let book = book.unwrap();
    book.dwarven.extend(known.iter().map(|&(id, _)| id));
    book.dwarven.push(KEY_OF_TITAN);

    for (lines, message) in [
        (&[][..], sm_ids::NO_RECIPES_HAVE_BEEN_REGISTERED),
        (&known[..], sm_ids::UP_TO_S1_RECIPES_CAN_BE_REGISTERED),
        (&[(RECIPE_LIST, 0)], sm_ids::THE_RECIPE_IS_INCORRECT),
        (&[(KEY_OF_TITAN, 9)], sm_ids::THE_RECIPE_IS_INCORRECT),
    ] {
        drain(&mut maker_rx);
        on_packet(&mut world, MAKER_CLIENT, list(lines));
        let out = drain(&mut maker_rx);
        assert!(has_sm(&out, message), "{message}");
        assert!(has_opcode(
            &out,
            server_packets::opcodes::RECIPE_SHOP_MANAGE_LIST
        ));
        assert!(!crafting::is_manufacture_owner(&world, MAKER));
    }

    on_packet(&mut world, MAKER_CLIENT, list(&known[..20]));
    assert!(crafting::is_manufacture_owner(&world, MAKER));
}

/// Opening the craft window shows no result, and a refused craft is no failure.
#[test]
fn the_craft_window_shows_no_result_before_the_first_try() {
    let (mut world, mut maker_rx, _customer_rx) = maker_and_customer();
    let status = |rx: &mut UnboundedReceiver<bytes::Bytes>| {
        ints_of_opcode(rx, server_packets::opcodes::RECIPE_ITEM_MAKE_INFO)[4]
    };
    on_packet(
        &mut world,
        MAKER_CLIENT,
        craft_packet(cop::REQUEST_RECIPE_ITEM_MAKE_INFO, &[RECIPE_LIST]),
    );
    assert_eq!(status(&mut maker_rx), -1);

    world
        .objects
        .get_component_mut::<Vitals>(&MAKER)
        .unwrap()
        .cur_mp = 5.0;
    on_packet(
        &mut world,
        MAKER_CLIENT,
        craft_packet(cop::REQUEST_RECIPE_ITEM_MAKE_SELF, &[RECIPE_LIST]),
    );
    assert_eq!(status(&mut maker_rx), -1);

    on_packet(
        &mut world,
        MAKER_CLIENT,
        craft_packet(cop::REQUEST_RECIPE_BOOK_OPEN, &[0]),
    );
    let book = ints_of_opcode(
        &mut maker_rx,
        server_packets::opcodes::RECIPE_BOOK_ITEM_LIST,
    );
    assert_eq!(book, [0, 5, 1, RECIPE_LIST, 1], "the current MP");
}

/// Nothing is used up when the product has no place, the maker cannot take the adena,
/// or one of the two is dead, casting or fighting.
#[test]
fn an_order_that_cannot_be_carried_out_costs_nothing() {
    use crate::model::components::commerce::ManufactureStore;
    use server_packets::sm_ids;
    type Obstacle = fn(&mut World);
    let obstacles: [(Obstacle, Option<i16>); 6] = [
        (
            |world| {
                let mut heavy = weapon_template(PRODUCT, "Broadsword");
                heavy.weight = 100_000_000;
                world.data.item_data.insert_for_test(heavy);
            },
            Some(sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT),
        ),
        (
            |world| {
                for object_id in 9200..9400 {
                    give_item(world, CUSTOMER, object_id, RARE_PRODUCT, 1);
                }
            },
            Some(sm_ids::YOUR_INVENTORY_IS_FULL),
        ),
        (
            |world| {
                let almost_full = world.cfg.character.max_adena - 999;
                give_item(world, MAKER, 9002, 57, almost_full);
            },
            Some(sm_ids::YOU_FAILED_AT_MIXING_THE_ITEM),
        ),
        (
            |world| {
                let vitals = world.objects.get_component_mut::<Vitals>(&CUSTOMER);
                vitals.unwrap().dead = true;
            },
            None,
        ),
        (
            |world| {
                let vitals = world.objects.get_component_mut::<Vitals>(&MAKER);
                vitals.unwrap().dead = true;
            },
            None,
        ),
        (
            |world| enter_attack_stance(world, MAKER),
            Some(sm_ids::WHILE_YOU_ARE_ENGAGED_IN_COMBAT_YOU_CANNOT_OPERATE_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP),
        ),
    ];
    for (index, (put_obstacle, message)) in obstacles.into_iter().enumerate() {
        let (mut world, _maker_rx, mut customer_rx) = maker_and_customer();
        set_workshop_price(&mut world, 1000);
        put_obstacle(&mut world);
        drain(&mut customer_rx);
        order_at_the_workshop(&mut world);
        assert_eq!(adena_of(&world, CUSTOMER), 5000, "obstacle {index}");
        assert_eq!(count_of_item(&world, CUSTOMER, MATERIAL), 10);
        assert_eq!(count_of_item(&world, CUSTOMER, PRODUCT), 0);
        if let Some(message) = message {
            assert!(
                has_sm(&drain(&mut customer_rx), message),
                "obstacle {index}"
            );
        }
        let store = world.objects.get_component::<ManufactureStore>(&MAKER);
        assert_eq!(store.unwrap().items, [(RECIPE_LIST, 1000)]);
    }
}

/// A closed workshop answers, both to a look at a recipe and to an order.
#[test]
fn a_closed_workshop_says_that_it_is_closed() {
    let (mut world, _maker_rx, mut customer_rx) = maker_and_customer();
    for packet in [
        craft_packet(cop::REQUEST_RECIPE_SHOP_MAKE_INFO, &[MAKER, RECIPE_LIST]),
        shop_make_item_packet(RECIPE_LIST, 1000),
    ] {
        drain(&mut customer_rx);
        on_packet(&mut world, CUSTOMER_CLIENT, packet);
        assert!(has_sm(
            &drain(&mut customer_rx),
            server_packets::sm_ids::PRIVATE_STORE_ALREADY_CLOSED
        ));
    }
}

/// The recipe book cannot change while the workshop is open. A deleted recipe takes its
/// shortcut with it.
#[test]
fn the_recipe_book_is_locked_while_the_workshop_is_open() {
    use crate::model::components::player::Shortcuts;
    use server_packets::sm_ids;
    const LOCKED: i16 = sm_ids::YOU_MAY_NOT_ALTER_YOUR_RECIPE_BOOK_WHILE_ENGAGED_IN_MANUFACTURING;
    const RECIPE_SHORTCUT: i32 = 5;
    let (mut world, mut maker_rx, _customer_rx) = maker_and_customer();
    let knows = |world: &World| {
        let book = world.objects.get_component::<RecipeBook>(&MAKER);
        book.unwrap().contains(RECIPE_LIST)
    };
    let mut register = vec![cop::REQUEST_SHORT_CUT_REG];
    register.extend(shortcut_reg_body(RECIPE_SHORTCUT, 3, RECIPE_LIST, 0));
    on_packet(&mut world, MAKER_CLIENT, register);
    let shortcuts = |world: &World| {
        let shortcuts = world.objects.get_component::<Shortcuts>(&MAKER);
        shortcuts.unwrap().0.len()
    };
    assert_eq!(shortcuts(&world), 1);

    let delete = || craft_packet(cop::REQUEST_RECIPE_BOOK_DESTROY, &[RECIPE_LIST]);
    set_workshop_price(&mut world, 1000);
    drain(&mut maker_rx);
    on_packet(&mut world, MAKER_CLIENT, delete());
    assert!(has_sm(&drain(&mut maker_rx), LOCKED));
    assert!(knows(&world));

    crafting::handle_manage_quit(&mut world, MAKER_CLIENT);
    let ticks_between_two_transactions = 11;
    advance_ticks(&mut world, ticks_between_two_transactions);
    on_packet(&mut world, MAKER_CLIENT, delete());
    assert!(has_sm(&drain(&mut maker_rx), sm_ids::S1_HAS_BEEN_DELETED));
    assert!(!knows(&world));
    assert_eq!(shortcuts(&world), 0);
}

#[test]
fn no_recipe_is_learned_while_the_workshop_is_open() {
    let (mut world, mut maker_rx, _customer_rx) = maker_and_customer();
    let book = world.objects.get_component_mut::<RecipeBook>(&MAKER);
    book.unwrap().dwarven.push(RECIPE_LIST_FAIL);
    on_packet(
        &mut world,
        MAKER_CLIENT,
        craft_packet(
            cop::REQUEST_RECIPE_SHOP_LIST_SET,
            &[1, RECIPE_LIST_FAIL, 1000],
        ),
    );
    let book = world.objects.get_component_mut::<RecipeBook>(&MAKER);
    book.unwrap().dwarven.retain(|&id| id != RECIPE_LIST);
    give_item(&mut world, MAKER, 9003, RECIPE_ITEM, 1);
    drain(&mut maker_rx);

    crafting::learn_recipe(&mut world, MAKER_CLIENT, MAKER, 9003);

    assert!(has_sm(
        &drain(&mut maker_rx),
        server_packets::sm_ids::YOU_MAY_NOT_ALTER_YOUR_RECIPE_BOOK_WHILE_ENGAGED_IN_MANUFACTURING
    ));
    assert_eq!(count_of_item(&world, MAKER, RECIPE_ITEM), 1);
}

#[test]
fn a_player_with_a_pvp_flag_cannot_open_a_workshop() {
    let (mut world, mut maker_rx, _customer_rx) = maker_and_customer();
    crate::game_loop::combat::pvp::update_pvp_flag(&mut world, MAKER, 1);
    drain(&mut maker_rx);
    open_setup_window(&mut world);
    let out = drain(&mut maker_rx);
    assert!(!has_opcode(
        &out,
        server_packets::opcodes::RECIPE_SHOP_MANAGE_LIST
    ));
    set_workshop_price(&mut world, 1000);
    assert!(!crafting::is_manufacture_owner(&world, MAKER));
}
