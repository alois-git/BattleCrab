//! Death item drops (G20): the karma penalty for dying as a PK, and the
//! gentler drop a monster kill can cause.

use super::*;

use crate::config::rates::DeathDropRates;
use crate::data::item_data::template::ItemTemplate;
use crate::game_loop::character::inventory::get_inventory_items_oids;
use crate::model::Player;
use crate::model::inventory::Inventory;

const VICTIM: i32 = 2001;
const KILLER: i32 = 2002;
const VICTIM_CID: u32 = 1;
const KILLER_CID: u32 = 2;
const LOOT_ITEM: i32 = 8400;

/// Every item that may fall does: the rolls are all 0.
fn drop_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = cast_test_world();
    world.cfg.rates.karma_pk_limit = 5;
    world.cfg.rates.monster_kill_death_drops = DeathDropRates {
        max_items: 3,
        any_item_percent: 5,
        carried_item_percent: 70,
        worn_item_percent: 25,
        worn_weapon_percent: 5,
    };
    world.force_rolls([0; 64]);
    (world, db, l)
}

fn give(world: &mut World, oid: i32, item_id: i32, count: i64, obj_id: i32) {
    let World { objects, data, .. } = world;
    objects
        .get_component_mut::<Inventory>(&oid)
        .unwrap()
        .add_item(&data.item_data, obj_id, item_id, count);
}

/// A PK with `pk_kills` past the limit, holding `n` distinct loot stacks.
fn pk_victim(world: &mut World, stacks: i32) {
    {
        let p = world.objects.get_component_mut::<Player>(&VICTIM).unwrap();
        p.karma = 1000;
        p.pk_kills = 10;
    }
    for i in 0..stacks {
        give(world, VICTIM, LOOT_ITEM + i, 1, 0x6000_0000 + i);
    }
}

fn inventory_len(world: &World, oid: i32) -> usize {
    world
        .objects
        .get_component::<Inventory>(&oid)
        .map(|i| i.items().len())
        .unwrap_or(0)
}

fn ground_item_count(world: &World) -> usize {
    world.ground_item_regions.values().map(|v| v.len()).sum()
}

fn register_loot(world: &mut World, stacks: i32) {
    for i in 0..stacks {
        let mut t = crate::data::item_data::template::ItemTemplate {
            item_id: LOOT_ITEM + i,
            name: format!("Loot {i}"),
            ..items_tests_template()
        };
        t.type2 = 5; // not a weapon, not a quest item
        world.data.item_data.insert_for_test(t);
    }
}

/// Minimal etc-item template shared by the fixtures.
fn items_tests_template() -> crate::data::item_data::template::ItemTemplate {
    crate::data::item_data::template::ItemTemplate {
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
        item_id: 0,
        name: String::new(),
        kind: crate::data::item_data::kinds::ItemKind::Etc,
        crystal_type: crate::data::item_data::kinds::CrystalType::None,
        crystal_count: 0,
        attack_radius: 40,
        attack_angle: 0,
        mp_consume: 0,
        reduced_mp_consume: 0,
        reduced_mp_consume_chance: 0,
        reuse_delay: 0,
        body_part: 0,
        weight: 0,
        is_stackable: true,
        is_infinite: false,
        type1: 0,
        type2: 5,
        is_quest_item: false,
        is_sellable: true,
        is_freightable: false,
        price: 0,
        handler: crate::data::item_data::kinds::ItemHandler::None,
        capsuled_items: Vec::new(),
        extractable_count_min: 0,
        extractable_count_max: 0,
        item_skills: Vec::new(),
        etc_item_type: crate::data::item_data::kinds::EtcItemType::Other,
        enchant_enabled: false,
        is_magic_weapon: false,
    }
}

fn kill_by_player(world: &mut World) {
    crate::game_loop::death::player_do_die(world, VICTIM, KILLER);
}

// ---------------------------------------------------------------------------

/// A repeat **PK** killed by another player scatters their inventory.
#[test]
fn pk_killed_by_player_drops_items() {
    let (mut world, _db, _l) = drop_world();
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
    let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);
    register_loot(&mut world, 2);
    pk_victim(&mut world, 2);
    assert_eq!(inventory_len(&world, VICTIM), 2);

    kill_by_player(&mut world);

    assert_eq!(
        inventory_len(&world, VICTIM),
        0,
        "the PK dropped their loot"
    );
    assert_eq!(ground_item_count(&world), 2, "and it is on the ground");
}

