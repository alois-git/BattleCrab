//! Tests of the pet quests (419 to 422).

use super::ct0_q222_q263::{
    event_page, give, kill_with, quest_rows, set_level, set_race, setup, talk_page,
};
use super::*;
use crate::model::components::summons::PlayerPets;
use crate::model::inventory::Inventory;

fn set_quest_var(world: &mut World, quest: &str, key: &str, value: &str) {
    world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap()
        .0
        .get_mut(quest)
        .unwrap()
        .vars
        .insert(key.into(), value.into());
}

fn quest_var(world: &World, quest: &str, key: &str) -> Option<String> {
    quest_of(world, PLAYER, quest).and_then(|q| q.vars.get(key).cloned())
}

/// The object id of the player's first `item_id`, enchanted to `enchant`.
fn give_enchanted(world: &mut World, item_id: i32, enchant: i32) -> i32 {
    give(world, item_id, 1);
    let inv = world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap();
    let oid = inv.first_of_item(item_id).unwrap().object_id;
    inv.set_enchant_level(oid, enchant);
    oid
}

// Q419 Get a Pet

const Q419: &str = "Q00419_GetAPet";
const WOLF_COLLAR: i32 = 2375;
const ANIMAL_LOVER_LIST: i32 = 3417;

fn q419_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(3417..=3427);
    items.push((WOLF_COLLAR, "Wolf Collar", false));
    items
}

#[test]
fn q00419_martin_gives_the_race_list() {
    let (mut w, mut rx, n) = setup(14, &q419_items(), &[30731]);
    talk_page!(w, rx, n[0], Q419, "30731-01.htm");
    assert_eq!(event(&mut w, &mut rx, Q419, "task"), None, "under level 15");
    set_level(&mut w, 15);
    set_race(&mut w, 3);
    talk_page!(w, rx, n[0], Q419, "30731-02.htm");
    event_page!(w, rx, n[0], Q419, "task", "30731-07.htm");
    assert_eq!(item_count(&w, PLAYER, 3421), 1, "the orc list");
}

#[test]
fn q00419_proofs_members_and_quiz() {
    let (mut w, mut rx, n) = setup(20, &q419_items(), &[30731, 30256, 30072, 30091]);
    let (martin, bella, metty, ellie) = (n[0], n[1], n[2], n[3]);
    talk_page!(w, rx, martin, Q419, "30731-02.htm");
    event_page!(w, rx, martin, Q419, "task", "30731-04.htm");
    talk_page!(w, rx, martin, Q419, "30731-09.htm");
    kill_with(&mut w, 20103, &[600_000]);
    assert_eq!(item_count(&w, PLAYER, 3423), 0, "60% chance missed");
    kill_with(&mut w, 20103, &[599_999]);
    assert_eq!(item_count(&w, PLAYER, 3423), 1);
    kill_with(&mut w, 20460, &[0]);
    assert_eq!(item_count(&w, PLAYER, 3424), 0, "another race's list");
    talk_page!(w, rx, martin, Q419, "30731-10.htm");
    give(&mut w, 3423, 49);
    talk_page!(w, rx, martin, Q419, "30731-11.htm");
    event_page!(w, rx, martin, Q419, "30731-12.htm", "30731-12.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 3418), item_count(&w, PLAYER, 3423)),
        (0, 0)
    );
    assert_eq!(item_count(&w, PLAYER, ANIMAL_LOVER_LIST), 1);
    talk_page!(w, rx, martin, Q419, "30731-16.htm");
    talk_page!(w, rx, bella, Q419, "30256-01.htm");
    talk_page!(w, rx, metty, Q419, "30072-01.htm");
    assert_eq!(
        event(&mut w, &mut rx, Q419, "test"),
        None,
        "Ellie not met yet"
    );
    talk_page!(w, rx, ellie, Q419, "30091-01.htm");
    assert_eq!(quest_var(&w, Q419, "progress").as_deref(), Some("7"));
    talk_page!(w, rx, martin, Q419, "30731-13.htm");

    // A wrong answer resets the members.
    w.force_rolls([0]);
    event_page!(w, rx, martin, Q419, "test", "30731-20.htm");
    event_page!(w, rx, martin, Q419, "wrong", "30731-14.htm");
    assert_eq!(quest_var(&w, Q419, "progress"), None);
    for npc in [bella, metty, ellie] {
        talk(&mut w, &mut rx, npc, Q419);
    }
    // Question 20 is drawn, then swapped with the last (33), which comes next.
    w.force_rolls([0, 0]);
    event_page!(w, rx, martin, Q419, "test", "30731-20.htm");
    event_page!(w, rx, martin, Q419, "right", "30731-33.htm");
    for _ in 0..8 {
        w.force_rolls([0]);
        event(&mut w, &mut rx, Q419, "right");
    }
    event_page!(w, rx, martin, Q419, "right", "30731-15.htm");
    assert_eq!(item_count(&w, PLAYER, WOLF_COLLAR), 1);
    assert_eq!(item_count(&w, PLAYER, ANIMAL_LOVER_LIST), 0);
    assert!(quest_of(&w, PLAYER, Q419).is_none(), "repeatable");
}

