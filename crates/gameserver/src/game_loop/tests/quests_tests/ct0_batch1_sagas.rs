//! CT_0 saga quests (Q070–Q100, `AbstractSagaQuest`).
//!
//! The ladder is driven on Q070 Saga of the Phoenix Knight (Paladin → Phoenix
//! Knight); the data tables of all 31 are checked against their shipped pages.

use super::*;
use crate::model::components::player::LastFolkNpc;

const Q: &str = "Q00070_SagaOfThePhoenixKnight";
const PALADIN: i32 = 5;
const PHOENIX_KNIGHT: i32 = 90;
// Q070's `_npc`.
const N0: i32 = 30849; // also N3
const N1: i32 = 31624;
const N2: i32 = 31277; // also N11
const N4: i32 = 31631;
const N5: i32 = 31646;
const N6: i32 = 31647;
const N7: i32 = 31650;
const N8: i32 = 31654;
const N9: i32 = 31655;
const N10: i32 = 31657;
// Q070's `_items`.
const ICE_CRYSTAL: i32 = 7080; // [0]
const I1: i32 = 7534;
const DIVINE_STONE: i32 = 7081; // [2]
const HALISHA_MARK: i32 = 7485; // [3]
const I4: i32 = 7268;
const I5: i32 = 7299;
const I6: i32 = 7330;
const I7: i32 = 7361;
const I8: i32 = 7392;
const I9: i32 = 7423;
const STARTER: i32 = 7093; // [10]
const I11: i32 = 6482;
// Q070's `_mob`.
const MOB0: i32 = 27286;
const ARCHON: i32 = 27219;
const MOB2: i32 = 27278;

/// The player stands off the origin: `addSpawn` at a player's (0, 0) is
/// refused, and the Halisha archon spawns on the player.
const PX: i32 = 1000;

fn saga_world(level: i32) -> (World, Rx) {
    saga_world_at(level, (PX, PX, 0))
}

/// [`saga_world`] with the player standing at `(x, y, z)`.
fn saga_world_at(level: i32, (x, y, z): (i32, i32, i32)) -> (World, Rx) {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let rx = ingame_player(&mut world, 1, PLAYER, x, y, z);
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().level = level;
    drain_db(&mut db_rx);
    set_class(&mut world, PALADIN);
    // The scripted spawns.
    register_npc(&mut world, MOB0, "Monster", 75);
    register_npc(&mut world, ARCHON, "Monster", 75);
    register_npc(&mut world, MOB2, "Monster", 75);
    register_npc(&mut world, N4, "Folk", 75);
    add_quest_items(
        &mut world,
        &[
            (ICE_CRYSTAL, "Ice Crystal", false),
            (I1, "Saga item 1", true),
            (DIVINE_STONE, "Divine Stone of Wisdom", false),
            (HALISHA_MARK, "Halisha's Mark", true),
            (I4, "Saga item 4", true),
            (I5, "Saga item 5", true),
            (I6, "Saga item 6", true),
            (I7, "Saga item 7", true),
            (I8, "Saga item 8", true),
            (I9, "Saga item 9", true),
            (STARTER, "Saga starter", true),
            (I11, "Saga item 11", true),
            (6622, "Giant's Codex", false),
        ],
    );
    (world, rx)
}

/// Place the quest NPC `npc_id` next to the player; returns its oid.
fn npc_at(world: &mut World, n: i32, npc_id: i32) -> i32 {
    let oid = NPC_OID + n;
    add_test_npc(world, oid, npc_id, "Folk", 70, PX + 20 + n, PX, 0);
    oid
}

/// The texts of every `NpcSay` in `pkts`.
fn npc_says(pkts: &[Vec<u8>]) -> Vec<String> {
    pkts.iter()
        .filter(|p| p[0] == server_packets::opcodes::NPC_SAY)
        .map(|p| {
            let mut r = commons::network::PacketReader::new(&p[13..]);
            r.read_string().unwrap()
        })
        .collect()
}

fn ev(world: &mut World, rx: &mut Rx, e: &str) -> Option<String> {
    event(world, rx, Q, e)
}

