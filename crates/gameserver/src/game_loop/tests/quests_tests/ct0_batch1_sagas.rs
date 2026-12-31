//! Tests of the saga quests (70 to 100). One saga, the Phoenix Knight, is played through.
//! The data of all 31 is compared with their pages.

use super::*;
use crate::model::components::player::LastFolkNpc;

const Q: &str = "Q00070_SagaOfThePhoenixKnight";
const PALADIN: i32 = 5;
const PHOENIX_KNIGHT: i32 = 90;
// The NPCs of Q070.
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
// The items of Q070.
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
// The monsters of Q070.
const MOB0: i32 = 27286;
const ARCHON: i32 = 27219;
const MOB2: i32 = 27278;

/// The Halisha archon spawns on the player, and nothing can spawn at (0, 0).
const PX: i32 = 1000;

fn saga_world(level: i32) -> (World, Rx) {
    saga_world_at(level, (PX, PX, 0))
}

/// [`saga_world`] with the player standing at `(x, y, z)`.
fn saga_world_at(level: i32, (x, y, z): (i32, i32, i32)) -> (World, Rx) {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let rx = ingame_player(&mut world, 1, PLAYER, x, y, z);
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = level;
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

fn bring_to_player(world: &mut World, npc_oid: i32) {
    game_loop::space::position::set_position(world, npc_oid, (PX + 5, PX, 0));
}

fn hit_attacker(world: &mut World, attacker: i32, hits: usize) {
    for _ in 0..hits {
        quests::notify_attack(world, PLAYER, attacker, MOB2, None, false);
    }
}

fn chat_with_defender(world: &mut World, rx: &mut Rx, defender: i32) -> Option<String> {
    world.objects.add_components(&PLAYER, LastFolkNpc(defender));
    drain(rx);
    assert!(quests::notify_first_talk(world, 1, PLAYER, defender, N4));
    last_html(&drain(rx))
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
    assert_eq!(
        talk(&mut world, &mut rx, n0, Q),
        Some(page(Q, "0-01.htm", n0))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "0-1"),
        Some(page(Q, "0-05.htm", n0))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "accept"),
        Some(page(Q, "0-03.htm", n0))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(item_count(&world, PLAYER, STARTER), 1);
    assert_eq!(
        talk(&mut world, &mut rx, n0, Q),
        Some(page(Q, "0-04.htm", n0))
    );

    assert_eq!(
        talk(&mut world, &mut rx, n2, Q),
        Some(page(Q, "2-01.htm", n2))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "2-1"),
        Some(page(Q, "2-05.htm", n2))
    );
    assert_eq!(
        talk(&mut world, &mut rx, n1, Q),
        Some(page(Q, "1-01.htm", n1))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "1-3"),
        Some(page(Q, "1-05.htm", n1))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    assert_eq!(
        talk(&mut world, &mut rx, n1, Q),
        Some(page(Q, "1-02.htm", n1)),
        "both items missing"
    );
    inventory::add_inventory_item(&mut world, PLAYER, ICE_CRYSTAL, 1).unwrap();
    assert_eq!(
        talk(&mut world, &mut rx, n1, Q),
        Some(page(Q, "1-02.htm", n1)),
        "item 11 missing"
    );
    inventory::add_inventory_item(&mut world, PLAYER, I11, 1).unwrap();
    assert_eq!(
        talk(&mut world, &mut rx, n1, Q),
        Some(page(Q, "1-03.htm", n1))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "1-4"),
        Some(page(Q, "1-06.htm", n1))
    );
    assert_eq!(item_count(&world, PLAYER, ICE_CRYSTAL), 0);
    assert_eq!(item_count(&world, PLAYER, I11), 0);
    assert_eq!(item_count(&world, PLAYER, I1), 1);
    assert_eq!(
        talk(&mut world, &mut rx, n2, Q),
        Some(page(Q, "2-03.htm", n2))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "2-2"),
        Some(page(Q, "2-06.htm", n2))
    );
    assert_eq!(
        (
            quest_cond(&world, PLAYER, Q),
            item_count(&world, PLAYER, I4)
        ),
        (Some(5), 1)
    );

    // First tablet, then ten Guardian Angels.
    assert_eq!(
        talk(&mut world, &mut rx, n5, Q),
        Some(page(Q, "5-01.htm", n5))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "5-1"),
        Some(page(Q, "5-02.htm", n5))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));
    let mut kill = mob_killer(NPC_OID + 100, 70, PLAYER, PX + 30, PX);
    for _ in 0..9 {
        kill(&mut world, 27214);
    }
    assert_eq!(quest_var_int(&world, PLAYER, Q, "kills"), 9);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));
    kill(&mut world, 27216);
    assert_eq!(
        quest_cond(&world, PLAYER, Q),
        Some(6),
        "the guardian of another saga"
    );
    kill(&mut world, 27214);
    assert_eq!(
        (
            quest_cond(&world, PLAYER, Q),
            item_count(&world, PLAYER, I5)
        ),
        (Some(7), 1)
    );

    // Second tablet; the knight spawned by the third.
    assert_eq!(
        talk(&mut world, &mut rx, n6, Q),
        Some(page(Q, "6-02.htm", n6))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "6-1"),
        Some(page(Q, "6-03.htm", n6))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(8));
    assert_eq!(
        talk(&mut world, &mut rx, n7, Q),
        Some(page(Q, "7-01.htm", n7))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "7-1"),
        Some(page(Q, "7-02.htm", n7))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "7-1"),
        Some(page(Q, "7-03.htm", n7)),
        "already spawned"
    );
    let knight = npcs_of(&mut world, MOB0);
    assert_eq!(knight.len(), 1);
    bring_to_player(&mut world, knight[0]);
    game_loop::npc::npc_do_die(&mut world, knight[0], PLAYER);
    assert_eq!(
        (
            quest_cond(&world, PLAYER, Q),
            item_count(&world, PLAYER, I6)
        ),
        (Some(9), 1)
    );
    assert_eq!(
        talk(&mut world, &mut rx, n7, Q),
        Some(page(Q, "7-05.htm", n7))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "7-2"),
        Some(page(Q, "7-06.htm", n7))
    );

    // npc[3] (the quest giver again) and the Divine Stone of Wisdom.
    assert_eq!(
        talk(&mut world, &mut rx, n0, Q),
        Some(page(Q, "3-01.htm", n0))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "3-6"),
        Some(page(Q, "3-02.htm", n0))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "3-7"),
        Some(page(Q, "3-03.htm", n0))
    );
    assert_eq!(
        talk(&mut world, &mut rx, n0, Q),
        Some(page(Q, "3-04.htm", n0))
    );
    inventory::add_inventory_item(&mut world, PLAYER, DIVINE_STONE, 1).unwrap();
    assert_eq!(
        talk(&mut world, &mut rx, n0, Q),
        Some(page(Q, "3-05.htm", n0))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "3-8"),
        Some(page(Q, "3-08.htm", n0))
    );
    assert_eq!(
        (
            quest_cond(&world, PLAYER, Q),
            item_count(&world, PLAYER, I7)
        ),
        (Some(13), 1)
    );
    assert_eq!(
        talk(&mut world, &mut rx, n8, Q),
        Some(page(Q, "8-01.htm", n8))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "8-1"),
        Some(page(Q, "8-02.htm", n8))
    );
    // npc[11] (= npc[2]'s id) sends the player after the Halisha marks.
    assert_eq!(
        talk(&mut world, &mut rx, n2, Q),
        Some(page(Q, "11-01.htm", n2))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "11-9"),
        Some(page(Q, "11-03.htm", n2))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(15));

    // An archon minion gives one mark. At 700 marks the next minion calls
    // Archon Hellisha instead.
    add_test_npc(
        &mut world,
        NPC_OID + 200,
        21646,
        "Monster",
        70,
        PX + 30,
        PX,
        0,
    );
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 200, PLAYER);
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 1);
    inventory::add_inventory_item(&mut world, PLAYER, HALISHA_MARK, 699).unwrap();
    drain(&mut rx);
    kill(&mut world, 21651);
    assert_eq!(
        item_count(&world, PLAYER, HALISHA_MARK),
        680,
        "20 marks paid"
    );
    let archon = npcs_of(&mut world, ARCHON);
    assert_eq!(archon.len(), 1);
    assert_eq!(
        npc_says(&drain(&mut rx)),
        vec!["P3001! Are you doing this because they're Halisha's minions?".to_string()]
    );
    kill(&mut world, 21646);
    assert_eq!(
        item_count(&world, PLAYER, HALISHA_MARK),
        681,
        "marks go on while the archon lives"
    );
    game_loop::npc::npc_do_die(&mut world, archon[0], PLAYER);
    assert_eq!(
        (
            quest_cond(&world, PLAYER, Q),
            item_count(&world, PLAYER, I8)
        ),
        (Some(16), 1)
    );
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 0);

    assert_eq!(
        talk(&mut world, &mut rx, n9, Q),
        Some(page(Q, "9-02.htm", n9))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "9-1"),
        Some(page(Q, "9-03.htm", n9))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(17));

    // The finale: the boss and the companion (npc[4]) spawn together.
    assert_eq!(
        talk(&mut world, &mut rx, n10, Q),
        Some(page(Q, "10-01.htm", n10))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "10-1"),
        Some(page(Q, "10-02.htm", n10))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "10-1"),
        Some(page(Q, "10-03.htm", n10))
    );
    let attacker = npcs_of(&mut world, MOB2)[0];
    let defender = npcs_of(&mut world, N4)[0];
    bring_to_player(&mut world, attacker);
    bring_to_player(&mut world, defender);
    assert_eq!(
        chat_with_defender(&mut world, &mut rx, defender),
        Some(page(Q, "4-01.htm", defender))
    );

    hit_attacker(&mut world, attacker, 15);
    assert_eq!(npcs_of(&mut world, MOB2).len(), 1);
    hit_attacker(&mut world, attacker, 1);
    assert!(
        npcs_of(&mut world, MOB2).is_empty(),
        "driven off by the sixteenth hit"
    );

    assert_eq!(
        chat_with_defender(&mut world, &mut rx, defender),
        Some(page(Q, "4-06.htm", defender))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "4-1"),
        Some(page(Q, "4-010.htm", defender))
    );
    assert_eq!(ev(&mut world, &mut rx, "4-3"), None);
    assert_eq!(
        (
            quest_cond(&world, PLAYER, Q),
            item_count(&world, PLAYER, I9)
        ),
        (Some(18), 1)
    );
    assert!(npcs_of(&mut world, N4).is_empty(), "the defender leaves");

    assert_eq!(
        talk(&mut world, &mut rx, n10, Q),
        Some(page(Q, "10-05.htm", n10))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "10-2"),
        Some(page(Q, "10-06.htm", n10))
    );
    assert_eq!(
        talk(&mut world, &mut rx, n10, Q),
        Some(page(Q, "10-07.htm", n10))
    );
    assert_eq!(
        talk(&mut world, &mut rx, n0, Q),
        Some(page(Q, "0-06.htm", n0))
    );

    // The rite: rewards, class change, quest completed.
    let adena = item_count(&world, PLAYER, 57);
    world
        .data
        .categories
        .insert_for_test("FOURTH_CLASS_GROUP", &[PHOENIX_KNIGHT]);
    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, &format!("Script {Q} 0-2"));
    let packets = drain(&mut rx);
    assert_eq!(last_html(&packets), Some(page(Q, "0-07.htm", n0)));
    let third_class_message =
        server_packets::sm_ids::CONGRATULATIONS_YOU_VE_COMPLETED_THE_THIRD_CLASS_TRANSFER_QUEST;
    assert!(
        packets
            .iter()
            .any(|p| sysmsg_id(p) == Some(third_class_message))
    );
    assert!(quest_completed(&world, PLAYER, Q));
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&PLAYER)
            .unwrap()
            .class_id,
        PHOENIX_KNIGHT
    );
    assert_eq!(item_count(&world, PLAYER, 6622), 1);
    assert!(item_count(&world, PLAYER, 57) >= adena + 5_000_000);
    assert_eq!(item_count(&world, PLAYER, STARTER), 0);
    assert_eq!(item_count(&world, PLAYER, I9), 0, "quest items taken");
    // Completed: the giver answers with the already-completed page.
    let html = talk(&mut world, &mut rx, n0, Q).unwrap();
    assert!(
        html.contains("already") || html.contains("completed"),
        "{html}"
    );
}