/// A **clean** player killed by a player drops nothing — this is a karma
/// penalty, not general looting.
#[test]
fn clean_player_killed_by_player_drops_nothing() {
    let (mut world, _db, _l) = drop_world();
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
    let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);
    register_loot(&mut world, 2);
    give(&mut world, VICTIM, LOOT_ITEM, 1, 0x6000_0000);

    kill_by_player(&mut world);

    assert_eq!(
        inventory_len(&world, VICTIM),
        1,
        "a clean victim keeps everything"
    );
    assert_eq!(ground_item_count(&world), 0);
}

/// A PK below `MinimumPKRequiredToDrop` is still spared.
#[test]
fn pk_below_the_limit_drops_nothing() {
    let (mut world, _db, _l) = drop_world();
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
    let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);
    register_loot(&mut world, 1);
    pk_victim(&mut world, 1);
    world
        .objects
        .get_component_mut::<Player>(&VICTIM)
        .unwrap()
        .pk_kills = 4; // < 5

    kill_by_player(&mut world);

    assert_eq!(
        inventory_len(&world, VICTIM),
        1,
        "not enough PKs to be punished"
    );
}

/// What a monster kill costs is a setting, and by default it costs nothing.
#[test]
fn a_monster_kill_costs_items_only_when_configured() {
    for (is_configured, level, falls) in [(true, 5, 1), (true, 4, 0), (false, 5, 0)] {
        let (mut world, _db, _l) = drop_world();
        if !is_configured {
            world.cfg.rates.monster_kill_death_drops =
                crate::config::rates::RatesConfig::default().monster_kill_death_drops;
        }
        let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
        world.objects.get_component_mut::<Player>(&VICTIM).unwrap().level = level;
        add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
        register_loot(&mut world, 2);
        give(&mut world, VICTIM, LOOT_ITEM, 1, 0x6000_0000);

        crate::game_loop::death::player_do_die(&mut world, VICTIM, NPC_OID);

        assert_eq!(ground_item_count(&world), falls, "{is_configured} {level}");
    }
}

/// A red player with enough PKs uses his own chances whoever killed him, a guard
/// or a monster included, and the amount of karma does not matter.
#[test]
fn a_red_player_loses_items_at_a_monster_kill_too() {
    for karma in [1, 100_000] {
        let (mut world, _db, _l) = drop_world();
        world.cfg.rates.monster_kill_death_drops.any_item_percent = 0;
        world.clear_forced_rolls();
        // 39 of 40 % that anything falls, then 49 of 50 % and 50 of 50 %.
        world.force_rolls([39, 49, 50]);
        let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
        add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
        register_loot(&mut world, 2);
        pk_victim(&mut world, 2);
        world.objects.get_component_mut::<Player>(&VICTIM).unwrap().karma = karma;

        crate::game_loop::death::player_do_die(&mut world, VICTIM, NPC_OID);

        assert_eq!(ground_item_count(&world), 1, "karma {karma}");
    }
}

#[test]
fn nothing_falls_when_the_first_roll_fails() {
    let (mut world, _db, _l) = drop_world();
    world.clear_forced_rolls();
    world.force_rolls([40, 0, 0]);
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
    let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);
    register_loot(&mut world, 2);
    pk_victim(&mut world, 2);

    kill_by_player(&mut world);

    assert_eq!(ground_item_count(&world), 0);
}

#[test]
fn a_lucky_newbie_loses_nothing_to_a_monster() {
    let (mut world, _db, _l) = drop_world();
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&VICTIM)
        .unwrap()
        .level = 9;
    let book = world.objects.get_component_mut::<SkillBook>(&VICTIM).unwrap();
    book.0.insert(194, 1);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
    register_loot(&mut world, 1);
    give(&mut world, VICTIM, LOOT_ITEM, 1, 0x6000_0000);

    crate::game_loop::death::player_do_die(&mut world, VICTIM, NPC_OID);

    assert_eq!(ground_item_count(&world), 0);
}

