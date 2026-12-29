//! Tests of quests 101 to 114.

use super::*;

const HUMAN: i32 = 0;
const ELF: i32 = 1;
const DARK_ELF: i32 = 2;
const ORC: i32 = 3;
const DWARF: i32 = 4;

/// `PlayerClass` ordinals used below.
const ELVEN_MYSTIC: i32 = 25;

const SOULSHOT_FOR_BEGINNERS: i32 = 5789;
const SPIRITSHOT_FOR_BEGINNERS: i32 = 5790;
const LESSER_HEALING_POT: i32 = 1060;
const ECHOES: [i32; 5] = [4412, 4413, 4414, 4415, 4416];
const ADENA: i32 = 57;

fn player_exp(world: &World) -> i64 {
    world.objects.get_component::<Player>(&PLAYER).unwrap().exp
}

/// Place `ids` as Folk NPCs `NPC_OID`, `NPC_OID + 1`, … in talk range; their oids.
fn folks(world: &mut World, ids: &[i32]) -> Vec<i32> {
    ids.iter()
        .enumerate()
        .map(|(i, &id)| {
            let oid = NPC_OID + i as i32;
            add_test_npc(world, oid, id, "Folk", 50, 40 + 10 * i as i32, 0, 0);
            oid
        })
        .collect()
}

/// The reward items every beginner quest of this range hands out.
fn add_beginner_reward_items(world: &mut World) {
    add_quest_items(
        world,
        &[
            (SOULSHOT_FOR_BEGINNERS, "Soulshot for Beginners", false),
            (SPIRITSHOT_FOR_BEGINNERS, "Spiritshot for Beginners", false),
            (LESSER_HEALING_POT, "Lesser Healing Potion", false),
            (1835, "Soulshot: No Grade", false),
            (2509, "Spiritshot: No Grade", false),
            (4412, "Echo Crystal - Theme of Battle", false),
            (4413, "Echo Crystal - Theme of Love", false),
            (4414, "Echo Crystal - Theme of Solitude", false),
            (4415, "Echo Crystal - Theme of the Feast", false),
            (4416, "Echo Crystal - Theme of Celebration", false),
        ],
    );
}

fn assert_echoes(world: &World) {
    for id in ECHOES {
        assert_eq!(item_count(world, PLAYER, id), 10, "echo {id}");
    }
}

/// Kill a fresh `npc_id` at `oid` near the player with `rolls` forced.
fn kill_with(world: &mut World, oid: i32, npc_id: i32, rolls: &[i32]) {
    add_test_npc(world, oid, npc_id, "Monster", 20, 30, 0, 0);
    world.force_rolls(rolls.iter().copied());
    npc::npc_do_die(world, oid, PLAYER);
}

fn seed_completed(world: &mut World, quest: &str) {
    let q = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    q.0.entry(quest.to_string()).or_default().state = model::quest::state::COMPLETED;
}

// Q00101 Sword of Solidarity

const Q101: &str = "Q00101_SwordOfSolidarity";

fn q101_world(level: i32, race: i32) -> (World, Rx, i32, i32) {
    let (mut world, rx) = world_with_player(level);
    set_level_race(&mut world, PLAYER, level, race);
    add_beginner_reward_items(&mut world);
    add_quest_items(
        &mut world,
        &[
            (739, "Broken Sword Handle", true),
            (740, "Broken Blade Bottom", true),
            (741, "Broken Blade Top", true),
            (796, "Roien's Letter", true),
            (937, "Directions to Ruins", true),
            (742, "Alltran's Note", true),
            (738, "Sword of Solidarity", false),
        ],
    );
    let n = folks(&mut world, &[30008, 30283]);
    (world, rx, n[0], n[1])
}

#[test]
fn q00101_full_chain_with_the_beginner_soulshots() {
    let (mut world, mut rx, roien, altran) = q101_world(9, HUMAN);
    assert_eq!(
        talk(&mut world, &mut rx, roien, Q101),
        Some(page(Q101, "30008-02.htm", roien))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q101, "30008-03.htm"),
        Some(page(Q101, "30008-03.htm", roien))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q101), Some(1));
    assert_eq!(item_count(&world, PLAYER, 796), 1);
    assert_eq!(
        talk(&mut world, &mut rx, roien, Q101),
        Some(page(Q101, "30008-04.htm", roien))
    );

    assert_eq!(
        talk(&mut world, &mut rx, altran, Q101),
        Some(page(Q101, "30283-01.htm", altran))
    );
    event(&mut world, &mut rx, Q101, "30283-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q101), Some(2));
    assert_eq!(
        (
            item_count(&world, PLAYER, 796),
            item_count(&world, PLAYER, 937)
        ),
        (0, 1)
    );

    // getRandom(5) == 0 only.
    kill_with(&mut world, NPC_OID + 10, 20361, &[1]);
    assert_eq!(item_count(&world, PLAYER, 741), 0);
    kill_with(&mut world, NPC_OID + 11, 20361, &[0]);
    assert_eq!(item_count(&world, PLAYER, 741), 1, "blade top first");
    assert_eq!(quest_cond(&world, PLAYER, Q101), Some(2));
    kill_with(&mut world, NPC_OID + 12, 20362, &[0]);
    assert_eq!(item_count(&world, PLAYER, 740), 1, "then the bottom");
    assert_eq!(quest_cond(&world, PLAYER, Q101), Some(3));

    assert_eq!(
        talk(&mut world, &mut rx, altran, Q101),
        Some(page(Q101, "30283-04.htm", altran))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q101), Some(4));
    assert_eq!(item_count(&world, PLAYER, 742), 1);
    assert_eq!(
        item_count(&world, PLAYER, 740) + item_count(&world, PLAYER, 741),
        0
    );

    assert_eq!(
        talk(&mut world, &mut rx, roien, Q101),
        Some(page(Q101, "30008-05.htm", roien))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q101), Some(5));
    assert_eq!(item_count(&world, PLAYER, 739), 1);

    assert_eq!(
        talk(&mut world, &mut rx, altran, Q101),
        Some(page(Q101, "30283-05.htm", altran))
    );
    drain(&mut rx);
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("Script {Q101} 30283-06.htm")),
    );
    let pkts = drain(&mut rx);
    assert_eq!(last_html(&pkts), Some(page(Q101, "30283-06.htm", altran)));
    assert!(sound_names(&pkts).contains(&"ItemSound.quest_finish".to_string()));
    assert_eq!(item_count(&world, PLAYER, 738), 1, "sword");
    assert_eq!(item_count(&world, PLAYER, LESSER_HEALING_POT), 100);
    assert_eq!(
        item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS),
        7000,
        "fighter shots"
    );
    assert_eq!(item_count(&world, PLAYER, SPIRITSHOT_FOR_BEGINNERS), 0);
    assert_echoes(&world);
    assert_eq!(item_count(&world, PLAYER, 739), 0);
    assert!(quest_completed(&world, PLAYER, Q101));
}

/// Beginner soulshots Q101 gives to a character who hands in the sword now.
fn q101_beginner_soulshots(change: impl FnOnce(&mut World)) -> i64 {
    let (mut world, mut rx, _, altran) = q101_world(9, HUMAN);
    world.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
    seed_started(&mut world, PLAYER, Q101, 5);
    inventory::add_inventory_item(&mut world, PLAYER, 739, 1).unwrap();
    change(&mut world);
    talk(&mut world, &mut rx, altran, Q101);
    event(&mut world, &mut rx, Q101, "30283-06.htm");
    assert!(quest_completed(&world, PLAYER, Q101));
    assert_eq!(item_count(&world, PLAYER, SPIRITSHOT_FOR_BEGINNERS), 0);
    item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS)
}

#[test]
fn any_character_of_level_6_to_25_before_the_second_class_change_is_a_beginner() {
    const WARRIOR: i32 = 1;
    const GLADIATOR: i32 = 2;
    const HUMAN_MYSTIC: i32 = 10;
    let at = |level: i32, class: i32| {
        q101_beginner_soulshots(|w| {
            set_level_race(w, PLAYER, level, HUMAN);
            set_class(w, class);
        })
    };
    assert_eq!(at(5, 0), 0);
    assert_eq!(at(6, 0), 7000);
    assert_eq!(at(25, WARRIOR), 7000);
    assert_eq!(at(26, WARRIOR), 0);
    assert_eq!(at(25, GLADIATOR), 0);
    assert_eq!(at(9, HUMAN_MYSTIC), 0, "Q101 has shots only for fighters");
}