#[test]
fn saga_wrong_class_or_low_level_is_turned_away() {
    let (mut world, mut rx) = saga_world(75);
    let n0 = npc_at(&mut world, 0, N0);
    assert_eq!(
        talk(&mut world, &mut rx, n0, Q),
        Some(page(Q, "0-01.htm", n0))
    );
    assert_eq!(
        ev(&mut world, &mut rx, "0-1"),
        Some(page(Q, "0-02.htm", n0))
    );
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
    assert_eq!(
        ev(&mut world, &mut rx, "0-2"),
        Some(page(Q, "0-08.htm", n0))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(20));
    assert_eq!(item_count(&world, PLAYER, STARTER), 0);
    assert_eq!(
        talk(&mut world, &mut rx, n0, Q),
        Some(page(Q, "0-010.htm", n0))
    );
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = 76;
    assert_eq!(
        talk(&mut world, &mut rx, n0, Q),
        Some(page(Q, "0-09.htm", n0))
    );
    assert!(quest_completed(&world, PLAYER, Q));
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&PLAYER)
            .unwrap()
            .class_id,
        PHOENIX_KNIGHT
    );
    assert_eq!(item_count(&world, PLAYER, 6622), 1);
}

#[test]
fn saga_cond_8_knight_says_and_despawns_after_five_minutes() {
    // The spawn point of the knight, so that its chat reaches the player.
    const KNIGHT_AT: (i32, i32, i32) = (191046, -40640, -3042);
    let (mut world, mut rx) = saga_world_at(76, KNIGHT_AT);
    let n7 = NPC_OID + 7;
    add_test_npc(
        &mut world,
        n7,
        N7,
        "Folk",
        70,
        KNIGHT_AT.0 + 30,
        KNIGHT_AT.1,
        KNIGHT_AT.2,
    );
    talk(&mut world, &mut rx, n7, Q);
    seed_started(&mut world, PLAYER, Q, 8);
    talk(&mut world, &mut rx, n7, Q);
    assert_eq!(
        ev(&mut world, &mut rx, "7-1"),
        Some(page(Q, "7-02.htm", n7))
    );
    assert_eq!(npcs_of(&mut world, MOB0).len(), 1);
    advance_ticks(&mut world, 6);
    let says = npc_says(&drain(&mut rx));
    assert_eq!(says.len(), 1);
    assert_eq!(
        says[0],
        "I came here, P3001, to prove my strength. I'll kill you!"
    );
    advance_ticks(&mut world, 3000);
    assert_eq!(
        npc_says(&drain(&mut rx)),
        vec!["Ha! You failed! Are you ready to quit?".to_string()]
    );
    assert!(npcs_of(&mut world, MOB0).is_empty());
    // It can be called again.
    assert_eq!(
        ev(&mut world, &mut rx, "7-1"),
        Some(page(Q, "7-02.htm", n7))
    );
}