// Q420 Little Wing

const Q420: &str = "Q00420_LittleWing";
const DRAGONFLUTE_OF_WIND: i32 = 3500;
const DRAGONFLUTE_OF_TWILIGHT: i32 = 3502;

fn q420_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([
        3816, 3817, 3818, 3819, 3820, 3821, 3822, 3823, 3824, 3825, 3826, 3827, 3828, 3829, 3830,
        3831,
    ]);
    for id in [
        3499, 1870, 1871, 1873, 1875, 2130, 2131, 3500, 3501, 3502, 3912, 4038,
    ] {
        items.push((id, "Item", false));
    }
    items
}

/// The plain fairy stone and Exarion's eggs, up to a Dragonflute.
#[test]
fn q00420_plain_stone_to_a_dragonflute() {
    let (mut w, mut rx, n) = setup(
        35,
        &q420_items(),
        &[30829, 30610, 30608, 30711, 30747, 30748],
    );
    let (cooper, cronos, maria, byron, mimyu, exarion) = (n[0], n[1], n[2], n[3], n[4], n[5]);
    talk_page!(w, rx, cooper, Q420, "30829-01.htm");
    event_page!(w, rx, cooper, Q420, "30829-02.htm", "30829-02.htm");
    talk_page!(w, rx, cronos, Q420, "30610-01.htm");
    event_page!(w, rx, cronos, Q420, "30610-05.htm", "30610-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q420), Some(2));
    talk_page!(w, rx, maria, Q420, "30608-01.htm");
    kill_with(&mut w, 20231, &[2]);
    kill_with(&mut w, 20231, &[3]);
    assert_eq!(item_count(&w, PLAYER, 3820), 1, "30% toad lord skin");
    give(&mut w, 3820, 9);
    for (id, count) in [(1870, 10), (1871, 10), (2130, 1), (1873, 3)] {
        give(&mut w, id, count);
    }
    talk_page!(w, rx, maria, Q420, "30608-02.htm");
    event_page!(w, rx, maria, Q420, "30608-03.htm", "30608-03.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 3816), item_count(&w, PLAYER, 3820)),
        (1, 0)
    );
    talk_page!(w, rx, cronos, Q420, "30610-08.htm");
    talk_page!(w, rx, byron, Q420, "30711-01.htm");
    event_page!(w, rx, byron, Q420, "30711-03.htm", "30711-03.htm");
    talk_page!(w, rx, mimyu, Q420, "30747-01.htm");
    event_page!(w, rx, mimyu, Q420, "30747-02.htm", "30747-02.htm");
    event_page!(w, rx, mimyu, Q420, "30747-07.htm", "30747-07.htm");
    talk_page!(w, rx, exarion, Q420, "30748-01.htm");
    event_page!(w, rx, exarion, Q420, "30748-02.htm", "30748-02.htm");
    kill_with(&mut w, 20580, &[4]);
    assert_eq!(item_count(&w, PLAYER, 3823), 1);
    kill_with(&mut w, 20580, &[5]);
    assert_eq!(item_count(&w, PLAYER, 3823), 1, "the drake cries instead");
    talk_page!(w, rx, exarion, Q420, "30748-03.htm");
    give(&mut w, 3823, 19);
    talk_page!(w, rx, exarion, Q420, "30748-04.htm");
    assert_eq!(
        item_count(&w, PLAYER, 3823),
        1,
        "19 eggs taken, one to hatch"
    );
    talk_page!(w, rx, mimyu, Q420, "30747-11.htm");
    w.force_rolls([49]);
    event_page!(w, rx, mimyu, Q420, "30747-12.htm", "30747-15.htm");
    assert_eq!(
        item_count(&w, PLAYER, DRAGONFLUTE_OF_WIND),
        1,
        "Exarion's egg, no dust: under 50 is Wind"
    );
    assert!(quest_of(&w, PLAYER, Q420).is_none());
}

/// Dragon Valley breaks the deluxe stone: Cronos hands out a new list.
#[test]
fn q00420_a_new_stone_for_the_broken_one() {
    for (cond, link, list) in [(2, "30610-12.htm", 3818), (4, "30610-13.htm", 3819)] {
        let (mut w, mut rx, n) = setup(35, &q420_items(), &[30610]);
        seed_started(&mut w, PLAYER, Q420, cond);
        give(&mut w, 3817, 1);
        kill_with(&mut w, 20589, &[29]);
        assert_eq!(item_count(&w, PLAYER, 3817), 0, "broken");
        talk_page!(w, rx, n[0], Q420, "30610-10.htm");
        event_page!(w, rx, n[0], Q420, link, link);
        assert_eq!(
            (quest_cond(&w, PLAYER, Q420), item_count(&w, PLAYER, list)),
            (Some(2), 1)
        );
        talk_page!(w, rx, n[0], Q420, "30610-07.htm");
    }
}

/// Mimyu only offers these links at condition 7.
#[test]
fn q00420_the_hatching_links_need_cond_7() {
    let (mut w, mut rx, n) = setup(35, &q420_items(), &[30829]);
    talk_page!(w, rx, n[0], Q420, "30829-01.htm");
    for link in ["30747-12.htm", "30747-13.htm", "30747-14.htm"] {
        w.force_rolls([0]);
        assert_eq!(event(&mut w, &mut rx, Q420, link), None, "{link}");
    }
    assert_eq!(item_count(&w, PLAYER, DRAGONFLUTE_OF_TWILIGHT), 0);
}

#[test]
fn q00420_mimyu_hides_from_strangers() {
    let (mut w, mut rx, n) = setup(35, &q420_items(), &[30747]);
    assert_eq!(talk(&mut w, &mut rx, n[0], Q420), None);
    let p = w.objects.get_component::<Position>(&n[0]).unwrap();
    assert!(
        [(109816, 40854), (108940, 41615), (110395, 41625)].contains(&(p.x, p.y)),
        "one of her hiding places"
    );
}

// Q421 Little Wing's Big Adventure

const Q421: &str = "Q00421_LittleWingsBigAdventure";
const FAIRY_LEAF: i32 = 4325;
const WIND_HATCHLING: i32 = 12311;
const WIND_STRIDER: i32 = 12526;
const STRIDER_BUGLE_OF_WIND: i32 = 4422;

/// The Wind hatchling and its strider, with a level-55 row each.
fn add_wind_pets(world: &mut World) {
    for (npc_id, item_id, max_hp) in [
        (WIND_HATCHLING, DRAGONFLUTE_OF_WIND, 900.0),
        (WIND_STRIDER, STRIDER_BUGLE_OF_WIND, 2000.0),
    ] {
        let mut t = crate::data::npc_data::default_template(npc_id);
        t.type_name = "Pet".into();
        t.level = 55;
        t.base_hp_max = max_hp;
        t.base_mp_max = 300.0;
        t.collision_radius = 10.0;
        world.data.npc_data.insert_for_test(t);
        world
            .data
            .pet_data
            .insert_for_test(crate::data::pet_data::PetTemplate {
                npc_id,
                item_id,
                food_item_ids: vec![4038],
                hungry_limit: 55,
                load: 54_510,
                levels: [(
                    55,
                    crate::data::pet_data::PetLevel {
                        max_meal: 700,
                        consume_meal_in_normal: 10,
                        consume_meal_in_battle: 15,
                        max_hp,
                        max_mp: 300.0,
                        ..Default::default()
                    },
                )]
                .into_iter()
                .collect(),
                skills: Vec::new(),
            });
    }
}

fn hatchling_row(flute_oid: i32) -> db::PetRow {
    db::PetRow {
        collar_object_id: flute_oid,
        name: "Puff".into(),
        level: 55,
        cur_hp: 10.0,
        cur_mp: 10.0,
        exp: 1_234_567,
        sp: 7,
        fed: 3,
        restore: false,
    }
}

fn summon_hatchling(world: &mut World, flute_oid: i32) -> i32 {
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .pending_pet_collar = Some(flute_oid);
    crate::game_loop::servitor::summon_pet(world, PLAYER).unwrap()
}

fn q421_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([FAIRY_LEAF]);
    items.extend([
        (3500, "Dragonflute of Wind", false),
        (3501, "Dragonflute of Star", false),
        (STRIDER_BUGLE_OF_WIND, "Bugle", false),
    ]);
    items
}