#[test]
fn beginner_shots_of_another_quest_do_not_use_them_up() {
    let shots = q101_beginner_soulshots(|w| {
        crate::game_loop::helpers::set_player_var_int(w, PLAYER, "BEGINNER_SHOTS_GIVEN_103", 1);
    });
    assert_eq!(shots, 7000);
}

#[test]
fn beginner_shots_come_once_per_quest() {
    let shots = q101_beginner_soulshots(|w| {
        crate::game_loop::helpers::set_player_var_int(w, PLAYER, "BEGINNER_SHOTS_GIVEN_101", 1);
    });
    assert_eq!(shots, 0);
}

#[test]
fn q00101_abandoning_removes_every_quest_item() {
    let (mut world, _rx, _, _) = q101_world(9, HUMAN);
    seed_started(&mut world, PLAYER, Q101, 2);
    for item in [739, 740, 741, 742, 796, 937] {
        inventory::add_inventory_item(&mut world, PLAYER, item, 1).unwrap();
    }
    quests::handle_request_quest_abort(&mut world, 1, &101i32.to_le_bytes());
    for item in [739, 740, 741, 742, 796, 937] {
        assert_eq!(item_count(&world, PLAYER, item), 0, "{item}");
    }
}

#[test]
fn q00101_race_and_level_gates() {
    let (mut world, mut rx, roien, _) = q101_world(9, ELF);
    assert_eq!(
        talk(&mut world, &mut rx, roien, Q101),
        Some(page(Q101, "30008-01a.htm", roien))
    );
    event(&mut world, &mut rx, Q101, "30008-03.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q101),
        Some(model::quest::state::CREATED)
    );

    let (mut world, mut rx, roien, _) = q101_world(8, HUMAN);
    assert_eq!(
        talk(&mut world, &mut rx, roien, Q101),
        Some(page(Q101, "30008-01.htm", roien))
    );
    event(&mut world, &mut rx, Q101, "30008-03.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q101),
        Some(model::quest::state::CREATED)
    );
    assert_eq!(item_count(&world, PLAYER, 796), 0);
}

// Q00102 Sea of Spores Fever

const Q102: &str = "Q00102_SeaOfSporesFever";

fn q102_world(level: i32, race: i32) -> (World, Rx, Vec<i32>) {
    let (mut world, rx) = world_with_player(level);
    // Whether a class is a mage class comes from the MAGE_GROUP category.
    world.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
    set_level_race(&mut world, PLAYER, level, race);
    add_beginner_reward_items(&mut world);
    add_quest_items(
        &mut world,
        &[
            (964, "Alberius's Letter", true),
            (965, "Evergreen Amulet", true),
            (966, "Dryad's Tears", true),
            (746, "Alberius's List", true),
            (1130, "Cobendell's Medicine 1", true),
            (1131, "Cobendell's Medicine 2", true),
            (1132, "Cobendell's Medicine 3", true),
            (1133, "Cobendell's Medicine 4", true),
            (1134, "Cobendell's Medicine 5", true),
            (743, "Sword of Sentinel", false),
            (744, "Staff of Sentinel", false),
        ],
    );
    // Alberius, Cobendell, Berros, Veltress, Rayen, Gartrandell
    let n = folks(&mut world, &[30284, 30156, 30217, 30219, 30221, 30285]);
    (world, rx, n)
}

/// Drive Q102 to cond 6 (all four medicines delivered).
fn q102_to_cond_6(world: &mut World, rx: &mut Rx, n: &[i32]) {
    let (alberius, cobendell) = (n[0], n[1]);
    assert_eq!(
        talk(world, rx, alberius, Q102),
        Some(page(Q102, "30284-07.htm", alberius))
    );
    event(world, rx, Q102, "30284-02.htm");
    assert_eq!(quest_cond(world, PLAYER, Q102), Some(1));
    assert_eq!(
        talk(world, rx, cobendell, Q102),
        Some(page(Q102, "30156-03.htm", cobendell))
    );
    assert_eq!(quest_cond(world, PLAYER, Q102), Some(2));

    // getRandom(10) < 3.
    kill_with(world, NPC_OID + 20, 20013, &[3]);
    assert_eq!(item_count(world, PLAYER, 966), 0);
    kill_with(world, NPC_OID + 21, 20013, &[2]);
    assert_eq!(item_count(world, PLAYER, 966), 1);
    inventory::add_inventory_item(world, PLAYER, 966, 8).unwrap();
    kill_with(world, NPC_OID + 22, 20019, &[0]);
    assert_eq!(quest_cond(world, PLAYER, Q102), Some(3), "10th tear");

    assert_eq!(
        talk(world, rx, cobendell, Q102),
        Some(page(Q102, "30156-05.htm", cobendell))
    );
    assert_eq!(quest_cond(world, PLAYER, Q102), Some(4));
    assert_eq!(item_count(world, PLAYER, 966), 0);
    assert_eq!(
        talk(world, rx, alberius, Q102),
        Some(page(Q102, "30284-04.htm", alberius))
    );
    assert_eq!(quest_cond(world, PLAYER, Q102), Some(5));
    assert_eq!(quest_var_int(world, PLAYER, Q102, "medicines"), 4);

    for (i, (oid, html)) in [
        (n[2], "30217-01.htm"),
        (n[3], "30219-01.htm"),
        (n[4], "30221-01.htm"),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(talk(world, rx, oid, Q102), Some(page(Q102, html, oid)));
        assert_eq!(
            quest_var_int(world, PLAYER, Q102, "medicines"),
            3 - i as i32
        );
        assert_eq!(quest_cond(world, PLAYER, Q102), Some(5));
    }
    assert_eq!(
        talk(world, rx, n[5], Q102),
        Some(page(Q102, "30285-01.htm", n[5]))
    );
    assert_eq!(quest_cond(world, PLAYER, Q102), Some(6), "last medicine");
}

#[test]
fn q00102_mage_gets_the_staff_and_no_beginner_shots() {
    let (mut world, mut rx, n) = q102_world(12, ELF);
    set_class(&mut world, ELVEN_MYSTIC);
    q102_to_cond_6(&mut world, &mut rx, &n);
    assert_eq!(
        talk(&mut world, &mut rx, n[0], Q102),
        Some(page(Q102, "30284-06.htm", n[0]))
    );
    assert_eq!(item_count(&world, PLAYER, 744), 1, "staff");
    assert_eq!(item_count(&world, PLAYER, 2509), 500);
    assert_eq!(item_count(&world, PLAYER, SPIRITSHOT_FOR_BEGINNERS), 0);
    assert_eq!(item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS), 0);
    assert_echoes(&world);
    assert!(quest_completed(&world, PLAYER, Q102));
}

#[test]
fn q00102_fighter_gets_the_sword_and_no_beginner_shots() {
    let (mut world, mut rx, n) = q102_world(12, ELF);
    q102_to_cond_6(&mut world, &mut rx, &n);
    assert_eq!(
        talk(&mut world, &mut rx, n[0], Q102),
        Some(page(Q102, "30284-06.htm", n[0]))
    );
    assert_eq!(item_count(&world, PLAYER, 743), 1, "sword");
    assert_eq!(item_count(&world, PLAYER, 1835), 1000);
    assert_eq!(item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS), 0);
    assert!(quest_completed(&world, PLAYER, Q102));
}

#[test]
fn q00102_only_elves_from_level_12() {
    let (mut world, mut rx, n) = q102_world(12, HUMAN);
    assert_eq!(
        talk(&mut world, &mut rx, n[0], Q102),
        Some(page(Q102, "30284-00.htm", n[0]))
    );
    let (mut world, mut rx, n) = q102_world(11, ELF);
    assert_eq!(
        talk(&mut world, &mut rx, n[0], Q102),
        Some(page(Q102, "30284-08.htm", n[0]))
    );
    event(&mut world, &mut rx, Q102, "30284-02.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q102),
        Some(model::quest::state::CREATED)
    );
}