#[test]
fn saga_archon_minion_marks_need_the_saga_class_and_cond_15() {
    let (mut world, _rx) = saga_world(76);
    seed_started(&mut world, PLAYER, Q, 14);
    add_test_npc(
        &mut world,
        NPC_OID + 1,
        21648,
        "Monster",
        70,
        PX + 30,
        PX,
        0,
    );
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 1, PLAYER);
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 0, "cond 14");
    set_quest_cond(&mut world, PLAYER, Q, 15);
    set_class(&mut world, PHOENIX_KNIGHT);
    add_test_npc(
        &mut world,
        NPC_OID + 2,
        21648,
        "Monster",
        70,
        PX + 30,
        PX,
        0,
    );
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 2, PLAYER);
    assert_eq!(
        item_count(&world, PLAYER, HALISHA_MARK),
        0,
        "not the saga's class"
    );
    set_class(&mut world, PALADIN);
    add_test_npc(
        &mut world,
        NPC_OID + 3,
        21648,
        "Monster",
        70,
        PX + 30,
        PX,
        0,
    );
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 3, PLAYER);
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 1);
    // A Halisha (ARCHON_HALISHA_NORM) kill finishes the stage at once.
    add_test_npc(
        &mut world,
        NPC_OID + 4,
        18212,
        "Monster",
        70,
        PX + 30,
        PX,
        0,
    );
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 4, PLAYER);
    assert_eq!(
        (
            quest_cond(&world, PLAYER, Q),
            item_count(&world, PLAYER, I8)
        ),
        (Some(16), 1)
    );
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 0);
}