#[test]
fn saga_q070_full_ladder_to_phoenix_knight() {
    let (mut world, mut rx) = saga_world(76);
    let n0 = npc_at(&mut world, 0, N0);
    let n1 = npc_at(&mut world, 1, N1);
    let n2 = npc_at(&mut world, 2, N2);
    let n5 = npc_at(&mut world, 5, N5);
    let n6 = npc_at(&mut world, 6, N6);
    let n7 = npc_at(&mut world, 7, N7);
    let n8 = npc_at(&mut world, 8, N8);
    let n9 = npc_at(&mut world, 9, N9);
    let n10 = npc_at(&mut world, 10, N10);

    // Start at the quest giver.
    assert_eq!(talk(&mut world, &mut rx, n0, Q), Some(page(Q, "0-01.htm", n0)));
    assert_eq!(ev(&mut world, &mut rx, "0-1"), Some(page(Q, "0-05.htm", n0)));
    assert_eq!(ev(&mut world, &mut rx, "accept"), Some(page(Q, "0-03.htm", n0)));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(item_count(&world, PLAYER, STARTER), 1);
    assert_eq!(talk(&mut world, &mut rx, n0, Q), Some(page(Q, "0-04.htm", n0)));

    // npc[2] → npc[1] → npc[1] with the Ice Crystal (+ item 11) → npc[2].
    assert_eq!(talk(&mut world, &mut rx, n2, Q), Some(page(Q, "2-01.htm", n2)));
    assert_eq!(ev(&mut world, &mut rx, "2-1"), Some(page(Q, "2-05.htm", n2)));
    assert_eq!(talk(&mut world, &mut rx, n1, Q), Some(page(Q, "1-01.htm", n1)));
    assert_eq!(ev(&mut world, &mut rx, "1-3"), Some(page(Q, "1-05.htm", n1)));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    // Cond 3 without the Ice Crystal: npc[1] has nothing to say.
    let no_quest = talk(&mut world, &mut rx, n1, Q).unwrap();
    assert_ne!(no_quest, page(Q, "1-02.htm", n1));
    inventory::add_inventory_item(&mut world, PLAYER, ICE_CRYSTAL, 1).unwrap();
    assert_eq!(talk(&mut world, &mut rx, n1, Q), Some(page(Q, "1-02.htm", n1)), "item 11 missing");
    inventory::add_inventory_item(&mut world, PLAYER, I11, 1).unwrap();
    assert_eq!(talk(&mut world, &mut rx, n1, Q), Some(page(Q, "1-03.htm", n1)));
    assert_eq!(ev(&mut world, &mut rx, "1-4"), Some(page(Q, "1-06.htm", n1)));
    assert_eq!(item_count(&world, PLAYER, ICE_CRYSTAL), 0);
    assert_eq!(item_count(&world, PLAYER, I11), 0);
    assert_eq!(item_count(&world, PLAYER, I1), 1);
    assert_eq!(talk(&mut world, &mut rx, n2, Q), Some(page(Q, "2-03.htm", n2)));
    assert_eq!(ev(&mut world, &mut rx, "2-2"), Some(page(Q, "2-06.htm", n2)));
    assert_eq!((quest_cond(&world, PLAYER, Q), item_count(&world, PLAYER, I4)), (Some(5), 1));

    // First tablet, then ten Guardian Angels.
    assert_eq!(talk(&mut world, &mut rx, n5, Q), Some(page(Q, "5-01.htm", n5)));
    assert_eq!(ev(&mut world, &mut rx, "5-1"), Some(page(Q, "5-02.htm", n5)));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));
    let mut kill = mob_killer(NPC_OID + 100, 70, PLAYER, PX + 30, PX);
    for _ in 0..9 {
        kill(&mut world, 27214);
    }
    assert_eq!(quest_var_int(&world, PLAYER, Q, "kills"), 9);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));
    kill(&mut world, 27216);
    assert_eq!((quest_cond(&world, PLAYER, Q), item_count(&world, PLAYER, I5)), (Some(7), 1));

    // Second tablet; the knight spawned by the third must be killed solo.
    assert_eq!(talk(&mut world, &mut rx, n6, Q), Some(page(Q, "6-02.htm", n6)));
    assert_eq!(ev(&mut world, &mut rx, "6-1"), Some(page(Q, "6-03.htm", n6)));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(8));
    assert_eq!(talk(&mut world, &mut rx, n7, Q), Some(page(Q, "7-01.htm", n7)));
    assert_eq!(ev(&mut world, &mut rx, "7-1"), Some(page(Q, "7-02.htm", n7)));
    assert_eq!(ev(&mut world, &mut rx, "7-1"), Some(page(Q, "7-03.htm", n7)), "already spawned");
    let knight = npcs_of(&mut world, MOB0);
    assert_eq!(knight.len(), 1);
    game_loop::npc::npc_do_die(&mut world, knight[0], PLAYER);
    assert_eq!((quest_cond(&world, PLAYER, Q), item_count(&world, PLAYER, I6)), (Some(9), 1));
    assert_eq!(quest_var_int(&world, PLAYER, Q, "spawned"), 0);
    assert!(npcs_of(&mut world, MOB0).is_empty(), "deleteSpawn");
    assert_eq!(talk(&mut world, &mut rx, n7, Q), Some(page(Q, "7-05.htm", n7)));
    assert_eq!(ev(&mut world, &mut rx, "7-2"), Some(page(Q, "7-06.htm", n7)));

    // npc[3] (the quest giver again) and the Divine Stone of Wisdom.
    assert_eq!(talk(&mut world, &mut rx, n0, Q), Some(page(Q, "3-01.htm", n0)));
    assert_eq!(ev(&mut world, &mut rx, "3-6"), Some(page(Q, "3-02.htm", n0)));
    assert_eq!(ev(&mut world, &mut rx, "3-7"), Some(page(Q, "3-03.htm", n0)));
    assert_eq!(talk(&mut world, &mut rx, n0, Q), Some(page(Q, "3-04.htm", n0)));
    inventory::add_inventory_item(&mut world, PLAYER, DIVINE_STONE, 1).unwrap();
    assert_eq!(talk(&mut world, &mut rx, n0, Q), Some(page(Q, "3-05.htm", n0)));
    assert_eq!(ev(&mut world, &mut rx, "3-8"), Some(page(Q, "3-08.htm", n0)));
    assert_eq!((quest_cond(&world, PLAYER, Q), item_count(&world, PLAYER, I7)), (Some(13), 1));
    assert_eq!(talk(&mut world, &mut rx, n8, Q), Some(page(Q, "8-01.htm", n8)));
    assert_eq!(ev(&mut world, &mut rx, "8-1"), Some(page(Q, "8-02.htm", n8)));
    // npc[11] (= npc[2]'s id) sends the player after the Halisha marks.
    assert_eq!(talk(&mut world, &mut rx, n2, Q), Some(page(Q, "11-01.htm", n2)));
    assert_eq!(ev(&mut world, &mut rx, "11-9"), Some(page(Q, "11-03.htm", n2)));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(15));

    // An archon minion gives 1-4 marks (forced roll 2 → 3); at 700 the
    // next minion calls Archon Hellisha onto the player instead.
    add_test_npc(&mut world, NPC_OID + 200, 21646, "Monster", 70, PX + 30, PX, 0);
    world.force_roll(2);
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 200, PLAYER);
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 3);
    inventory::add_inventory_item(&mut world, PLAYER, HALISHA_MARK, 697).unwrap();
    drain(&mut rx);
    kill(&mut world, 21651);
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 680, "20 marks paid");
    assert_eq!(quest_var_int(&world, PLAYER, Q, "spawned"), 1);
    let archon = npcs_of(&mut world, ARCHON);
    assert_eq!(archon.len(), 1);
    assert_eq!(
        npc_says(&drain(&mut rx)),
        vec!["Only engaged in the battle to bar their choice. Perhaps you should regret.".to_string()]
    );
    // While spawned, further minions give nothing.
    kill(&mut world, 21646);
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 680);
    game_loop::npc::npc_do_die(&mut world, archon[0], PLAYER);
    assert_eq!((quest_cond(&world, PLAYER, Q), item_count(&world, PLAYER, I8)), (Some(16), 1));
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 0);

    assert_eq!(talk(&mut world, &mut rx, n9, Q), Some(page(Q, "9-02.htm", n9)));
    assert_eq!(ev(&mut world, &mut rx, "9-1"), Some(page(Q, "9-03.htm", n9)));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(17));

    // The finale: the boss and the companion (npc[4]) spawn together.
    assert_eq!(talk(&mut world, &mut rx, n10, Q), Some(page(Q, "10-01.htm", n10)));
    assert_eq!(ev(&mut world, &mut rx, "10-1"), Some(page(Q, "10-02.htm", n10)));
    assert_eq!(ev(&mut world, &mut rx, "10-1"), Some(page(Q, "10-03.htm", n10)), "Quest1 still 45");
    let boss = npcs_of(&mut world, MOB2);
    let companion = npcs_of(&mut world, N4);
    assert_eq!((boss.len(), companion.len()), (1, 1));
    assert_eq!(quest_var_int(&world, PLAYER, Q, "Mob_2"), companion[0]);
    // Companion Timer 1 (500 ms) clears Quest1 (their chat is broadcast at
    // the spawn point, out of the player's sight here).
    advance_ticks(&mut world, 25);
    assert_eq!(quest_var_int(&world, PLAYER, Q, "Quest1"), 0);
    assert_eq!(ev(&mut world, &mut rx, "10-1"), Some(page(Q, "10-04.htm", n10)));

    // Fifteen hits drive the boss off (Quest0 starts at 1 after 10-1).
    for _ in 0..14 {
        quests::notify_attack(&mut world, PLAYER, boss[0], MOB2, None, false);
    }
    assert_eq!(quest_var_int(&world, PLAYER, Q, "Quest0"), 15);
    assert_eq!(npcs_of(&mut world, MOB2).len(), 1);
    quests::notify_attack(&mut world, PLAYER, boss[0], MOB2, None, false);
    assert_eq!(quest_var_int(&world, PLAYER, Q, "Quest0"), 1);
    assert_eq!(quest_var_int(&world, PLAYER, Q, "Tab"), 1);
    assert!(npcs_of(&mut world, MOB2).is_empty(), "boss retreated");

    // The companion's first talk (the owner, Tab 1, Quest0 1) → 4-06. It
    // stands at its spawn point; bring it within talking range.
    game_loop::space::position::set_position(&mut world, companion[0], (PX + 5, PX, 0));
    world.objects.add_components(&PLAYER, LastFolkNpc(companion[0]));
    drain(&mut rx);
    assert!(quests::notify_first_talk(&mut world, 1, PLAYER, companion[0], N4));
    assert_eq!(last_html(&drain(&mut rx)), Some(page(Q, "4-06.htm", companion[0])));
    assert_eq!(ev(&mut world, &mut rx, "4-2"), Some(page(Q, "4-011.htm", companion[0])));
    assert_eq!((quest_cond(&world, PLAYER, Q), item_count(&world, PLAYER, I9)), (Some(18), 1));
    drain(&mut rx);
    assert!(quests::notify_first_talk(&mut world, 1, PLAYER, companion[0], N4));
    assert_eq!(last_html(&drain(&mut rx)), Some(page(Q, "4-08.htm", companion[0])));

    assert_eq!(talk(&mut world, &mut rx, n10, Q), Some(page(Q, "10-05.htm", n10)));
    assert_eq!(ev(&mut world, &mut rx, "10-2"), Some(page(Q, "10-06.htm", n10)));
    assert_eq!(talk(&mut world, &mut rx, n10, Q), Some(page(Q, "10-07.htm", n10)));
    assert_eq!(talk(&mut world, &mut rx, n0, Q), Some(page(Q, "0-06.htm", n0)));

    // The rite: rewards, class change, quest completed.
    let adena = item_count(&world, PLAYER, 57);
    assert_eq!(ev(&mut world, &mut rx, "0-2"), Some(page(Q, "0-07.htm", n0)));
    assert!(quest_completed(&world, PLAYER, Q));
    assert_eq!(world.objects.get_component::<Player>(&PLAYER).unwrap().class_id, PHOENIX_KNIGHT);
    assert_eq!(item_count(&world, PLAYER, 6622), 1);
    assert!(item_count(&world, PLAYER, 57) >= adena + 5_000_000);
    assert_eq!(item_count(&world, PLAYER, STARTER), 0);
    assert_eq!(item_count(&world, PLAYER, I9), 0, "quest items taken");
    // Completed: the giver answers with the already-completed page.
    let html = talk(&mut world, &mut rx, n0, Q).unwrap();
    assert!(html.contains("already") || html.contains("completed"), "{html}");
}