// Q00103 Spirit of Craftsman

const Q103: &str = "Q00103_SpiritOfCraftsman";

#[test]
fn q00103_full_chain_to_the_bloodsaber() {
    let (mut world, mut rx) = world_with_player(11);
    set_level_race(&mut world, PLAYER, 11, DARK_ELF);
    add_beginner_reward_items(&mut world);
    add_quest_items(
        &mut world,
        &[
            (968, "Karrod's Letter", true),
            (969, "Cecktinon's Voucher 1", true),
            (970, "Cecktinon's Voucher 2", true),
            (971, "Soul Catcher", true),
            (972, "Preserving Oil", true),
            (973, "Zombie Head", true),
            (974, "Steelbender Head", true),
            (1107, "Bone Fragment", true),
            (975, "Bloodsaber", false),
        ],
    );
    let n = folks(&mut world, &[30307, 30132, 30144]);
    let (karrod, cecktinon, harne) = (n[0], n[1], n[2]);

    assert_eq!(
        talk(&mut world, &mut rx, karrod, Q103),
        Some(page(Q103, "30307-03.htm", karrod))
    );
    event(&mut world, &mut rx, Q103, "30307-05.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q103), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, karrod, Q103),
        Some(page(Q103, "30307-06.htm", karrod))
    );
    assert_eq!(
        talk(&mut world, &mut rx, cecktinon, Q103),
        Some(page(Q103, "30132-01.htm", cecktinon))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q103), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, harne, Q103),
        Some(page(Q103, "30144-01.htm", harne))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q103), Some(3));
    assert_eq!(item_count(&world, PLAYER, 970), 1);

    // Bone fragments: 30 %, cond 4 at the 10th.
    kill_with(&mut world, NPC_OID + 9, 20517, &[300_001]);
    assert_eq!(item_count(&world, PLAYER, 1107), 0);
    kill_with(&mut world, NPC_OID + 10, 20517, &[300_000]);
    assert_eq!(item_count(&world, PLAYER, 1107), 1);
    inventory::add_inventory_item(&mut world, PLAYER, 1107, 8).unwrap();
    kill_with(&mut world, NPC_OID + 11, 20455, &[0]);
    assert_eq!(item_count(&world, PLAYER, 1107), 10);
    assert_eq!(quest_cond(&world, PLAYER, Q103), Some(4));

    assert_eq!(
        talk(&mut world, &mut rx, harne, Q103),
        Some(page(Q103, "30144-03.htm", harne))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q103), Some(5));
    assert_eq!(item_count(&world, PLAYER, 1107), 0);
    assert_eq!(
        talk(&mut world, &mut rx, cecktinon, Q103),
        Some(page(Q103, "30132-03.htm", cecktinon))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q103), Some(6));
    assert_eq!(item_count(&world, PLAYER, 972), 1);

    // Zombie head: 30 %.
    kill_with(&mut world, NPC_OID + 12, 20015, &[300_001]);
    assert_eq!(quest_cond(&world, PLAYER, Q103), Some(6));
    kill_with(&mut world, NPC_OID + 13, 20020, &[300_000]);
    assert_eq!(quest_cond(&world, PLAYER, Q103), Some(7));
    assert_eq!(
        (
            item_count(&world, PLAYER, 973),
            item_count(&world, PLAYER, 972)
        ),
        (1, 0)
    );

    assert_eq!(
        talk(&mut world, &mut rx, cecktinon, Q103),
        Some(page(Q103, "30132-05.htm", cecktinon))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q103), Some(8));
    assert_eq!(
        talk(&mut world, &mut rx, karrod, Q103),
        Some(page(Q103, "30307-07.htm", karrod))
    );
    assert_eq!(item_count(&world, PLAYER, 975), 1, "bloodsaber");
    assert_eq!(item_count(&world, PLAYER, 1835), 1000);
    assert_eq!(item_count(&world, PLAYER, LESSER_HEALING_POT), 100);
    assert_eq!(item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS), 7000);
    assert_echoes(&world);
    assert!(quest_completed(&world, PLAYER, Q103));
}

#[test]
fn q00103_only_the_killer_gets_the_bone() {
    for (killer_on_quest, bones) in [(false, 0), (true, 1)] {
        let (mut world, _rx) = world_with_player(11);
        add_quest_items(&mut world, &[(1107, "Bone Fragment", true)]);
        let _rx2 = ingame_player(&mut world, 2, 3002, 10, 0, 0);
        make_party(&mut world, &[PLAYER, 3002], LootRule::FindersKeepers);
        seed_started(&mut world, 3002, Q103, 3);
        if killer_on_quest {
            seed_started(&mut world, PLAYER, Q103, 3);
        }
        kill_with(&mut world, NPC_OID + 10, 20518, &[0]);
        assert_eq!(item_count(&world, PLAYER, 1107), bones);
        assert_eq!(item_count(&world, 3002, 1107), 0);
    }
}

#[test]
fn q00103_other_races_are_refused() {
    let (mut world, mut rx) = world_with_player(11);
    add_test_npc(&mut world, NPC_OID, 30307, "Folk", 50, 40, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q103),
        Some(page(Q103, "30307-00.htm", NPC_OID))
    );
    event(&mut world, &mut rx, Q103, "30307-05.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q103),
        Some(model::quest::state::CREATED)
    );
}

// Q00104 Spirit of Mirrors

const Q104: &str = "Q00104_SpiritOfMirrors";

#[test]
fn q00104_wand_kills_and_the_reward() {
    let (mut world, mut rx) = world_with_player(10);
    add_beginner_reward_items(&mut world);
    add_quest_items(
        &mut world,
        &[
            (748, "Gallins Oak Wand", true),
            (1135, "Wand Spiritbound 1", true),
            (1136, "Wand Spiritbound 2", true),
            (1137, "Wand Spiritbound 3", true),
            (747, "Wand of Adept", false),
        ],
    );
    let n = folks(&mut world, &[30017, 30041, 30043, 30045]);
    let (gallint, arnold) = (n[0], n[1]);
    assert_eq!(
        talk(&mut world, &mut rx, gallint, Q104),
        Some(page(Q104, "30017-02.htm", gallint))
    );
    event(&mut world, &mut rx, Q104, "30017-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q104), Some(1));
    assert_eq!(item_count(&world, PLAYER, 748), 3);
    assert_eq!(
        talk(&mut world, &mut rx, arnold, Q104),
        Some(page(Q104, "30041-01.htm", arnold))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q104), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, n[3], Q104),
        Some(page(Q104, "30045-01.htm", n[3]))
    );

    // Not wielding the oak wand: nothing.
    kill_with(&mut world, NPC_OID + 10, 27003, &[]);
    assert_eq!(item_count(&world, PLAYER, 1135), 0);

    // Wielding it (the row replaces the bag): the two other spirits are held.
    equip_weapon_row(&mut world, PLAYER, 748);
    inventory::add_inventory_item(&mut world, PLAYER, 1136, 1).unwrap();
    inventory::add_inventory_item(&mut world, PLAYER, 1137, 1).unwrap();
    kill_with(&mut world, NPC_OID + 11, 27003, &[]);
    assert_eq!(item_count(&world, PLAYER, 1135), 1);
    assert_eq!(item_count(&world, PLAYER, 748), 0, "wand consumed");
    assert_eq!(quest_cond(&world, PLAYER, Q104), Some(3));

    assert_eq!(
        talk(&mut world, &mut rx, gallint, Q104),
        Some(page(Q104, "30017-05.htm", gallint))
    );
    assert_eq!(item_count(&world, PLAYER, 747), 1);
    assert_eq!(
        item_count(&world, PLAYER, 1135) + item_count(&world, PLAYER, 1136),
        0
    );
    assert_eq!(
        item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS),
        0,
        "only mystics get shots here"
    );
    assert_echoes(&world);
    assert!(quest_completed(&world, PLAYER, Q104));
}