#[test]
fn q00421_cronos_gates() {
    let (mut w, mut rx, n) = setup(44, &q421_items(), &[30610]);
    talk_page!(w, rx, n[0], Q421, "30610-01.htm");
    set_level(&mut w, 45);
    talk_page!(w, rx, n[0], Q421, "30610-02.htm");
    give_enchanted(&mut w, DRAGONFLUTE_OF_WIND, 54);
    talk_page!(w, rx, n[0], Q421, "30610-03.htm");
    event_page!(w, rx, n[0], Q421, "30610-06.htm", "30610-06.htm");
    // Leaving a quest that was only created changes nothing.
    assert!(
        quest_of(&w, PLAYER, Q421).is_some_and(|q| q.state == crate::model::quest::state::CREATED)
    );
    give_enchanted(&mut w, 3501, 55);
    talk_page!(w, rx, n[0], Q421, "30610-02.htm");
}

#[test]
fn q00421_leaves_for_the_trees() {
    let (mut w, mut rx, n) = setup(45, &q421_items(), &[30610, 30747]);
    let (cronos, mimyu) = (n[0], n[1]);
    add_wind_pets(&mut w);
    let flute = give_enchanted(&mut w, DRAGONFLUTE_OF_WIND, 55);
    talk_page!(w, rx, cronos, Q421, "30610-04.htm");
    event_page!(w, rx, cronos, Q421, "30610-06.htm", "30610-05.htm");
    assert_eq!(quest_var(&w, Q421, "summonOid"), Some(flute.to_string()));
    talk_page!(w, rx, mimyu, Q421, "30747-01.htm");
    talk_page!(w, rx, mimyu, Q421, "30747-02.htm");
    event_page!(w, rx, mimyu, Q421, "30747-05.htm", "30747-06.htm");
    summon_hatchling(&mut w, flute);
    talk_page!(w, rx, mimyu, Q421, "30747-04.htm");
    event_page!(w, rx, mimyu, Q421, "30747-05.htm", "30747-05.htm");
    assert_eq!(
        (
            quest_cond(&w, PLAYER, Q421),
            item_count(&w, PLAYER, FAIRY_LEAF)
        ),
        (Some(2), 4)
    );

    // The Tree of Wind takes a leaf past 270 hits by the hatchling.
    let tree = 9200;
    add_test_npc(&mut w, tree, 27185, "Monster", 40, 30, 0, 0);
    set_quest_var(&mut w, Q421, "hits", "268");
    quests::notify_attack(&mut w, PLAYER, tree, 27185, None, true);
    assert_eq!(quest_var(&w, Q421, "hits").as_deref(), Some("269"));
    w.force_rolls([3]);
    quests::notify_attack(&mut w, PLAYER, tree, 27185, None, true);
    assert_eq!(item_count(&w, PLAYER, FAIRY_LEAF), 4, "3% chance missed");
    w.force_rolls([2]);
    quests::notify_attack(&mut w, PLAYER, tree, 27185, None, true);
    assert_eq!(item_count(&w, PLAYER, FAIRY_LEAF), 3);
    assert_eq!(quest_var(&w, Q421, "iCond").as_deref(), Some("7"));
    assert_eq!(quest_var(&w, Q421, "hits"), None);
    // The owner's own hits do not count (they may poison the owner).
    w.force_rolls([30]);
    quests::notify_attack(&mut w, PLAYER, tree, 27185, None, false);
    assert_eq!(quest_var(&w, Q421, "hits"), None);
    assert_eq!(w.forced_rolls_front(), None);

    // All four trees: Mimyu meets the hatchling.
    set_quest_var(&mut w, Q421, "iCond", "63");
    talk_page!(w, rx, mimyu, Q421, "30747-13.htm");
    talk_page!(w, rx, mimyu, Q421, "30747-15.htm");
}