#[test]
fn at_most_ten_items_fall() {
    let (mut world, _db, _l) = drop_world();
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
    let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);
    register_loot(&mut world, 13);
    pk_victim(&mut world, 13);

    kill_by_player(&mut world);

    assert_eq!(ground_item_count(&world), 10);
    assert_eq!(inventory_len(&world, VICTIM), 3, "the rest is kept");
}

/// Adena and quest items never drop, however deep the karma.
#[test]
fn adena_and_quest_items_never_drop() {
    let (mut world, _db, _l) = drop_world();
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
    let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);

    // Adena plus a quest item.
    let mut adena = items_tests_template();
    adena.item_id = crate::data::item_data::ADENA_ID;
    adena.name = "Adena".into();
    world.data.item_data.insert_for_test(adena);
    let mut quest = items_tests_template();
    quest.item_id = LOOT_ITEM;
    quest.name = "Quest Item".into();
    quest.is_quest_item = true;
    world.data.item_data.insert_for_test(quest);

    {
        let p = world.objects.get_component_mut::<Player>(&VICTIM).unwrap();
        p.karma = 1000;
        p.pk_kills = 10;
    }
    give(
        &mut world,
        VICTIM,
        crate::data::item_data::ADENA_ID,
        5000,
        0x6100_0000,
    );
    give(&mut world, VICTIM, LOOT_ITEM, 1, 0x6100_0001);

    kill_by_player(&mut world);

    assert_eq!(
        ground_item_count(&world),
        0,
        "neither adena nor quest items fall"
    );
    assert_eq!(inventory_len(&world, VICTIM), 2);
}

/// Items the datapack marks `is_dropable="false"` — the bound reward boxes such
/// as *Mage Class Equipment Set (10-day)* (15195) — survive a PK death, and so
/// do time-limited items. Java filters both in `Player.onDieDropItem`.
#[test]
fn bound_and_time_limited_items_never_drop() {
    let (mut world, _db, _l) = drop_world();
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
    let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);

    // A bound reward box: untradable / undroppable / unsellable, a time-limited
    // item, and a plain droppable item as the control.
    let mut bound = items_tests_template();
    bound.item_id = LOOT_ITEM;
    bound.name = "Mage Class Equipment Set".into();
    bound.trade_flags.dropable = false;
    bound.trade_flags.tradable = false;
    bound.is_sellable = false;
    world.data.item_data.insert_for_test(bound);
    let mut limited = items_tests_template();
    limited.item_id = LOOT_ITEM + 1;
    limited.name = "Time Limited".into();
    limited.time = 14400;
    world.data.item_data.insert_for_test(limited);
    let mut plain = items_tests_template();
    plain.item_id = LOOT_ITEM + 2;
    plain.name = "Plain Loot".into();
    world.data.item_data.insert_for_test(plain);

    pk_victim(&mut world, 0);
    give(&mut world, VICTIM, LOOT_ITEM, 1, 0x6200_0000);
    give(&mut world, VICTIM, LOOT_ITEM + 1, 1, 0x6200_0001);
    give(&mut world, VICTIM, LOOT_ITEM + 2, 1, 0x6200_0002);

    kill_by_player(&mut world);

    assert_eq!(
        ground_item_count(&world),
        1,
        "only the ordinary item reaches the ground"
    );
    let kept: Vec<i32> = world
        .objects
        .get_component::<Inventory>(&VICTIM)
        .unwrap()
        .items()
        .iter()
        .map(|it| it.item_id)
        .collect();
    assert_eq!(kept.len(), 2, "the bound box and the timed item are kept");
    assert!(kept.contains(&LOOT_ITEM), "the bound box stayed");
    assert!(kept.contains(&(LOOT_ITEM + 1)), "the timed item stayed");
}

/// In an arena a red player loses items to a monster but not to a player.
#[test]
fn a_kill_by_a_player_in_an_arena_costs_nothing() {
    for (killer, falls) in [(KILLER, 0), (NPC_OID, 1)] {
        let (mut world, _db, _l) = drop_world();
        let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
        let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);
        add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
        register_loot(&mut world, 1);
        pk_victim(&mut world, 1);
        world
            .objects
            .get_component_mut::<model::components::space::ZoneFlags>(&VICTIM)
            .unwrap()
            .mask = crate::data::zone_data::ZoneKind::Pvp.bit();

        crate::game_loop::death::player_do_die(&mut world, VICTIM, killer);

        assert_eq!(ground_item_count(&world), falls, "killer {killer}");
    }
}