#[test]
fn q00104_first_spirit_plays_itemget() {
    let (mut world, mut rx) = world_with_player(10);
    add_quest_items(
        &mut world,
        &[
            (748, "Gallins Oak Wand", true),
            (1136, "Wand Spiritbound 2", true),
        ],
    );
    seed_started(&mut world, PLAYER, Q104, 2);
    equip_weapon_row(&mut world, PLAYER, 748);
    drain(&mut rx);
    kill_with(&mut world, NPC_OID + 10, 27004, &[]);
    assert_eq!(item_count(&world, PLAYER, 1136), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q104), Some(2));
    assert!(sound_names(&drain(&mut rx)).contains(&"ItemSound.quest_itemget".to_string()));
}

#[test]
fn q00104_humans_only() {
    let (mut world, mut rx) = world_with_player(10);
    set_level_race(&mut world, PLAYER, 10, DWARF);
    add_test_npc(&mut world, NPC_OID, 30017, "Folk", 50, 40, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q104),
        Some(page(Q104, "30017-00.htm", NPC_OID))
    );
    set_level_race(&mut world, PLAYER, 9, HUMAN);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q104),
        Some(page(Q104, "30017-01.htm", NPC_OID))
    );
}

// Q00105 Skirmish with the Orcs

const Q105: &str = "Q00105_SkirmishWithOrcs";

#[test]
fn q00105_random_orders_pick_the_chief() {
    let (mut world, mut rx) = world_with_player(10);
    set_level_race(&mut world, PLAYER, 10, ELF);
    add_beginner_reward_items(&mut world);
    let mut items: Vec<(i32, &str, bool)> =
        (1836..=1845).map(|id| (id, "Kendell item", true)).collect();
    items.extend([
        (981, "Red Sunset Sword", false),
        (754, "Red Sunset Staff", false),
    ]);
    add_quest_items(&mut world, &items);
    add_test_npc(&mut world, NPC_OID, 30218, "Folk", 50, 40, 0, 0);
    let kendell = NPC_OID;

    assert_eq!(
        talk(&mut world, &mut rx, kendell, Q105),
        Some(page(Q105, "30218-02.htm", kendell))
    );
    world.force_roll(2); // getRandom(1836, 1839) → 1838
    event(&mut world, &mut rx, Q105, "30218-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q105), Some(1));
    assert_eq!(item_count(&world, PLAYER, 1838), 1);
    assert_eq!(
        talk(&mut world, &mut rx, kendell, Q105),
        Some(page(Q105, "30218-05.htm", kendell))
    );

    // Uoph wants order 1 (27059 - 25223 = 1836): wrong chief.
    kill_with(&mut world, NPC_OID + 10, 27059, &[]);
    assert_eq!(quest_cond(&world, PLAYER, Q105), Some(1));
    kill_with(&mut world, NPC_OID + 11, 27061, &[]); // Batoh ↔ 1838
    assert_eq!(quest_cond(&world, PLAYER, Q105), Some(2));
    assert_eq!(item_count(&world, PLAYER, 1844), 1);

    world.force_roll(3); // getRandom(1840, 1843) → 1843
    assert_eq!(
        talk(&mut world, &mut rx, kendell, Q105),
        Some(page(Q105, "30218-06.htm", kendell))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q105), Some(3));
    assert_eq!(
        (
            item_count(&world, PLAYER, 1838),
            item_count(&world, PLAYER, 1844)
        ),
        (0, 0)
    );
    assert_eq!(item_count(&world, PLAYER, 1843), 1);

    kill_with(&mut world, NPC_OID + 12, 27067, &[]); // Kamut ↔ 1842: wrong
    assert_eq!(quest_cond(&world, PLAYER, Q105), Some(3));
    kill_with(&mut world, NPC_OID + 13, 27068, &[]); // Murtika ↔ 1843
    assert_eq!(quest_cond(&world, PLAYER, Q105), Some(4));

    assert_eq!(
        talk(&mut world, &mut rx, kendell, Q105),
        Some(page(Q105, "30218-08.htm", kendell))
    );
    assert_eq!(item_count(&world, PLAYER, 981), 1, "fighter sword");
    assert_eq!(item_count(&world, PLAYER, 1835), 1000);
    assert_eq!(
        item_count(&world, PLAYER, 1843) + item_count(&world, PLAYER, 1845),
        0
    );
    assert_eq!(item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS), 7000);
    assert_echoes(&world);
    assert!(quest_completed(&world, PLAYER, Q105));
}

#[test]
fn q00105_elves_from_level_10() {
    let (mut world, mut rx) = world_with_player(10);
    add_test_npc(&mut world, NPC_OID, 30218, "Folk", 50, 40, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q105),
        Some(page(Q105, "30218-00.htm", NPC_OID))
    );
    set_level_race(&mut world, PLAYER, 9, ELF);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q105),
        Some(page(Q105, "30218-01.htm", NPC_OID))
    );
}

// Q00106 Forgotten Truth

const Q106: &str = "Q00106_ForgottenTruth";

#[test]
fn q00106_full_chain_to_the_eldritch_dagger() {
    let (mut world, mut rx) = world_with_player(10);
    set_level_race(&mut world, PLAYER, 10, DARK_ELF);
    add_beginner_reward_items(&mut world);
    add_quest_items(
        &mut world,
        &[
            (984, "Onyx Talisman 1", true),
            (985, "Onyx Talisman 2", true),
            (986, "Ancient Scroll", true),
            (987, "Ancient Clay Tablet", true),
            (988, "Kartia's Translation", true),
            (989, "Eldritch Dagger", false),
        ],
    );
    let n = folks(&mut world, &[30358, 30133]);
    let (thifiell, kartia) = (n[0], n[1]);
    assert_eq!(
        talk(&mut world, &mut rx, thifiell, Q106),
        Some(page(Q106, "30358-03.htm", thifiell))
    );
    event(&mut world, &mut rx, Q106, "30358-05.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q106), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, kartia, Q106),
        Some(page(Q106, "30133-01.htm", kartia))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q106), Some(2));
    assert_eq!(item_count(&world, PLAYER, 985), 1);

    // getRandom(100) < 20.
    kill_with(&mut world, NPC_OID + 10, 27070, &[20]);
    assert_eq!(item_count(&world, PLAYER, 986), 0);
    drain(&mut rx);
    kill_with(&mut world, NPC_OID + 11, 27070, &[19]);
    assert_eq!(item_count(&world, PLAYER, 986), 1);
    assert!(sound_names(&drain(&mut rx)).contains(&"ItemSound.quest_middle".to_string()));
    kill_with(&mut world, NPC_OID + 12, 27070, &[0]);
    assert_eq!(item_count(&world, PLAYER, 987), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q106), Some(3));

    assert_eq!(
        talk(&mut world, &mut rx, kartia, Q106),
        Some(page(Q106, "30133-03.htm", kartia))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q106), Some(4));
    assert_eq!(
        talk(&mut world, &mut rx, thifiell, Q106),
        Some(page(Q106, "30358-07.htm", thifiell))
    );
    assert_eq!(item_count(&world, PLAYER, 989), 1);
    assert_eq!(item_count(&world, PLAYER, 988), 0);
    assert_eq!(
        item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS),
        0,
        "only mystics get shots here"
    );
    assert_echoes(&world);
    assert!(quest_completed(&world, PLAYER, Q106));
}

#[test]
fn q00106_mystics_get_beginner_spiritshots() {
    let (mut world, mut rx) = world_with_player(10);
    set_level_race(&mut world, PLAYER, 10, DARK_ELF);
    // `is_mage_class` reads the class categories.
    world.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .class_id = 38;
    add_beginner_reward_items(&mut world);
    add_quest_items(
        &mut world,
        &[
            (988, "Kartia's Translation", true),
            (989, "Eldritch Dagger", false),
        ],
    );
    let thifiell = folks(&mut world, &[30358])[0];
    seed_started(&mut world, PLAYER, Q106, 4);
    inventory::add_inventory_item(&mut world, PLAYER, 988, 1).unwrap();
    assert_eq!(
        talk(&mut world, &mut rx, thifiell, Q106),
        Some(page(Q106, "30358-07.htm", thifiell))
    );
    assert_eq!(item_count(&world, PLAYER, SPIRITSHOT_FOR_BEGINNERS), 3000);
    assert_eq!(item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS), 0);
}