const HELPER: i32 = 3002;
const HELPER_CLIENT: u32 = 2;
/// Q071 Saga of Eva's Templar, the saga of the Temple Knight.
const OTHER_SAGA: &str = "Q00071_SagaOfEvasTemplar";
const TEMPLE_KNIGHT: i32 = 20;
const OTHER_HALISHA_MARK: i32 = 7486;
const OTHER_I8: i32 = 7393;

/// A second player beside the first, at step `cond` of `quest`.
fn add_helper(world: &mut World, class_id: i32, quest: &str, cond: i32) -> Rx {
    let rx = ingame_player(world, HELPER_CLIENT, HELPER, PX, PX, 0);
    world
        .objects
        .get_component_mut::<Player>(&HELPER)
        .unwrap()
        .class_id = class_id;
    seed_started(world, HELPER, quest, cond);
    rx
}

fn log_out(world: &mut World, client_id: u32) {
    game_loop::net::on_disconnect(world, client_id);
}

fn open_tablet(
    world: &mut World,
    rx: &mut Rx,
    client_id: u32,
    tablet: i32,
    link: &str,
) -> Option<String> {
    drain(rx);
    bypass_from_open_page(world, client_id, &format!("npc_{tablet}_Script {Q}"));
    drain(rx);
    bypass_from_open_page(world, client_id, &format!("Script {Q} {link}"));
    last_html(&drain(rx))
}