/// The hatchling's pet row moves to the strider bugle.
#[test]
fn q00421_the_hatchling_grows_into_a_strider() {
    let (mut w, mut rx, n) = setup(45, &q421_items(), &[30747]);
    add_wind_pets(&mut w);
    let flute = give_enchanted(&mut w, DRAGONFLUTE_OF_WIND, 55);
    w.objects
        .get_component_mut::<PlayerPets>(&PLAYER)
        .unwrap()
        .0
        .insert(flute, hatchling_row(flute));
    {
        let qs = w
            .objects
            .get_component_mut::<model::components::social::Quests>(&PLAYER)
            .unwrap()
            .0
            .entry(Q421.to_string())
            .or_default();
        qs.state = crate::model::quest::state::STARTED;
        for (k, v) in [
            ("cond", "3".to_string()),
            ("iCond", "100".to_string()),
            ("summonOid", flute.to_string()),
        ] {
            qs.vars.insert(k.into(), v);
        }
    }
    talk_page!(w, rx, n[0], Q421, "30747-16.htm");
    assert_eq!(item_count(&w, PLAYER, DRAGONFLUTE_OF_WIND), 0);
    let inv = w.objects.get_component::<Inventory>(&PLAYER).unwrap();
    let bugle = inv.first_of_item(STRIDER_BUGLE_OF_WIND).unwrap();
    assert_eq!(bugle.enchant_level, 55, "the strider keeps the level");
    let bugle_oid = bugle.object_id;
    let pets = &w.objects.get_component::<PlayerPets>(&PLAYER).unwrap().0;
    assert!(!pets.contains_key(&flute));
    let row = pets.get(&bugle_oid).expect("the row moved to the bugle");
    assert_eq!(
        (row.name.as_str(), row.exp, row.cur_hp, row.fed),
        ("Puff", 1_234_567, 2000.0, 700)
    );
    assert!(quest_of(&w, PLAYER, Q421).is_none());
}