#[test]
fn saga_wrong_class_or_low_level_is_turned_away() {
    let (mut world, mut rx) = saga_world(75);
    let n0 = npc_at(&mut world, 0, N0);
    assert_eq!(talk(&mut world, &mut rx, n0, Q), Some(page(Q, "0-01.htm", n0)));
    assert_eq!(ev(&mut world, &mut rx, "0-1"), Some(page(Q, "0-02.htm", n0)));
    assert!(!quest_started(&world, PLAYER, Q));

    // Not a Paladin: the giver has no saga page at all.
    set_class(&mut world, 4); // Knight's sibling Dark Avenger is 6; 4 = Knight
    let html = talk(&mut world, &mut rx, n0, Q).unwrap();
    assert_ne!(html, page(Q, "0-01.htm", n0));
}

#[test]
fn saga_cond_20_waits_for_level_76() {
    let (mut world, mut rx) = saga_world(75);
    let n0 = npc_at(&mut world, 0, N0);
    talk(&mut world, &mut rx, n0, Q);
    seed_started(&mut world, PLAYER, Q, 19);
    inventory::add_inventory_item(&mut world, PLAYER, STARTER, 1).unwrap();
    // "0-2" below level 76 parks the quest on cond 20.
    assert_eq!(ev(&mut world, &mut rx, "0-2"), Some(page(Q, "0-08.htm", n0)));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(20));
    assert_eq!(item_count(&world, PLAYER, STARTER), 0);
    assert_eq!(talk(&mut world, &mut rx, n0, Q), Some(page(Q, "0-010.htm", n0)));
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().level = 76;
    assert_eq!(talk(&mut world, &mut rx, n0, Q), Some(page(Q, "0-09.htm", n0)));
    assert!(quest_completed(&world, PLAYER, Q));
    assert_eq!(world.objects.get_component::<Player>(&PLAYER).unwrap().class_id, PHOENIX_KNIGHT);
    assert_eq!(item_count(&world, PLAYER, 6622), 1);
}