fn page_for_helper(file: &str, tablet: i32) -> String {
    page(Q, file, tablet).replace(&format!("P{PLAYER}"), &format!("P{HELPER}"))
}

fn save_vars_of_old_code(world: &mut World, vars: &[(&str, &str)]) {
    let quests = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    let state = quests.0.get_mut(Q).unwrap();
    for (name, value) in vars {
        state.vars.insert(name.to_string(), value.to_string());
    }
}

#[test]
fn saga_fights_locked_by_the_old_code_can_be_started_again() {
    let (mut world, mut rx) = saga_world(76);
    let n7 = npc_at(&mut world, 7, N7);
    let n10 = npc_at(&mut world, 10, N10);

    seed_started(&mut world, PLAYER, Q, 8);
    save_vars_of_old_code(&mut world, &[("spawned", "1")]);
    assert_eq!(
        open_tablet(&mut world, &mut rx, 1, n7, "7-1"),
        Some(page(Q, "7-02.htm", n7))
    );

    set_quest_cond(&mut world, PLAYER, Q, 15);
    add_test_npc(
        &mut world,
        NPC_OID + 100,
        21646,
        "Monster",
        70,
        PX + 30,
        PX,
        0,
    );
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 100, PLAYER);
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 1);

    set_quest_cond(&mut world, PLAYER, Q, 17);
    save_vars_of_old_code(
        &mut world,
        &[
            ("Quest0", "1"),
            ("Quest1", "4"),
            ("Tab", "1"),
            ("Mob_2", "77"),
        ],
    );
    assert_eq!(
        open_tablet(&mut world, &mut rx, 1, n10, "10-1"),
        Some(page(Q, "10-02.htm", n10))
    );
}