/// **A shadow item never drops on death.** Java's filter is `isShadowItem() ||
/// isTimeLimitedItem() || !isDropable() || ADENA || TYPE2_QUEST`, and this port
/// implemented every leg *except* the first — so a Shadow weapon scattered on a
/// karma death where retail keeps it. 295 shadow items are reachable on this
/// chronicle.
///
/// The half that makes this more than a one-line filter: `isShadowItem()` is
/// `_mana >= 0` on the **item instance**, not a template property. Two copies
/// of the same item id can differ, which is why the test gives the victim two
/// stacks of one id and expects exactly the un-manaed one to fall.
#[test]
fn a_shadow_item_is_never_dropped_on_death() {
    let (mut world, _db, _l) = drop_world();
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
    let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);
    pk_victim(&mut world, 0);
    // A **non-stackable** template, like every real shadow item (they are
    // weapons and armour): two `give`s must yield two instances, not one
    // stack of two, or the instance-vs-template distinction this test exists
    // to prove cannot be set up at all.
    {
        let mut t = crate::data::item_data::template::ItemTemplate {
            item_id: LOOT_ITEM,
            name: "Shadow Weapon".into(),
            ..items_tests_template()
        };
        t.type2 = 5;
        t.is_stackable = false;
        world.data.item_data.insert_for_test(t);
    }

    // Two instances of the *same* template: one ordinary, one shadow.
    let plain_oid = 0x6100_0000;
    let shadow_oid = 0x6100_0001;
    give(&mut world, VICTIM, LOOT_ITEM, 1, plain_oid);
    give(&mut world, VICTIM, LOOT_ITEM, 1, shadow_oid);
    // `Item._mana >= 0` is what makes an instance shadow.
    world
        .objects
        .get_component_mut::<Inventory>(&VICTIM)
        .unwrap()
        .set_mana_left(shadow_oid, 20);
    // Drop everything that is eligible.
    world.clear_forced_rolls();
    world.force_rolls([0; 32]);

    kill_by_player(&mut world);

    let still_held: Vec<i32> = get_inventory_items_oids(&world, VICTIM);
    assert!(
        still_held.contains(&shadow_oid),
        "the shadow instance is kept, like retail: {still_held:x?}"
    );
    assert!(
        !still_held.contains(&plain_oid),
        "while the ordinary copy of the same item id drops: {still_held:x?}"
    );
}

/// **The instance picked to drop is the one that drops.** The victim holds two
/// copies of one item id: a +0 shadow copy (never dropped) listed first, and a
/// +10 copy that is picked. Taking the drop by item id used to delete the +0
/// copy and put a +10 on the ground while the victim kept their +10.
#[test]
fn a_pk_drop_removes_the_dropped_instance_itself() {
    let (mut world, _db, _l) = drop_world();
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
    let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);
    pk_victim(&mut world, 0);
    {
        let mut t = crate::data::item_data::template::ItemTemplate {
            item_id: LOOT_ITEM,
            name: "Sword".into(),
            ..items_tests_template()
        };
        t.is_stackable = false;
        world.data.item_data.insert_for_test(t);
    }
    let shadow_oid = 0x6100_0000;
    let enchanted_oid = 0x6100_0001;
    give(&mut world, VICTIM, LOOT_ITEM, 1, shadow_oid);
    give(&mut world, VICTIM, LOOT_ITEM, 1, enchanted_oid);
    {
        let inv = world
            .objects
            .get_component_mut::<Inventory>(&VICTIM)
            .unwrap();
        inv.set_mana_left(shadow_oid, 20);
        inv.set_enchant_level(enchanted_oid, 10);
    }
    world.clear_forced_rolls();
    world.force_rolls([0; 32]);

    kill_by_player(&mut world);

    assert_eq!(
        get_inventory_items_oids(&world, VICTIM),
        vec![shadow_oid],
        "the +10 left the bag, the shadow copy stayed"
    );
    let mut on_ground: Vec<(i32, i32)> = Vec::new();
    world
        .objects
        .for_each_mut::<&crate::model::components::commerce::GroundItem>(|g| {
            on_ground.push((g.item_id, g.enchant));
        });
    assert_eq!(on_ground, vec![(LOOT_ITEM, 10)], "and lies on the ground");
}