#[test]
fn saga_cond_8_knight_says_and_despawns_after_five_minutes() {
    // Stand at the knight's spawn point (Q070 `_x[0]`, `_y[0]`, `_z[0]`) so
    // its chat reaches the player.
    const KNIGHT_AT: (i32, i32, i32) = (191046, -40640, -3042);
    let (mut world, mut rx) = saga_world_at(76, KNIGHT_AT);
    let n7 = NPC_OID + 7;
    add_test_npc(&mut world, n7, N7, "Folk", 70, KNIGHT_AT.0 + 30, KNIGHT_AT.1, KNIGHT_AT.2);
    talk(&mut world, &mut rx, n7, Q);
    seed_started(&mut world, PLAYER, Q, 8);
    talk(&mut world, &mut rx, n7, Q);
    assert_eq!(ev(&mut world, &mut rx, "7-1"), Some(page(Q, "7-02.htm", n7)));
    assert_eq!(npcs_of(&mut world, MOB0).len(), 1);
    advance_ticks(&mut world, 6);
    let says = npc_says(&drain(&mut rx));
    assert_eq!(says.len(), 1);
    assert!(says[0].starts_with("P3001! Pursued to here!"), "{says:?}");
    advance_ticks(&mut world, 3000);
    assert_eq!(npc_says(&drain(&mut rx)), vec!["... Oh ... good! So it was ... let's begin!".to_string()]);
    assert_eq!(quest_var_int(&world, PLAYER, Q, "spawned"), 0);
    assert!(npcs_of(&mut world, MOB0).is_empty());
    // It can be called again.
    assert_eq!(ev(&mut world, &mut rx, "7-1"), Some(page(Q, "7-02.htm", n7)));
}