#[test]
fn saga_duel_is_for_one_player_at_a_time_and_ends_when_he_is_offline() {
    let (mut world, mut rx) = saga_world(76);
    let mut helper_rx = add_helper(&mut world, PALADIN, Q, 8);
    let n7 = npc_at(&mut world, 7, N7);
    seed_started(&mut world, PLAYER, Q, 8);

    assert_eq!(
        open_tablet(&mut world, &mut rx, 1, n7, "7-1"),
        Some(page(Q, "7-02.htm", n7))
    );
    assert_eq!(
        open_tablet(&mut world, &mut helper_rx, HELPER_CLIENT, n7, "7-1"),
        Some(page_for_helper("7-04.htm", n7))
    );

    log_out(&mut world, 1);
    advance_ticks(&mut world, 3010);
    assert!(
        npcs_of(&mut world, MOB0).is_empty(),
        "the duelist leaves without the player"
    );
    assert_eq!(
        open_tablet(&mut world, &mut helper_rx, HELPER_CLIENT, n7, "7-1"),
        Some(page_for_helper("7-02.htm", n7))
    );
}

#[test]
fn saga_duel_won_by_a_helper_gives_nothing_and_frees_the_tablet() {
    let (mut world, mut rx) = saga_world(76);
    let _helper_rx = add_helper(&mut world, PALADIN, Q, 3);
    let n7 = npc_at(&mut world, 7, N7);
    seed_started(&mut world, PLAYER, Q, 8);

    open_tablet(&mut world, &mut rx, 1, n7, "7-1");
    let duelist = npcs_of(&mut world, MOB0)[0];
    bring_to_player(&mut world, duelist);
    game_loop::npc::npc_do_die(&mut world, duelist, HELPER);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(8));
    assert_eq!(
        open_tablet(&mut world, &mut rx, 1, n7, "7-1"),
        Some(page(Q, "7-02.htm", n7))
    );
}

#[test]
fn saga_duel_and_archon_can_be_won_by_a_party_member() {
    let (mut world, mut rx) = saga_world(76);
    let _helper_rx = add_helper(&mut world, PALADIN, Q, 3);
    make_party(&mut world, &[PLAYER, HELPER], LootRule::FindersKeepers);
    let n7 = npc_at(&mut world, 7, N7);
    seed_started(&mut world, PLAYER, Q, 8);

    open_tablet(&mut world, &mut rx, 1, n7, "7-1");
    let duelist = npcs_of(&mut world, MOB0)[0];
    bring_to_player(&mut world, duelist);
    game_loop::npc::npc_do_die(&mut world, duelist, PLAYER);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(9));

    set_quest_cond(&mut world, PLAYER, Q, 15);
    inventory::add_inventory_item(&mut world, PLAYER, HALISHA_MARK, 700).unwrap();
    add_test_npc(
        &mut world,
        NPC_OID + 100,
        21646,
        "Monster",
        70,
        PX + 30,
        PX,
        0,
    );
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 100, HELPER);
    let archon = npcs_of(&mut world, ARCHON)[0];
    quests::notify_attack(&mut world, HELPER, archon, ARCHON, None, false);
    assert_eq!(npcs_of(&mut world, ARCHON), vec![archon], "others may help");
    game_loop::npc::npc_do_die(&mut world, archon, PLAYER);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(16));
}