#[test]
fn q00421_a_felled_tree_calls_twenty_ghosts() {
    let (mut w, _rx, _n) = setup(45, &q421_items(), &[]);
    register_npc(&mut w, 27189, "Monster", 40);
    kill_with(&mut w, 27185, &[]);
    // 20 from quest 421 and 20 from the `FairyTrees` script.
    assert_eq!(npcs_of(&mut w, 27189).len(), 40);
}

// Q422 Repent Your Sins

const Q422: &str = "Q00422_RepentYourSins";
const PENITENT_MANACLES: i32 = 4425;
const LEFT_PENITENT_MANACLES: i32 = 4426;

fn q422_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([4326, 4327, 4328, 4329, 4330, 4331, 4425]);
    for id in [LEFT_PENITENT_MANACLES, 1873, 1877, 1892, 1879, 1880] {
        items.push((id, "Item", false));
    }
    items
}

fn set_pk(world: &mut World, pk: i32) {
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .pk_kills = pk;
}

fn pk(world: &World) -> i32 {
    world
        .objects
        .get_component::<Player>(&PLAYER)
        .unwrap()
        .pk_kills
}

#[test]
fn q00422_penance_and_the_sin_eater() {
    let (mut w, mut rx, n) = setup(25, &q422_items(), &[30981, 30597, 30300]);
    let (judge, piotur, pushkin) = (n[0], n[1], n[2]);
    talk_page!(w, rx, judge, Q422, "30981-01.htm");
    set_pk(&mut w, 20);
    talk_page!(w, rx, judge, Q422, "30981-02.htm");
    event_page!(w, rx, judge, Q422, "Start", "30981-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q422), Some(3));
    talk_page!(w, rx, piotur, Q422, "30597-01.htm");
    for _ in 0..10 {
        kill_with(&mut w, 20494, &[]);
    }
    assert_eq!(item_count(&w, PLAYER, 4327), 10);
    talk_page!(w, rx, piotur, Q422, "30597-03.htm");
    talk_page!(w, rx, judge, Q422, "30981-08.htm");
    talk_page!(w, rx, pushkin, Q422, "30300-02.htm");
    for (id, count) in [(1873, 10), (1880, 5), (1877, 2), (1879, 10), (1892, 1)] {
        give(&mut w, id, count);
    }
    talk_page!(w, rx, pushkin, Q422, "30300-01.htm");
    talk_page!(w, rx, judge, Q422, "30981-10.htm");
    event_page!(w, rx, judge, Q422, "30981-11.htm", "30981-11.htm");
    assert_eq!(quest_var(&w, Q422, "level").as_deref(), Some("25"));
    talk_page!(w, rx, judge, Q422, "30981-12.htm");

    // The Sin Eater gained a level: 1 to 10 PKs come off.
    let manacles = w
        .objects
        .get_component::<Inventory>(&PLAYER)
        .unwrap()
        .first_of_item(PENITENT_MANACLES)
        .unwrap()
        .object_id;
    w.objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap()
        .set_enchant_level(manacles, 26);
    talk_page!(w, rx, judge, Q422, "30981-13.htm");
    w.force_rolls([2]);
    event_page!(w, rx, judge, Q422, "Pk", "30981-14.htm");
    assert_eq!(pk(&w), 17);
    assert_eq!(item_count(&w, PLAYER, LEFT_PENITENT_MANACLES), 1);
    talk_page!(w, rx, judge, Q422, "30981-18.htm");

    // Back with the leftover manacles; the last PKs go and the quest ends.
    event_page!(w, rx, judge, Q422, "30981-11.htm", "30981-11.htm");
    let manacles = w
        .objects
        .get_component::<Inventory>(&PLAYER)
        .unwrap()
        .first_of_item(PENITENT_MANACLES)
        .unwrap()
        .object_id;
    w.objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap()
        .set_enchant_level(manacles, 26);
    set_pk(&mut w, 5);
    w.force_rolls([4]);
    event_page!(w, rx, judge, Q422, "Pk", "30981-15.htm");
    assert_eq!(pk(&w), 0);
    assert!(quest_of(&w, PLAYER, Q422).is_none());
}

#[test]
fn q00422_level_80_main_class_is_refused() {
    let (mut w, mut rx, n) = setup(80, &q422_items(), &[30981]);
    set_pk(&mut w, 1);
    talk_page!(w, rx, n[0], Q422, "30981-21.htm");
    event_page!(w, rx, n[0], Q422, "Start", "30981-21.htm");
    assert!(
        quest_of(&w, PLAYER, Q422).is_some_and(|q| q.state == crate::model::quest::state::CREATED)
    );
}

/// The Sin Eater greets its owner, talks once a minute, and dies complaining.
#[test]
fn the_sin_eater_never_shuts_up() {
    let (mut world, _db, _link) = quest_test_world();
    let mut rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    register_npc(&mut world, 12564, "Pet", 40);
    let pet =
        crate::game_loop::servitor::summon_servitor(&mut world, PLAYER, 12564, 283, 9000, 0, 0)
            .expect("summoned");
    drain(&mut rx);

    world.clear_forced_rolls();
    world.force_roll(0);
    crate::scripts::sin_eater::on_spawn(&mut world, pet);
    crate::scripts::sin_eater::on_spawn(&mut world, pet);
    assert!(super::ct0_q222_q263::said(
        &drain(&mut rx),
        "it seems like you need my help"
    ));

    advance_ticks(&mut world, 599);
    world.force_rolls([0, 0]);
    advance_ticks(&mut world, 1);
    assert!(super::ct0_q222_q263::said(
        &drain(&mut rx),
        "It's so boring here"
    ));

    world.clear_forced_rolls();
    world.force_roll(0);
    npc::npc_do_die(&mut world, pet, NPC_OID);
    assert!(super::ct0_q222_q263::said(
        &drain(&mut rx),
        "this is just great"
    ));
}