#[test]
fn saga_archon_minion_marks_need_the_saga_class_and_cond_15() {
    let (mut world, _rx) = saga_world(76);
    seed_started(&mut world, PLAYER, Q, 14);
    add_test_npc(&mut world, NPC_OID + 1, 21648, "Monster", 70, PX + 30, PX, 0);
    world.force_roll(3);
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 1, PLAYER);
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 0, "cond 14");
    set_quest_cond(&mut world, PLAYER, Q, 15);
    set_class(&mut world, PHOENIX_KNIGHT);
    add_test_npc(&mut world, NPC_OID + 2, 21648, "Monster", 70, PX + 30, PX, 0);
    world.force_roll(3);
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 2, PLAYER);
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 0, "not the saga's class");
    set_class(&mut world, PALADIN);
    add_test_npc(&mut world, NPC_OID + 3, 21648, "Monster", 70, PX + 30, PX, 0);
    world.force_roll(3);
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 3, PLAYER);
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 4, "roll 3 → getRandom(1, 4) = 4");
    // A Halisha (ARCHON_HALISHA_NORM) kill finishes the stage at once.
    add_test_npc(&mut world, NPC_OID + 4, 18212, "Monster", 70, PX + 30, PX, 0);
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 4, PLAYER);
    assert_eq!((quest_cond(&world, PLAYER, Q), item_count(&world, PLAYER, I8)), (Some(16), 1));
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 0);
}