#[test]
fn saga_party_with_two_sagas_gets_one_halisha_mark_per_kill() {
    let (mut world, _rx) = saga_world(76);
    let _helper_rx = add_helper(&mut world, TEMPLE_KNIGHT, OTHER_SAGA, 15);
    add_quest_items(
        &mut world,
        &[
            (OTHER_HALISHA_MARK, "Halisha's Mark", true),
            (OTHER_I8, "Amulet", true),
        ],
    );
    make_party(&mut world, &[PLAYER, HELPER], LootRule::FindersKeepers);
    seed_started(&mut world, PLAYER, Q, 15);

    for (kill, picked) in [(1, 0), (2, 1), (3, 1)] {
        add_test_npc(
            &mut world,
            NPC_OID + kill,
            21646,
            "Monster",
            70,
            PX + 30,
            PX,
            0,
        );
        world.force_roll(picked);
        game_loop::npc::npc_do_die(&mut world, NPC_OID + kill, PLAYER);
    }
    assert_eq!(item_count(&world, PLAYER, HALISHA_MARK), 1);
    assert_eq!(item_count(&world, HELPER, OTHER_HALISHA_MARK), 2);

    // An archon of the Four Sepulchers counts for the whole party.
    add_test_npc(
        &mut world,
        NPC_OID + 9,
        18213,
        "Monster",
        70,
        PX + 30,
        PX,
        0,
    );
    game_loop::npc::npc_do_die(&mut world, NPC_OID + 9, PLAYER);
    assert_eq!(
        (
            quest_cond(&world, PLAYER, Q),
            item_count(&world, PLAYER, I8)
        ),
        (Some(16), 1)
    );
    assert_eq!(
        (
            quest_cond(&world, HELPER, OTHER_SAGA),
            item_count(&world, HELPER, OTHER_I8)
        ),
        (Some(16), 1)
    );
}

#[test]
fn saga_last_fight_can_be_repeated_after_a_loss_and_after_a_win_without_talk() {
    let (mut world, mut rx) = saga_world(76);
    let n10 = npc_at(&mut world, 10, N10);
    seed_started(&mut world, PLAYER, Q, 17);

    assert_eq!(
        open_tablet(&mut world, &mut rx, 1, n10, "10-1"),
        Some(page(Q, "10-02.htm", n10))
    );
    advance_ticks(&mut world, 610);
    assert!(npcs_of(&mut world, N4).is_empty() && npcs_of(&mut world, MOB2).is_empty());

    assert_eq!(
        open_tablet(&mut world, &mut rx, 1, n10, "10-1"),
        Some(page(Q, "10-02.htm", n10))
    );
    let attacker = npcs_of(&mut world, MOB2)[0];
    bring_to_player(&mut world, attacker);
    hit_attacker(&mut world, attacker, 16);
    advance_ticks(&mut world, 610);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(17));

    assert_eq!(
        open_tablet(&mut world, &mut rx, 1, n10, "10-1"),
        Some(page(Q, "10-02.htm", n10))
    );
    let defender = npcs_of(&mut world, N4)[0];
    bring_to_player(&mut world, defender);
    assert_eq!(
        chat_with_defender(&mut world, &mut rx, defender),
        Some(page(Q, "4-01.htm", defender)),
        "the earlier win is forgotten"
    );
}

#[test]
fn saga_attacker_and_defender_survive_any_hit() {
    let (mut world, _rx) = saga_world(76);
    for npc_id in [MOB2, N4] {
        let template = crate::data::dist::npcs().get(npc_id).unwrap().clone();
        world.data.npc_data.insert_for_test(template);
        let oid = NPC_OID + npc_id;
        add_test_npc(&mut world, oid, npc_id, "", 70, PX + 20, PX, 0);
        game_loop::combat::npc_receive_damage(&mut world, oid, PLAYER, 1_000_000.0, true);
        let vitals = world
            .objects
            .get_component::<model::components::stats::Vitals>(&oid)
            .unwrap();
        assert_eq!((vitals.cur_hp, vitals.dead), (1.0, false), "npc {npc_id}");
    }
}