#[test]
fn q00106_kill_out_of_party_range_drops_nothing() {
    let (mut world, _rx) = world_with_player(10);
    add_quest_items(
        &mut world,
        &[
            (985, "Onyx Talisman 2", true),
            (986, "Ancient Scroll", true),
        ],
    );
    seed_started(&mut world, PLAYER, Q106, 2);
    inventory::add_inventory_item(&mut world, PLAYER, 985, 1).unwrap();
    add_test_npc(&mut world, NPC_OID + 10, 27070, "Monster", 20, 5000, 0, 0);
    world.force_rolls([0]);
    npc::npc_do_die(&mut world, NPC_OID + 10, PLAYER);
    assert_eq!(item_count(&world, PLAYER, 986), 0);
}

// Q00107 Merciless Punishment

const Q107: &str = "Q00107_MercilessPunishment";

fn q107_world() -> (World, Rx, i32, i32) {
    let (mut world, rx) = world_with_player(12);
    set_level_race(&mut world, PLAYER, 12, ORC);
    add_beginner_reward_items(&mut world);
    let mut items: Vec<(i32, &str, bool)> =
        (1553..=1558).map(|id| (id, "Hatos item", true)).collect();
    items.push((1510, "Butcher's Sword", false));
    add_quest_items(&mut world, &items);
    let n = folks(&mut world, &[30568, 30580]);
    (world, rx, n[0], n[1])
}

#[test]
fn q00107_three_messengers_then_the_butcher_sword() {
    let (mut world, mut rx, hatos, parugon) = q107_world();
    assert_eq!(
        talk(&mut world, &mut rx, hatos, Q107),
        Some(page(Q107, "30568-02.htm", hatos))
    );
    event(&mut world, &mut rx, Q107, "30568-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q107), Some(1));
    assert_eq!(item_count(&world, PLAYER, 1553), 1);
    assert_eq!(
        talk(&mut world, &mut rx, parugon, Q107),
        Some(page(Q107, "30580-01.htm", parugon))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q107), Some(2));

    kill_with(&mut world, NPC_OID + 10, 27041, &[]);
    assert_eq!(quest_cond(&world, PLAYER, Q107), Some(3));
    assert_eq!(item_count(&world, PLAYER, 1557), 1);
    assert_eq!(
        talk(&mut world, &mut rx, hatos, Q107),
        Some(page(Q107, "30568-05.htm", hatos))
    );
    event(&mut world, &mut rx, Q107, "30568-07.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q107), Some(4));

    kill_with(&mut world, NPC_OID + 11, 27041, &[]);
    assert_eq!(quest_cond(&world, PLAYER, Q107), Some(5));
    assert_eq!(
        talk(&mut world, &mut rx, hatos, Q107),
        Some(page(Q107, "30568-08.htm", hatos))
    );
    event(&mut world, &mut rx, Q107, "30568-09.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q107), Some(6));
    assert_eq!(item_count(&world, PLAYER, 1555), 1);

    kill_with(&mut world, NPC_OID + 12, 27041, &[]);
    assert_eq!(quest_cond(&world, PLAYER, Q107), Some(7));
    assert_eq!(
        talk(&mut world, &mut rx, hatos, Q107),
        Some(page(Q107, "30568-10.htm", hatos))
    );
    assert_eq!(item_count(&world, PLAYER, 1510), 1);
    assert_eq!(item_count(&world, PLAYER, LESSER_HEALING_POT), 100);
    for id in 1553..=1558 {
        assert_eq!(item_count(&world, PLAYER, id), 0, "{id}");
    }
    assert_eq!(item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS), 7000);
    assert_echoes(&world);
    assert!(quest_completed(&world, PLAYER, Q107));
}

#[test]
fn q00107_abandon_deletes_the_state() {
    let (mut world, mut rx, hatos, _) = q107_world();
    talk(&mut world, &mut rx, hatos, Q107);
    event(&mut world, &mut rx, Q107, "30568-03.htm");
    assert_eq!(
        event(&mut world, &mut rx, Q107, "30568-06.htm"),
        Some(page(Q107, "30568-06.htm", hatos))
    );
    assert!(quest_of(&world, PLAYER, Q107).is_none());
    assert_eq!(item_count(&world, PLAYER, 1553), 0);
}

#[test]
fn q00107_orcs_from_level_12() {
    let (mut world, mut rx, hatos, _) = q107_world();
    set_level_race(&mut world, PLAYER, 12, HUMAN);
    assert_eq!(
        talk(&mut world, &mut rx, hatos, Q107),
        Some(page(Q107, "30568-00.htm", hatos))
    );
    set_level_race(&mut world, PLAYER, 11, ORC);
    assert_eq!(
        talk(&mut world, &mut rx, hatos, Q107),
        Some(page(Q107, "30568-01.htm", hatos))
    );
}

// Q00108 Jumble, Tumble, Diamond Fuss

const Q108: &str = "Q00108_JumbleTumbleDiamondFuss";

#[test]
fn q00108_full_chain_to_the_silversmith_hammer() {
    let (mut world, mut rx) = world_with_player(10);
    set_level_race(&mut world, PLAYER, 10, DWARF);
    add_beginner_reward_items(&mut world);
    let mut items: Vec<(i32, &str, bool)> =
        (1559..=1571).map(|id| (id, "Gouph item", true)).collect();
    items.push((1511, "Silversmith Hammer", false));
    add_quest_items(&mut world, &items);
    // Gouph, Reep, Murdoc, Airy, Brunon, Maron, Torocco
    let n = folks(
        &mut world,
        &[30523, 30516, 30521, 30522, 30526, 30529, 30555],
    );
    let (gouph, reep, murdoc, airy, brunon, maron, torocco) =
        (n[0], n[1], n[2], n[3], n[4], n[5], n[6]);

    assert_eq!(
        talk(&mut world, &mut rx, gouph, Q108),
        Some(page(Q108, "30523-02.htm", gouph))
    );
    event(&mut world, &mut rx, Q108, "30523-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, reep, Q108),
        Some(page(Q108, "30516-01.htm", reep))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, torocco, Q108),
        Some(page(Q108, "30555-01.htm", torocco))
    );
    event(&mut world, &mut rx, Q108, "30555-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(3));
    assert_eq!(
        talk(&mut world, &mut rx, maron, Q108),
        Some(page(Q108, "30529-01.htm", maron))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(4));
    assert_eq!(
        talk(&mut world, &mut rx, brunon, Q108),
        Some(page(Q108, "30526-01.htm", brunon))
    );
    event(&mut world, &mut rx, Q108, "30526-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(5));
    assert_eq!(item_count(&world, PLAYER, 1563), 1);

    // Leader: 0.8 per gem (forced roll / 1e6 <= chance).
    kill_with(&mut world, NPC_OID + 10, 20323, &[800_000, 800_001]);
    assert_eq!(
        (
            item_count(&world, PLAYER, 1564),
            item_count(&world, PLAYER, 1565)
        ),
        (1, 0)
    );
    // Lieutenant: 0.6.
    kill_with(&mut world, NPC_OID + 11, 20324, &[600_001, 600_000]);
    assert_eq!(
        (
            item_count(&world, PLAYER, 1564),
            item_count(&world, PLAYER, 1565)
        ),
        (1, 1)
    );
    inventory::add_inventory_item(&mut world, PLAYER, 1564, 8).unwrap();
    inventory::add_inventory_item(&mut world, PLAYER, 1565, 9).unwrap();
    // The 10th aquamarine leads to condition 6 because the player already has 10
    // chrysoberyls.
    kill_with(&mut world, NPC_OID + 12, 20323, &[0]);
    assert_eq!(item_count(&world, PLAYER, 1564), 10);
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(6));

    assert_eq!(
        talk(&mut world, &mut rx, brunon, Q108),
        Some(page(Q108, "30526-04.htm", brunon))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(7));
    assert_eq!(item_count(&world, PLAYER, 1566), 1);
    assert_eq!(
        talk(&mut world, &mut rx, torocco, Q108),
        Some(page(Q108, "30555-04.htm", torocco))
    );
    assert_eq!(
        talk(&mut world, &mut rx, gouph, Q108),
        Some(page(Q108, "30523-06.htm", gouph))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(8));
    assert_eq!(
        talk(&mut world, &mut rx, brunon, Q108),
        Some(page(Q108, "30526-06.htm", brunon))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(9));
    assert_eq!(
        talk(&mut world, &mut rx, murdoc, Q108),
        Some(page(Q108, "30521-01.htm", murdoc))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(10));
    assert_eq!(
        talk(&mut world, &mut rx, airy, Q108),
        Some(page(Q108, "30522-01.htm", airy))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(11));
    world.force_roll(1); // getRandomBoolean() false
    assert_eq!(
        talk(&mut world, &mut rx, airy, Q108),
        Some(page(Q108, "30522-04.htm", airy))
    );

    // Blade bat: 0.2.
    kill_with(&mut world, NPC_OID + 13, 20480, &[200_001]);
    assert_eq!(item_count(&world, PLAYER, 1571), 0);
    kill_with(&mut world, NPC_OID + 14, 20480, &[200_000]);
    assert_eq!(item_count(&world, PLAYER, 1571), 1);
    assert_eq!(item_count(&world, PLAYER, 1570), 0);
    assert_eq!(quest_cond(&world, PLAYER, Q108), Some(12));

    assert_eq!(
        talk(&mut world, &mut rx, gouph, Q108),
        Some(page(Q108, "30523-08.htm", gouph))
    );
    assert_eq!(item_count(&world, PLAYER, 1511), 1);
    assert_eq!(item_count(&world, PLAYER, 1571), 0);
    assert_eq!(item_count(&world, PLAYER, SOULSHOT_FOR_BEGINNERS), 7000);
    assert_echoes(&world);
    assert!(quest_completed(&world, PLAYER, Q108));
}

#[test]
fn q00108_dwarves_from_level_10() {
    let (mut world, mut rx) = world_with_player(10);
    add_test_npc(&mut world, NPC_OID, 30523, "Folk", 50, 40, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q108),
        Some(page(Q108, "30523-00.htm", NPC_OID))
    );
    set_level_race(&mut world, PLAYER, 9, DWARF);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q108),
        Some(page(Q108, "30523-01.htm", NPC_OID))
    );
}