/// `PVP.ini`'s two lists: 30 item ids a dying PK never scatters (adena, the
/// hero weapons and circlet, the newbie gear), and 12 pet ids. Without them a
/// PK's corpse handed a hero weapon to whoever killed them.
#[test]
fn the_non_droppable_lists_survive_a_pk_death() {
    /// One PK death with the two lists either populated or empty; returns
    /// `(items kept, items on the ground)`.
    fn kill_with_lists(listed: bool) -> (usize, usize) {
        // Two listed ids — one from each list — and one ordinary item beside
        // them.
        const HERO_WEAPON: i32 = 6611; // `ListOfNonDroppableItems`
        const WOLF_COLLAR: i32 = 2375; // `ListOfPetItems`

        let (mut world, _db, _l) = drop_world();
        let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
        let _k = ingame_caster(&mut world, KILLER_CID, KILLER, 50, 0);
        for id in [HERO_WEAPON, WOLF_COLLAR] {
            world.data.item_data.insert_for_test(ItemTemplate {
                item_id: id,
                name: format!("Listed {id}"),
                ..items_tests_template()
            });
        }
        if listed {
            world.cfg.rates.karma_nondroppable_items = vec![HERO_WEAPON];
            world.cfg.rates.karma_nondroppable_pet_items = vec![WOLF_COLLAR];
        }
        register_loot(&mut world, 1);
        pk_victim(&mut world, 1);
        give(&mut world, VICTIM, HERO_WEAPON, 1, 0x6100_0000);
        give(&mut world, VICTIM, WOLF_COLLAR, 1, 0x6100_0001);
        assert_eq!(inventory_len(&world, VICTIM), 3);

        kill_by_player(&mut world);
        (inventory_len(&world, VICTIM), ground_item_count(&world))
    }

    assert_eq!(
        kill_with_lists(true),
        (2, 1),
        "the two listed items stay; only the ordinary loot falls"
    );
    // Emptying the lists is what an operator editing `PVP.ini` does, and it
    // has to reach the filter.
    assert_eq!(kill_with_lists(false), (0, 3), "unlisted, everything drops");
}

/// What a red player wears is safer than what is in the bag: 40 % for armor and
/// 10 % for the weapon, once the first roll let something fall.
#[test]
fn worn_armor_and_weapons_have_their_own_chances() {
    let falls = |type2: i32, roll: i32| {
        let (mut world, _db, _l) = drop_world();
        let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 0, 0);
        add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
        let sword = ItemTemplate {
            item_id: LOOT_ITEM,
            kind: crate::data::item_data::kinds::ItemKind::Weapon,
            body_part: crate::data::item_data::SLOT_R_HAND,
            type2,
            is_stackable: false,
            ..items_tests_template()
        };
        world.data.item_data.insert_for_test(sword);
        pk_victim(&mut world, 0);
        give(&mut world, VICTIM, LOOT_ITEM, 1, 0x6100_0000);
        {
            let World { objects, data, .. } = &mut world;
            let bag = objects.get_component_mut::<Inventory>(&VICTIM).unwrap();
            bag.equip_item(&data.item_data, 0x6100_0000);
            assert!(bag.paperdoll_slot_of(0x6100_0000).is_some());
        }
        world.clear_forced_rolls();
        world.force_rolls([0, roll]);
        crate::game_loop::death::player_do_die(&mut world, VICTIM, NPC_OID);
        ground_item_count(&world) == 1
    };
    use crate::data::item_data::TYPE2_WEAPON;
    const TYPE2_ARMOR: i32 = 1;
    assert!(falls(TYPE2_WEAPON, 9) && !falls(TYPE2_WEAPON, 10));
    assert!(falls(TYPE2_ARMOR, 39) && !falls(TYPE2_ARMOR, 40));
}