/// Every page the engine serves ships in each of the 31 saga folders, and
/// each data table names its own folder.
#[test]
fn saga_every_quest_ships_the_engine_pages() {
    const PAGES: &[&str] = &[
        "0-01.htm", "0-010.htm", "0-02.htm", "0-03.htm", "0-04.htm", "0-05.htm", "0-06.htm",
        "0-07.htm", "0-08.htm", "0-09.htm", "1-01.htm", "1-02.htm", "1-03.htm", "1-04.htm",
        "1-05.htm", "1-06.htm", "2-01.htm", "2-02.htm", "2-03.htm", "2-04.htm", "2-05.htm",
        "2-06.htm", "3-01.htm", "3-02.htm", "3-03.htm", "3-04.htm", "3-05.htm", "3-06.htm",
        "3-07.htm", "3-08.htm", "4-01.htm", "4-02.htm", "4-03.htm", "4-04.htm", "4-05.htm",
        "4-06.htm", "4-07.htm", "4-08.htm", "4-010.htm", "4-011.htm", "5-01.htm", "5-02.htm",
        "5-03.htm", "6-01.htm", "6-02.htm", "6-03.htm", "6-04.htm", "7-01.htm", "7-02.htm",
        "7-03.htm", "7-04.htm", "7-05.htm", "7-06.htm", "7-07.htm", "8-01.htm", "8-02.htm",
        "8-03.htm", "9-01.htm", "9-02.htm", "9-03.htm", "9-04.htm", "10-01.htm", "10-02.htm",
        "10-03.htm", "10-04.htm", "10-05.htm", "10-06.htm", "10-07.htm", "11-01.htm",
        "11-02.htm", "11-03.htm",
    ];
    let registry = crate::scripts::build_registry(Vec::new(), Vec::new());
    let mut sagas = 0;
    for id in 70..=100 {
        let script = registry.by_id(id).unwrap_or_else(|| panic!("saga {id} registered"));
        assert_eq!(script.html_dir(), format!("quests/{}", script.name()));
        assert!(script.name().contains("_SagaOf"), "{}", script.name());
        for p in PAGES {
            let path = format!("{DIST_Q}{}/{p}", script.name());
            assert!(std::path::Path::new(&path).exists(), "missing {path}");
        }
        sagas += 1;
    }
    assert_eq!(sagas, 31);
}