// Q00109 In Search of the Nest

const Q109: &str = "Q00109_InSearchOfTheNest";

#[test]
fn q00109_badge_gate_then_the_scout_memo() {
    let (mut world, mut rx) = world_with_player(66);
    add_quest_items(
        &mut world,
        &[
            (8083, "Scout's Memo", true),
            (7246, "Recruit's Badge", true),
        ],
    );
    let n = folks(&mut world, &[31553, 32015, 31554]);
    let (pierce, corpse, kahman) = (n[0], n[1], n[2]);

    assert_eq!(
        talk(&mut world, &mut rx, pierce, Q109),
        Some(page(Q109, "31553-00a.htm", pierce))
    );
    event(&mut world, &mut rx, Q109, "31553-01.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q109),
        Some(model::quest::state::CREATED),
        "no badge"
    );

    inventory::add_inventory_item(&mut world, PLAYER, 7246, 1).unwrap();
    assert_eq!(
        talk(&mut world, &mut rx, pierce, Q109),
        Some(page(Q109, "31553-00.htm", pierce))
    );
    event(&mut world, &mut rx, Q109, "31553-01.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q109), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, pierce, Q109),
        Some(page(Q109, "31553-01a.htm", pierce))
    );

    assert_eq!(
        talk(&mut world, &mut rx, corpse, Q109),
        Some(page(Q109, "32015-01.htm", corpse))
    );
    event(&mut world, &mut rx, Q109, "32015-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q109), Some(2));
    assert_eq!(item_count(&world, PLAYER, 8083), 1);

    assert_eq!(
        talk(&mut world, &mut rx, pierce, Q109),
        Some(page(Q109, "31553-02.htm", pierce))
    );
    event(&mut world, &mut rx, Q109, "31553-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q109), Some(3));
    assert_eq!(item_count(&world, PLAYER, 8083), 0);

    assert_eq!(
        talk(&mut world, &mut rx, kahman, Q109),
        Some(page(Q109, "31554-01.htm", kahman))
    );
    event(&mut world, &mut rx, Q109, "31554-02.htm");
    assert_eq!(item_count(&world, PLAYER, ADENA), 5168);
    assert!(quest_completed(&world, PLAYER, Q109));
}

// Q00110 To the Primeval Isle

const Q110: &str = "Q00110_ToThePrimevalIsle";

#[test]
fn q00110_book_delivery() {
    let (mut world, mut rx) = world_with_player(75);
    add_quest_items(&mut world, &[(8777, "Ancient Book", true)]);
    let n = folks(&mut world, &[31338, 32113]);
    let (anton, marquez) = (n[0], n[1]);
    assert_eq!(
        talk(&mut world, &mut rx, anton, Q110),
        Some(page(Q110, "31338-01.htm", anton))
    );
    event(&mut world, &mut rx, Q110, "31338-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q110), Some(1));
    assert_eq!(item_count(&world, PLAYER, 8777), 1);
    assert_eq!(
        talk(&mut world, &mut rx, anton, Q110),
        Some(page(Q110, "31338-01c.htm", anton))
    );
    assert_eq!(
        talk(&mut world, &mut rx, marquez, Q110),
        Some(page(Q110, "32113-01.htm", marquez))
    );
    event(&mut world, &mut rx, Q110, "32113-03.htm");
    assert_eq!(item_count(&world, PLAYER, 8777), 0);
    assert_eq!(item_count(&world, PLAYER, ADENA), 169380);
    assert!(quest_completed(&world, PLAYER, Q110));
}

#[test]
fn q00110_level_75_gate() {
    let (mut world, mut rx) = world_with_player(74);
    add_test_npc(&mut world, NPC_OID, 31338, "Folk", 50, 40, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q110),
        Some(page(Q110, "31338-00.htm", NPC_OID))
    );
    event(&mut world, &mut rx, Q110, "31338-02.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q110),
        Some(model::quest::state::CREATED)
    );
}

// Q00111 Elrokian Hunter's Proof

const Q111: &str = "Q00111_ElrokianHuntersProof";

fn q111_world() -> (World, Rx, Vec<i32>) {
    let (mut world, rx) = world_with_player(75);
    let mut items: Vec<(i32, &str, bool)> =
        (8768..=8773).map(|id| (id, "Elroki item", true)).collect();
    items.extend([(8763, "Elrokian Trap", false), (8764, "Trap Stone", false)]);
    add_quest_items(&mut world, &items);
    // Marquez, Mushika, Asamah, Kirikashin
    let n = folks(&mut world, &[32113, 32114, 32115, 32116]);
    (world, rx, n)
}

#[test]
fn q00111_talk_chain_to_the_diary_hunt() {
    let (mut world, mut rx, n) = q111_world();
    let (marquez, mushika, asamah) = (n[0], n[1], n[2]);
    assert_eq!(
        talk(&mut world, &mut rx, marquez, Q111),
        Some(page(Q111, "32113-001.htm", marquez))
    );
    event(&mut world, &mut rx, Q111, "32113-002.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q111), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, mushika, Q111),
        Some(page(Q111, "32114-001.htm", mushika))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q111), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, asamah, Q111),
        Some(page(Q111, "32115-001.htm", asamah))
    );
    event(&mut world, &mut rx, Q111, "32115-002.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q111), Some(3));
    assert_eq!(
        talk(&mut world, &mut rx, marquez, Q111),
        Some(page(Q111, "32113-003.htm", marquez))
    );
    event(&mut world, &mut rx, Q111, "32113-009.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q111), Some(4));
}

#[test]
fn q00111_fragments_drop_at_half_of_the_kills() {
    let (mut world, mut rx, n) = q111_world();
    let (marquez, kirikashin) = (n[0], n[3]);
    seed_started(&mut world, PLAYER, Q111, 4);
    // 0.5 chance: roll / 1e6 <= 0.5.
    kill_with(&mut world, NPC_OID + 10, 22198, &[500_001]);
    assert_eq!(item_count(&world, PLAYER, 8768), 0);
    kill_with(&mut world, NPC_OID + 11, 22218, &[500_000]);
    assert_eq!(item_count(&world, PLAYER, 8768), 1);
    // The trophies come later.
    kill_with(&mut world, NPC_OID + 12, 22201, &[0]);
    assert_eq!(item_count(&world, PLAYER, 8770), 0);
    inventory::add_inventory_item(&mut world, PLAYER, 8768, 48).unwrap();
    kill_with(&mut world, NPC_OID + 13, 22197, &[0]);
    assert_eq!(item_count(&world, PLAYER, 8768), 50);
    assert_eq!(quest_cond(&world, PLAYER, Q111), Some(5));

    assert_eq!(
        talk(&mut world, &mut rx, marquez, Q111),
        Some(page(Q111, "32113-010.htm", marquez))
    );
    event(&mut world, &mut rx, Q111, "32113-018.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q111), Some(6));
    assert_eq!(
        (
            item_count(&world, PLAYER, 8768),
            item_count(&world, PLAYER, 8769)
        ),
        (0, 1)
    );

    assert_eq!(
        talk(&mut world, &mut rx, kirikashin, Q111),
        Some(page(Q111, "32116-001.htm", kirikashin))
    );
    assert_eq!(item_count(&world, PLAYER, 8769), 1);
    event(&mut world, &mut rx, Q111, "32116-003.htm");
    assert_eq!(
        (
            quest_cond(&world, PLAYER, Q111),
            item_count(&world, PLAYER, 8769)
        ),
        (Some(7), 0)
    );
}

#[test]
fn q00111_trophies_then_the_trap_reward() {
    let (mut world, mut rx, n) = q111_world();
    let (asamah, kirikashin) = (n[2], n[3]);
    seed_started(&mut world, PLAYER, Q111, 10);
    inventory::add_inventory_item(&mut world, PLAYER, 8770, 10).unwrap();
    inventory::add_inventory_item(&mut world, PLAYER, 8771, 10).unwrap();
    inventory::add_inventory_item(&mut world, PLAYER, 8772, 9).unwrap();
    kill_with(&mut world, NPC_OID + 10, 22208, &[0]);
    assert_eq!(item_count(&world, PLAYER, 8772), 10);
    assert_eq!(quest_cond(&world, PLAYER, Q111), Some(11));

    assert_eq!(
        talk(&mut world, &mut rx, asamah, Q111),
        Some(page(Q111, "32115-007.htm", asamah))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q111), Some(12));
    assert_eq!(item_count(&world, PLAYER, 8773), 3);
    assert_eq!(item_count(&world, PLAYER, 8770), 0);

    assert_eq!(
        talk(&mut world, &mut rx, kirikashin, Q111),
        Some(page(Q111, "32116-006.htm", kirikashin))
    );
    event(&mut world, &mut rx, Q111, "32116-007.htm");
    assert_eq!(item_count(&world, PLAYER, 8763), 1);
    assert_eq!(item_count(&world, PLAYER, 8764), 100);
    assert_eq!(item_count(&world, PLAYER, ADENA), 1_022_636);
    assert_eq!(item_count(&world, PLAYER, 8773), 0);
    assert!(quest_completed(&world, PLAYER, Q111));
}

#[test]
fn q00111_flute_song_on_the_letter_event() {
    let (mut world, mut rx, n) = q111_world();
    let kirikashin = n[3];
    seed_started(&mut world, PLAYER, Q111, 6);
    talk(&mut world, &mut rx, kirikashin, Q111);
    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, &format!("Script {Q111} 32116-003.htm"));
    let pkts = drain(&mut rx);
    assert_eq!(quest_cond(&world, PLAYER, Q111), Some(7));
    assert!(sound_names(&pkts).contains(&"EtcSound.elcroki_song_full".to_string()));
}

// Q00112 Walk of Fate / Q00113 Status of the Beacon Tower

const Q112: &str = "Q00112_WalkOfFate";
const Q113: &str = "Q00113_StatusOfTheBeaconTower";

#[test]
fn q00112_walk_to_karuda() {
    let (mut world, mut rx) = world_with_player(20);
    add_quest_items(&mut world, &[(956, "Scroll: Enchant Armor (D)", false)]);
    let n = folks(&mut world, &[30572, 32017]);
    let (livina, karuda) = (n[0], n[1]);
    assert_eq!(
        talk(&mut world, &mut rx, livina, Q112),
        Some(page(Q112, "30572-01.htm", livina))
    );
    event(&mut world, &mut rx, Q112, "30572-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q112), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, livina, Q112),
        Some(page(Q112, "30572-03.htm", livina))
    );
    assert_eq!(
        talk(&mut world, &mut rx, karuda, Q112),
        Some(page(Q112, "32017-01.htm", karuda))
    );
    event(&mut world, &mut rx, Q112, "32017-02.htm");
    assert_eq!(item_count(&world, PLAYER, 956), 1);
    assert_eq!(item_count(&world, PLAYER, ADENA), 4665);
    assert!(quest_completed(&world, PLAYER, Q112));
}

#[test]
fn q00112_level_20_gate() {
    let (mut world, mut rx) = world_with_player(19);
    add_test_npc(&mut world, NPC_OID, 30572, "Folk", 50, 40, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q112),
        Some(page(Q112, "30572-00.htm", NPC_OID))
    );
    event(&mut world, &mut rx, Q112, "30572-02.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q112),
        Some(model::quest::state::CREATED)
    );
}