/// The 62 NPCs of the last fights, Triol's Pawn of Q025, which leaves at 30 HP, four guards
/// of the Elven Village, the holy artefacts of eight castles, and four others that nobody can
/// attack.
#[test]
fn only_npcs_nobody_has_to_kill_are_undying() {
    const NOT_ATTACKABLE: [i32; 4] = [13003, 13005, 29025, 80000];
    const HOLY_ARTEFACTS: [i32; 8] = [35063, 35105, 35147, 35189, 35233, 35279, 35322, 35323];
    const TRIOLS_PAWN: i32 = 27218;
    const ELVEN_GUARDS: std::ops::RangeInclusive<i32> = 30430..=30433;
    const ATTACKERS: [std::ops::RangeInclusive<i32>; 4] =
        [27254..=27256, 27262..=27265, 27273..=27285, 27302..=27312];
    let undying: Vec<_> = crate::data::dist::npcs()
        .iter()
        .filter(|t| t.undying)
        .collect();
    assert_eq!(
        undying.len(),
        62 + 1 + ELVEN_GUARDS.count() + HOLY_ARTEFACTS.len() + NOT_ATTACKABLE.len()
    );
    for t in undying {
        let is_attacker = t.id == TRIOLS_PAWN || ATTACKERS.iter().any(|ids| ids.contains(&t.id));
        let is_known = is_attacker || HOLY_ARTEFACTS.contains(&t.id);
        assert!(is_known || !t.attackable, "npc {}", t.id);
    }
}

/// Every page the engine serves ships in each of the 31 saga folders, and
/// each data table names its own folder.
#[test]
fn saga_every_quest_ships_the_engine_pages() {
    const PAGES: &[&str] = &[
        "0-01.htm",
        "0-010.htm",
        "0-02.htm",
        "0-03.htm",
        "0-04.htm",
        "0-05.htm",
        "0-06.htm",
        "0-07.htm",
        "0-08.htm",
        "0-09.htm",
        "1-01.htm",
        "1-02.htm",
        "1-03.htm",
        "1-04.htm",
        "1-05.htm",
        "1-06.htm",
        "2-01.htm",
        "2-02.htm",
        "2-03.htm",
        "2-04.htm",
        "2-05.htm",
        "2-06.htm",
        "3-01.htm",
        "3-02.htm",
        "3-03.htm",
        "3-04.htm",
        "3-05.htm",
        "3-06.htm",
        "3-07.htm",
        "3-08.htm",
        "4-01.htm",
        "4-02.htm",
        "4-03.htm",
        "4-04.htm",
        "4-05.htm",
        "4-06.htm",
        "4-07.htm",
        "4-08.htm",
        "4-09.htm",
        "4-010.htm",
        "4-011.htm",
        "5-01.htm",
        "5-02.htm",
        "5-03.htm",
        "6-01.htm",
        "6-02.htm",
        "6-03.htm",
        "6-04.htm",
        "7-01.htm",
        "7-02.htm",
        "7-03.htm",
        "7-04.htm",
        "7-05.htm",
        "7-06.htm",
        "7-07.htm",
        "8-01.htm",
        "8-02.htm",
        "8-03.htm",
        "9-01.htm",
        "9-02.htm",
        "9-03.htm",
        "9-04.htm",
        "10-01.htm",
        "10-02.htm",
        "10-03.htm",
        "10-04.htm",
        "10-05.htm",
        "10-06.htm",
        "10-07.htm",
        "11-01.htm",
        "11-02.htm",
        "11-03.htm",
    ];
    let registry = crate::scripts::build_registry(Vec::new(), Vec::new());
    let mut sagas = 0;
    for id in 70..=100 {
        let script = registry
            .by_id(id)
            .unwrap_or_else(|| panic!("saga {id} registered"));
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