#[test]
fn q00113_box_delivery() {
    let (mut world, mut rx) = world_with_player(40);
    add_quest_items(&mut world, &[(8086, "Box", true)]);
    let n = folks(&mut world, &[31979, 32016]);
    let (moira, torrant) = (n[0], n[1]);
    assert_eq!(
        talk(&mut world, &mut rx, moira, Q113),
        Some(page(Q113, "31979-01.htm", moira))
    );
    event(&mut world, &mut rx, Q113, "31979-02.htm");
    assert_eq!(item_count(&world, PLAYER, 8086), 1);
    assert_eq!(
        talk(&mut world, &mut rx, moira, Q113),
        Some(page(Q113, "31979-03.htm", moira))
    );
    assert_eq!(
        talk(&mut world, &mut rx, torrant, Q113),
        Some(page(Q113, "32016-01.htm", torrant))
    );
    let exp = player_exp(&world);
    event(&mut world, &mut rx, Q113, "32016-02.htm");
    assert_eq!(item_count(&world, PLAYER, 8086), 0);
    assert_eq!(item_count(&world, PLAYER, ADENA), 21578);
    assert_eq!(player_exp(&world), exp);
    assert!(quest_completed(&world, PLAYER, Q113));
}

#[test]
fn q00113_level_40_gate() {
    let (mut world, mut rx) = world_with_player(39);
    add_test_npc(&mut world, NPC_OID, 31979, "Folk", 50, 40, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q113),
        Some(page(Q113, "31979-00.htm", NPC_OID))
    );
}

// Q00114 Resurrection of an Old Manager

const Q114: &str = "Q00114_ResurrectionOfAnOldManager";
const GOLEM: i32 = 27318;

fn q114_world() -> (World, Rx, Vec<i32>) {
    let (mut world, rx) = world_with_player(49);
    add_quest_items(
        &mut world,
        &[
            (8288, "Letter", true),
            (8090, "Detector", true),
            (8091, "Detector 2", true),
            (8287, "Starstone", true),
            (8289, "Starstone 2", true),
        ],
    );
    // Yumi, Wendy, Box, Stone, Newyear
    let n = folks(&mut world, &[32041, 32047, 32050, 32046, 31961]);
    register_npc(&mut world, 27318, "Monster", 50); // the golem Wendy calls
    (world, rx, n)
}

#[test]
fn q00114_needs_pavel_the_giant_and_level_49() {
    let (mut world, mut rx, n) = q114_world();
    let yumi = n[0];
    assert_eq!(
        talk(&mut world, &mut rx, yumi, Q114),
        Some(page(Q114, "32041-00.htm", yumi))
    );
    seed_completed(&mut world, "Q00121_PavelTheGiant");
    assert_eq!(
        talk(&mut world, &mut rx, yumi, Q114),
        Some(page(Q114, "32041-01.htm", yumi))
    );
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = 48;
    assert_eq!(
        talk(&mut world, &mut rx, yumi, Q114),
        Some(page(Q114, "32041-00.htm", yumi))
    );
    event(&mut world, &mut rx, Q114, "32041-02.htm");
    assert_eq!(
        quest_state(&world, PLAYER, Q114),
        Some(model::quest::state::CREATED)
    );
}

#[test]
fn q00114_opening_dialogues_and_the_golem_path() {
    let (mut world, mut rx, n) = q114_world();
    let (yumi, wendy) = (n[0], n[1]);
    seed_completed(&mut world, "Q00121_PavelTheGiant");
    talk(&mut world, &mut rx, yumi, Q114);
    event(&mut world, &mut rx, Q114, "32041-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, yumi, Q114),
        Some(page(Q114, "32041-02.htm", yumi))
    );
    event(&mut world, &mut rx, Q114, "32041-06.htm");
    assert_eq!(quest_var_int(&world, PLAYER, Q114, "talk"), 1);
    assert_eq!(
        talk(&mut world, &mut rx, yumi, Q114),
        Some(page(Q114, "32041-06.htm", yumi))
    );
    event(&mut world, &mut rx, Q114, "32041-07.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(2));

    assert_eq!(
        talk(&mut world, &mut rx, wendy, Q114),
        Some(page(Q114, "32047-01.htm", wendy))
    );
    event(&mut world, &mut rx, Q114, "32047-02.htm");
    event(&mut world, &mut rx, Q114, "32047-03.htm");
    assert_eq!(
        talk(&mut world, &mut rx, wendy, Q114),
        Some(page(Q114, "32047-04.htm", wendy))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q114, "32047-01.htm"),
        Some(page(Q114, "32047-04.htm", wendy)),
        "talk == talk1 == 1 reroutes the button"
    );
    event(&mut world, &mut rx, Q114, "32047-07.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(5));
    assert_eq!(quest_var_int(&world, PLAYER, Q114, "choice"), 3);
    assert_eq!(
        talk(&mut world, &mut rx, wendy, Q114),
        Some(page(Q114, "32047-09a.htm", wendy))
    );

    assert_eq!(
        talk(&mut world, &mut rx, yumi, Q114),
        Some(page(Q114, "32041-09.htm", yumi))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q114, "32041-10.htm"),
        Some(page(Q114, "32041-10b.htm", yumi)),
        "choice 3"
    );
    event(&mut world, &mut rx, Q114, "32041-20.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(6));

    assert_eq!(
        talk(&mut world, &mut rx, wendy, Q114),
        Some(page(Q114, "32047-14.htm", wendy))
    );
    event(&mut world, &mut rx, Q114, "32047-13a.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(10));
    assert_eq!(
        talk(&mut world, &mut rx, wendy, Q114),
        Some(page(Q114, "32047-14a.htm", wendy))
    );

    // The golem appears once, attacks and leaves after some time.
    drain(&mut rx);
    assert_eq!(
        event(&mut world, &mut rx, Q114, "32047-15a.htm"),
        Some(page(Q114, "32047-15a.htm", wendy))
    );
    let golems = npcs_of(&mut world, GOLEM);
    assert_eq!(golems.len(), 1);
    assert_eq!(
        event(&mut world, &mut rx, Q114, "32047-15a.htm"),
        Some(page(Q114, "32047-19a.htm", wendy))
    );
    assert_eq!(npcs_of(&mut world, GOLEM).len(), 1, "no second golem");

    npc::npc_do_die(&mut world, golems[0], PLAYER);
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(11));
    assert_eq!(
        talk(&mut world, &mut rx, wendy, Q114),
        Some(page(Q114, "32047-16a.htm", wendy))
    );
    event(&mut world, &mut rx, Q114, "32047-17a.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(12));
}

#[test]
fn q00114_starstone_detector_and_the_end() {
    let (mut world, mut rx, n) = q114_world();
    let (yumi, wendy, box_npc, stone, newyear) = (n[0], n[1], n[2], n[3], n[4]);
    seed_started(&mut world, PLAYER, Q114, 13);

    assert_eq!(
        talk(&mut world, &mut rx, box_npc, Q114),
        Some(page(Q114, "32050-01.htm", box_npc))
    );
    drain(&mut rx);
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body(&format!("Script {Q114} 32050-02.htm")),
    );
    assert!(sound_names(&drain(&mut rx)).contains(&"ItemSound.armor_wood_3".to_string()));
    assert_eq!(
        talk(&mut world, &mut rx, box_npc, Q114),
        Some(page(Q114, "32050-03.htm", box_npc))
    );
    event(&mut world, &mut rx, Q114, "32050-04.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(14));
    assert_eq!(item_count(&world, PLAYER, 8287), 1);

    assert_eq!(
        talk(&mut world, &mut rx, wendy, Q114),
        Some(page(Q114, "32047-24.htm", wendy))
    );
    event(&mut world, &mut rx, Q114, "32047-25.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(15));
    assert_eq!(
        talk(&mut world, &mut rx, wendy, Q114),
        Some(page(Q114, "32047-26.htm", wendy))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(16));

    assert_eq!(
        talk(&mut world, &mut rx, yumi, Q114),
        Some(page(Q114, "32041-22.htm", yumi))
    );
    event(&mut world, &mut rx, Q114, "32041-25.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(17));
    assert_eq!(item_count(&world, PLAYER, 8090), 1);

    // The stones answer with a screen message and no page.
    assert_eq!(talk(&mut world, &mut rx, stone, Q114), None);
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(18));
    assert_eq!(
        (
            item_count(&world, PLAYER, 8090),
            item_count(&world, PLAYER, 8091)
        ),
        (0, 1)
    );
    assert_eq!(
        talk(&mut world, &mut rx, stone, Q114),
        Some(page(Q114, "32046-01.htm", stone))
    );
    event(&mut world, &mut rx, Q114, "32046-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(19));

    assert_eq!(
        talk(&mut world, &mut rx, yumi, Q114),
        Some(page(Q114, "32041-27.htm", yumi))
    );
    event(&mut world, &mut rx, Q114, "32041-28.htm");
    assert_eq!(item_count(&world, PLAYER, 8091), 0);
    event(&mut world, &mut rx, Q114, "32041-32.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(21));
    assert_eq!(item_count(&world, PLAYER, 8288), 1);

    assert_eq!(
        talk(&mut world, &mut rx, newyear, Q114),
        Some(page(Q114, "31961-01.htm", newyear))
    );
    event(&mut world, &mut rx, Q114, "31961-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(22));
    assert_eq!(
        (
            item_count(&world, PLAYER, 8288),
            item_count(&world, PLAYER, 8289)
        ),
        (0, 1)
    );

    assert_eq!(
        talk(&mut world, &mut rx, yumi, Q114),
        Some(page(Q114, "32041-34.htm", yumi))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(27));
    assert_eq!(
        talk(&mut world, &mut rx, stone, Q114),
        Some(page(Q114, "32046-03.htm", stone))
    );
    event(&mut world, &mut rx, Q114, "32046-06.htm");
    assert_eq!(item_count(&world, PLAYER, 8289), 0);
    assert!(quest_completed(&world, PLAYER, Q114));
}

#[test]
fn q00114_buying_the_starstone_from_wendy() {
    let (mut world, mut rx, n) = q114_world();
    let wendy = n[1];
    seed_started(&mut world, PLAYER, Q114, 20);
    assert_eq!(
        talk(&mut world, &mut rx, wendy, Q114),
        Some(page(Q114, "32047-35.htm", wendy))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q114, "32047-38.htm"),
        Some(page(Q114, "32047-39.htm", wendy)),
        "no adena"
    );
    inventory::add_inventory_item(&mut world, PLAYER, ADENA, 3000).unwrap();
    assert_eq!(
        event(&mut world, &mut rx, Q114, "32047-38.htm"),
        Some(page(Q114, "32047-38.htm", wendy))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q114), Some(26));
    assert_eq!(item_count(&world, PLAYER, ADENA), 0);
    assert_eq!(item_count(&world, PLAYER, 8289), 1);
    assert_eq!(
        talk(&mut world, &mut rx, wendy, Q114),
        Some(page(Q114, "32047-40.htm", wendy))
    );
}
