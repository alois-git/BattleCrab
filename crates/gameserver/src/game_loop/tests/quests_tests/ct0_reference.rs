//! Tests of the CT_0 reference quest ports (Q001, Q037, Q300, Q370, Q401,
//! Q641, Q652) and of the CT_0 quest-framework semantics they rely on
//! (ScriptLink chooser, script timers, item rates, showResult).
//!
//! These are the test patterns `docs/pure-interlude/quest_port_brief.md`
//! points porters at: drive the quest through the real bypasses the CT_0
//! htmls use (`npc_<oid>_Script <Name>` to talk, the bare `Script <Name>
//! <event>` for buttons) and compare the served page with the shipped file.

use super::*;

const DIST_Q: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../dist/game/data/scripts/quests/"
);
const PLAYER: i32 = 3001;

/// The shipped page as the client must receive it.
fn page(quest: &str, file: &str, npc_oid: i32) -> String {
    crate::data::htm_cache::read_htm(format!("{DIST_Q}{quest}/{file}"))
        .unwrap_or_else(|| panic!("missing {quest}/{file}"))
        .replace("%objectId%", &npc_oid.to_string())
        .replace("%playername%", &format!("P{PLAYER}"))
}

fn last_html(pkts: &[Vec<u8>]) -> Option<String> {
    pkts.iter().rev().find_map(|p| decode_npc_html(p))
}

/// Talk to `quest` at `npc_oid` the way the CT_0 chooser link does
/// (`npc_<oid>_Script <Name>`); the served html, if any.
fn talk(world: &mut World, rx: &mut Rx, npc_oid: i32, quest: &str) -> Option<String> {
    drain(rx);
    handle_request_bypass_to_server(
        world,
        1,
        &bypass_body(&format!("npc_{npc_oid}_Script {quest}")),
    );
    last_html(&drain(rx))
}

/// A quest-page button: the bare `Script <Name> <event>` bypass, routed to
/// the last NPC talked to.
fn event(world: &mut World, rx: &mut Rx, quest: &str, ev: &str) -> Option<String> {
    drain(rx);
    handle_request_bypass_to_server(world, 1, &bypass_body(&format!("Script {quest} {ev}")));
    last_html(&drain(rx))
}

type Rx = tokio::sync::mpsc::UnboundedReceiver<bytes::Bytes>;

fn world_with_player(level: i32) -> (World, Rx) {
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = level;
    drain_db(&mut db_rx);
    (world, rx)
}

fn set_class(world: &mut World, class_id: i32) {
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .class_id = class_id;
}

// ---------------------------------------------------------------------------
// Q00001 Letters of Love — plain talk chain
// ---------------------------------------------------------------------------

#[test]
fn q00001_letters_of_love_full_chain() {
    const Q: &str = "Q00001_LettersOfLove";
    let (mut world, mut rx) = world_with_player(2);
    add_quest_items(
        &mut world,
        &[
            (687, "Darin's Letter", true),
            (688, "Roxxy's Kerchief", true),
            (1079, "Darin's Receipt", true),
            (1080, "Baulro's Potion", true),
            (906, "Necklace of Knowledge", false),
        ],
    );
    let (darin, roxxy, baulro) = (NPC_OID, NPC_OID + 1, NPC_OID + 2);
    add_test_npc(&mut world, darin, 30048, "Folk", 5, 50, 0, 0);
    add_test_npc(&mut world, roxxy, 30006, "Folk", 5, 60, 0, 0);
    add_test_npc(&mut world, baulro, 30033, "Folk", 5, 70, 0, 0);

    assert_eq!(talk(&mut world, &mut rx, darin, Q), Some(page(Q, "30048-02.htm", darin)));
    // A page-only button is echoed back as the page.
    assert_eq!(
        event(&mut world, &mut rx, Q, "30048-03.htm"),
        Some(page(Q, "30048-03.htm", darin))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q, "30048-06.htm"),
        Some(page(Q, "30048-06.htm", darin))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(item_count(&world, PLAYER, 687), 1);

    assert_eq!(talk(&mut world, &mut rx, roxxy, Q), Some(page(Q, "30006-01.htm", roxxy)));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    assert_eq!(item_count(&world, PLAYER, 687), 0);
    assert_eq!(item_count(&world, PLAYER, 688), 1);

    assert_eq!(talk(&mut world, &mut rx, darin, Q), Some(page(Q, "30048-08.htm", darin)));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    assert_eq!(talk(&mut world, &mut rx, baulro, Q), Some(page(Q, "30033-01.htm", baulro)));
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));

    drain(&mut rx);
    handle_request_bypass_to_server(&mut world, 1, &bypass_body(&format!("npc_{darin}_Script {Q}")));
    let pkts = drain(&mut rx);
    assert_eq!(last_html(&pkts), Some(page(Q, "30048-10.htm", darin)));
    assert!(sound_names(&pkts).contains(&"ItemSound.quest_finish".to_string()));
    assert_eq!(item_count(&world, PLAYER, 906), 1, "necklace");
    assert_eq!(item_count(&world, PLAYER, 1080), 0);
    assert!(quest_completed(&world, PLAYER, Q), "one-time quest");

    // Completed → `data/html/alreadycompleted.htm`.
    let html = talk(&mut world, &mut rx, darin, Q).unwrap();
    assert!(html.contains("already") || html.contains("completed"), "{html}");
}

#[test]
fn q00001_level_1_is_turned_away_and_cannot_force_the_start() {
    const Q: &str = "Q00001_LettersOfLove";
    let (mut world, mut rx) = world_with_player(1);
    add_test_npc(&mut world, NPC_OID, 30048, "Folk", 5, 50, 0, 0);
    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(page(Q, "30048-01.htm", NPC_OID)));
    event(&mut world, &mut rx, Q, "30048-06.htm");
    assert_eq!(quest_state(&world, PLAYER, Q), Some(model::quest::state::CREATED));
}

// ---------------------------------------------------------------------------
// Q00037 Make Formal Wear — item craft
// ---------------------------------------------------------------------------

#[test]
fn q00037_make_formal_wear_crafts_the_suit() {
    const Q: &str = "Q00037_MakeFormalWear";
    let (mut world, mut rx) = world_with_player(60);
    add_quest_items(
        &mut world,
        &[
            (7076, "Mysterious Cloth", true),
            (7077, "Jewel Box", true),
            (7078, "Sewing Kit", true),
            (7113, "Dress Shoes Box", true),
            (7164, "Signet Ring", true),
            (7160, "Ice Wine", true),
            (7159, "Box of Cookies", true),
            (6408, "Formal Wear", false),
        ],
    );
    let (alexis, leikar, jeremy, mist) = (NPC_OID, NPC_OID + 1, NPC_OID + 2, NPC_OID + 3);
    add_test_npc(&mut world, alexis, 30842, "Folk", 5, 50, 0, 0);
    add_test_npc(&mut world, leikar, 31520, "Folk", 5, 60, 0, 0);
    add_test_npc(&mut world, jeremy, 31521, "Folk", 5, 70, 0, 0);
    add_test_npc(&mut world, mist, 31627, "Folk", 5, 80, 0, 0);

    assert_eq!(talk(&mut world, &mut rx, alexis, Q), Some(page(Q, "30842-0.htm", alexis)));
    event(&mut world, &mut rx, Q, "30842-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));

    assert_eq!(talk(&mut world, &mut rx, leikar, Q), Some(page(Q, "31520-0.htm", leikar)));
    event(&mut world, &mut rx, Q, "31520-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    assert_eq!(item_count(&world, PLAYER, 7164), 1);

    // Jeremy is talked to while the ring is held → 31521-0; the swap button.
    assert_eq!(talk(&mut world, &mut rx, jeremy, Q), Some(page(Q, "31521-0.htm", jeremy)));
    event(&mut world, &mut rx, Q, "31521-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));
    assert_eq!(item_count(&world, PLAYER, 7160), 1);

    talk(&mut world, &mut rx, mist, Q);
    event(&mut world, &mut rx, Q, "31627-1.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(4));

    talk(&mut world, &mut rx, jeremy, Q);
    event(&mut world, &mut rx, Q, "31521-3.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(5));

    talk(&mut world, &mut rx, leikar, Q);
    event(&mut world, &mut rx, Q, "31520-3.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));

    // Without the three ingredients the button shows its page but does nothing.
    event(&mut world, &mut rx, Q, "31520-5.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6), "guard: ingredients missing");
    for item in [7076, 7077, 7078] {
        inventory::add_inventory_item(&mut world, PLAYER, item, 1).unwrap();
    }
    assert_eq!(talk(&mut world, &mut rx, leikar, Q), Some(page(Q, "31520-4.htm", leikar)));
    event(&mut world, &mut rx, Q, "31520-5.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(7));

    inventory::add_inventory_item(&mut world, PLAYER, 7113, 1).unwrap();
    assert_eq!(talk(&mut world, &mut rx, leikar, Q), Some(page(Q, "31520-6.htm", leikar)));
    event(&mut world, &mut rx, Q, "31520-7.htm");
    assert_eq!(item_count(&world, PLAYER, 6408), 1, "formal wear");
    assert_eq!(item_count(&world, PLAYER, 7113), 0);
    assert!(quest_completed(&world, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q00300 Hunting Leto Lizardman — repeatable party collection
// ---------------------------------------------------------------------------

#[test]
fn q00300_party_member_with_the_quest_is_credited_for_the_killers_kill() {
    const Q: &str = "Q00300_HuntingLetoLizardman";
    let (mut world, _rx) = world_with_player(34);
    add_quest_items(&mut world, &[(7139, "Bracelet of Lizardman", true)]);
    let _rx2 = ingame_player(&mut world, 2, 3002, 10, 0, 0);
    make_party(&mut world, &[PLAYER, 3002], LootRule::FindersKeepers);
    {
        let q = world
            .objects
            .get_component_mut::<model::components::social::Quests>(&3002)
            .unwrap();
        let qs = q.0.entry(Q.to_string()).or_default();
        qs.state = model::quest::state::STARTED;
        qs.vars.insert("cond".into(), "1".into());
    }
    // Killer 3001 has no quest; the only candidate is 3002 (one roll for the
    // pick), then the drop roll: 299_999 < 300_000.
    add_test_npc(&mut world, NPC_OID, 20577, "Monster", 36, 30, 0, 0);
    world.force_rolls([0, 299_999]);
    npc::npc_do_die(&mut world, NPC_OID, PLAYER);
    assert_eq!(item_count(&world, 3002, 7139), 1, "member credited");
    assert_eq!(item_count(&world, PLAYER, 7139), 0);

    // 300_000 is not < 300_000.
    add_test_npc(&mut world, NPC_OID + 1, 20577, "Monster", 36, 30, 0, 0);
    world.force_rolls([0, 300_000]);
    npc::npc_do_die(&mut world, NPC_OID + 1, PLAYER);
    assert_eq!(item_count(&world, 3002, 7139), 1);
}

#[test]
fn q00300_sixty_bracelets_then_a_repeatable_turn_in() {
    const Q: &str = "Q00300_HuntingLetoLizardman";
    let (mut world, mut rx) = world_with_player(34);
    add_quest_items(
        &mut world,
        &[(7139, "Bracelet of Lizardman", true), (1867, "Animal Skin", false)],
    );
    add_test_npc(&mut world, NPC_OID, 30126, "Folk", 5, 50, 0, 0);
    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(page(Q, "30126-02.htm", NPC_OID)));
    event(&mut world, &mut rx, Q, "30126-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));

    inventory::add_inventory_item(&mut world, PLAYER, 7139, 59).unwrap();
    // Solo: no pick roll, the drop roll only.
    kill_mob(&mut world, NPC_OID + 10, 20582, 36, 0);
    assert_eq!(item_count(&world, PLAYER, 7139), 60);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2), "60th bracelet → cond 2");

    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(page(Q, "30126-04.htm", NPC_OID)));
    world.force_roll(1); // getRandom(3) == 1 → 50 Animal Skin
    assert_eq!(
        event(&mut world, &mut rx, Q, "30126-05.htm"),
        Some(page(Q, "30126-06.htm", NPC_OID))
    );
    assert_eq!(item_count(&world, PLAYER, 1867), 50);
    assert_eq!(item_count(&world, PLAYER, 7139), 0);
    assert!(quest_of(&world, PLAYER, Q).is_none(), "repeatable exit");
}

// ---------------------------------------------------------------------------
// Q00370 An Elder Sows Seeds — giveItemRandomly + party pickers
// ---------------------------------------------------------------------------

#[test]
fn q00370_give_item_randomly_paths_and_the_chapter_turn_in() {
    const Q: &str = "Q00370_AnElderSowsSeeds";
    let (mut world, mut rx) = world_with_player(28);
    add_quest_items(
        &mut world,
        &[
            (5916, "Spellbook Page", true),
            (5917, "Chapter of Fire", true),
            (5918, "Chapter of Water", true),
            (5919, "Chapter of Wind", true),
            (5920, "Chapter of Earth", true),
        ],
    );
    add_test_npc(&mut world, NPC_OID, 30612, "Folk", 5, 50, 0, 0);
    talk(&mut world, &mut rx, NPC_OID, Q);
    event(&mut world, &mut rx, Q, "30612-3.htm");
    assert!(quest_started(&world, PLAYER, Q));

    // Ant patrol: `giveItemRandomly(…, 0.101)` — 0.1 ≤ 0.101 drops, 0.2 does not.
    kill_mob(&mut world, NPC_OID + 10, 20084, 30, 100_000);
    assert_eq!(item_count(&world, PLAYER, 5916), 1);
    kill_mob(&mut world, NPC_OID + 11, 20084, 30, 200_000);
    assert_eq!(item_count(&world, PLAYER, 5916), 1);

    // Noble ant leader: `getRandom(100) < 22`, then the lucky looter
    // (solo: the player) gets `giveItemRandomly(…, 1.0)`.
    add_test_npc(&mut world, NPC_OID + 12, 20090, "Monster", 30, 30, 0, 0);
    world.force_rolls([21, 999_999]);
    npc::npc_do_die(&mut world, NPC_OID + 12, PLAYER);
    assert_eq!(item_count(&world, PLAYER, 5916), 2);
    kill_mob(&mut world, NPC_OID + 13, 20090, 30, 22);
    assert_eq!(item_count(&world, PLAYER, 5916), 2, "22 is not < 22");

    // CT_0 `QuestItemDropAmountMultiplier` scales the amount (no chance rate).
    world.cfg.rates.quest_item_drop_amount_multiplier = 3.0;
    kill_mob(&mut world, NPC_OID + 14, 20084, 30, 0);
    assert_eq!(item_count(&world, PLAYER, 5916), 5);
    world.cfg.rates.quest_item_drop_amount_multiplier = 1.0;

    for item in [5917, 5918, 5919, 5920] {
        inventory::add_inventory_item(&mut world, PLAYER, item, 1).unwrap();
    }
    let adena = item_count(&world, PLAYER, 57);
    assert_eq!(
        event(&mut world, &mut rx, Q, "30612-6.htm"),
        Some(page(Q, "30612-8.htm", NPC_OID))
    );
    assert_eq!(item_count(&world, PLAYER, 57), adena + 3600);
    assert_eq!(item_count(&world, PLAYER, 5917), 0);

    event(&mut world, &mut rx, Q, "30612-9.htm");
    assert!(quest_of(&world, PLAYER, Q).is_none(), "quit is a repeatable exit");
}

// ---------------------------------------------------------------------------
// Q00401 Path to a Warrior — class-change test
// ---------------------------------------------------------------------------

#[test]
fn q00401_class_and_level_gates() {
    const Q: &str = "Q00401_PathOfTheWarrior";
    let (mut world, mut rx) = world_with_player(19);
    add_test_npc(&mut world, NPC_OID, 30010, "Folk", 5, 50, 0, 0);
    for (class, level, expect) in [
        (1, 19, "30010-03.htm"),  // already a Warrior
        (10, 19, "30010-02b.htm"), // not a Fighter
        (0, 18, "30010-02.htm"),  // too low
        (0, 19, "30010-05.htm"),
    ] {
        set_class(&mut world, class);
        world.objects.get_component_mut::<Player>(&PLAYER).unwrap().level = level;
        assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(page(Q, "30010-01.htm", NPC_OID)));
        assert_eq!(
            event(&mut world, &mut rx, Q, "30010-05.htm"),
            Some(page(Q, expect, NPC_OID)),
            "class {class} level {level}"
        );
    }
}

#[test]
fn q00401_spider_legs_need_the_sword_in_hand_and_the_medallion_ends_it() {
    const Q: &str = "Q00401_PathOfTheWarrior";
    let (mut world, mut rx) = world_with_player(19);
    set_class(&mut world, 0);
    add_quest_items(
        &mut world,
        &[
            (1138, "Auron's Letter", true),
            (1142, "Rusted Bronze Sword", true),
            (1144, "Poison Spider's Leg", true),
            (1145, "Medallion of Warrior", true),
        ],
    );
    add_test_npc(&mut world, NPC_OID, 30010, "Folk", 5, 50, 0, 0);
    talk(&mut world, &mut rx, NPC_OID, Q);
    event(&mut world, &mut rx, Q, "30010-06.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(item_count(&world, PLAYER, 1138), 1, "Auron's letter");

    set_quest_cond(&mut world, PLAYER, Q, 5);
    // Unarmed: nothing.
    kill_mob(&mut world, NPC_OID + 10, 20038, 15, 0);
    assert_eq!(item_count(&world, PLAYER, 1144), 0);
    // With the third sword in the right hand: every kill pays.
    equip_weapon_row(&mut world, PLAYER, 1142);
    let mut kill = mob_killer(NPC_OID + 20, 15, PLAYER, 30, 0);
    for _ in 0..20 {
        kill(&mut world, 20043);
    }
    assert_eq!(item_count(&world, PLAYER, 1144), 20);
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(6));

    drain(&mut rx);
    handle_request_bypass_to_server(&mut world, 1, &bypass_body(&format!("npc_{NPC_OID}_Script {Q}")));
    let pkts = drain(&mut rx);
    assert_eq!(last_html(&pkts), Some(page(Q, "30010-13.htm", NPC_OID)));
    assert_eq!(item_count(&world, PLAYER, 1145), 1, "medallion");
    assert_eq!(item_count(&world, PLAYER, 1144), 0);
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::SOCIAL_ACTION),
        "victory pose"
    );
    assert!(quest_of(&world, PLAYER, Q).is_none(), "CT_0 exits 401 repeatable");
}

// ---------------------------------------------------------------------------
// Q00641 Attack Sailren — another quest as a gate, NPC visual cast
// ---------------------------------------------------------------------------

#[test]
fn q00641_gate_on_q126_and_the_gazkh_turn_in() {
    const Q: &str = "Q00641_AttackSailren";
    let (mut world, mut rx) = world_with_player(77);
    add_quest_items(
        &mut world,
        &[(8782, "Gazkh Fragment", true), (8784, "Gazkh", true)],
    );
    add_test_npc(&mut world, NPC_OID, 32109, "Folk", 5, 50, 0, 0);

    // A button with no state at all shows nothing (Java returns null).
    talk(&mut world, &mut rx, NPC_OID, "Q00001_LettersOfLove"); // sets the last NPC only
    assert_eq!(event(&mut world, &mut rx, Q, "32109-5.htm"), None);

    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(page(Q, "32109-2.htm", NPC_OID)));
    world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap()
        .0
        .entry("Q00126_TheNameOfEvil2".into())
        .or_default()
        .state = model::quest::state::COMPLETED;
    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(page(Q, "32109-1.htm", NPC_OID)));
    event(&mut world, &mut rx, Q, "32109-5.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));

    // Too few fragments: back to cond 1, page 6.
    assert_eq!(
        event(&mut world, &mut rx, Q, "32109-8.htm"),
        Some(page(Q, "32109-6.htm", NPC_OID))
    );

    inventory::add_inventory_item(&mut world, PLAYER, 8782, 29).unwrap();
    kill_mob(&mut world, NPC_OID + 10, 22196, 75, 4); // 4 < 5
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));

    drain(&mut rx);
    handle_request_bypass_to_server(&mut world, 1, &bypass_body(&format!("Script {Q} 32109-8.htm")));
    let pkts = drain(&mut rx);
    assert_eq!(last_html(&pkts), Some(page(Q, "32109-8.htm", NPC_OID)));
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::MAGIC_SKILL_USE),
        "the statue's 5089 cast"
    );
    assert_eq!(item_count(&world, PLAYER, 8784), 1);
    assert_eq!(item_count(&world, PLAYER, 8782), 0);
    assert!(quest_of(&world, PLAYER, Q).is_none());
}

// ---------------------------------------------------------------------------
// Q00652 An Aged Ex-Adventurer — on_load spawn, script timer, script state
// ---------------------------------------------------------------------------

#[test]
fn q00652_load_spawn_and_timer_relocation() {
    const Q: &str = "Q00652_AnAgedExAdventurer";
    const TANTAN: i32 = 32012;
    let (mut world, mut rx) = world_with_player(46);
    register_npc(&mut world, TANTAN, "Folk", 70);
    add_quest_items(&mut world, &[(1464, "Soulshot: C-grade", false)]);

    quests::notify_load(&mut world);
    let spawned = npcs_of(&mut world, TANTAN);
    assert_eq!(spawned.len(), 1, "the constructor's addSpawn");
    assert_eq!(
        crate::game_loop::space::position::pos_of(&world, spawned[0]),
        Some((78355, -1325, -3659))
    );

    // Talk to a Tantan next to the player (the boot copy is far away).
    let tantan = NPC_OID;
    add_test_npc(&mut world, tantan, TANTAN, "Folk", 70, 50, 0, 0);
    assert_eq!(talk(&mut world, &mut rx, tantan, Q), Some(page(Q, "32012-01.htm", tantan)));

    // No soulshots: 02a. `exitQuest(true)` on a never-started state is a
    // no-op in CT_0 (`if (!isStarted()) return;`), so it stays CREATED.
    assert_eq!(
        event(&mut world, &mut rx, Q, "32012-02.htm"),
        Some(page(Q, "32012-02a.htm", tantan))
    );
    assert_eq!(quest_state(&world, PLAYER, Q), Some(model::quest::state::CREATED));

    inventory::add_inventory_item(&mut world, PLAYER, 1464, 100).unwrap();
    talk(&mut world, &mut rx, tantan, Q);
    event(&mut world, &mut rx, Q, "32012-02.htm");
    assert!(quest_started(&world, PLAYER, Q));
    assert_eq!(item_count(&world, PLAYER, 1464), 0);
    assert!(world.script_timers.contains_key(&(Q, "apparition_npc".to_string(), tantan, PLAYER)));

    world.clear_forced_rolls();
    advance_ticks(&mut world, 61);
    assert!(
        !world.objects.has_component::<model::npc::Npc>(&tantan),
        "the talked-to Tantan was deleted"
    );
    let all = npcs_of(&mut world, TANTAN);
    let relocated: Vec<_> = all
        .iter()
        .filter_map(|&o| crate::game_loop::space::position::pos_of(&world, o))
        .filter(|&p| p != (78355, -1325, -3659))
        .collect();
    assert_eq!(relocated.len(), 1, "respawned at a spot other than index 0: {all:?}");
    assert!(world.script_timers.is_empty(), "one-shot released");
}

#[test]
fn q00652_sara_pays_out_and_the_quest_repeats() {
    const Q: &str = "Q00652_AnAgedExAdventurer";
    let (mut world, mut rx) = world_with_player(46);
    add_quest_items(&mut world, &[(956, "Enchant Armor (D)", false)]);
    add_test_npc(&mut world, NPC_OID, 30180, "Folk", 5, 50, 0, 0);
    {
        let q = world
            .objects
            .get_component_mut::<model::components::social::Quests>(&PLAYER)
            .unwrap();
        let qs = q.0.entry(Q.to_string()).or_default();
        qs.state = model::quest::state::STARTED;
        qs.vars.insert("cond".into(), "1".into());
    }
    let adena = item_count(&world, PLAYER, 57);
    world.force_roll(10); // < 50
    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q), Some(page(Q, "30180-01.htm", NPC_OID)));
    assert_eq!(item_count(&world, PLAYER, 57), adena + 5026);
    assert_eq!(item_count(&world, PLAYER, 956), 1);
    assert!(quest_of(&world, PLAYER, Q).is_none());
}

// ---------------------------------------------------------------------------
// Framework: CT_0 semantics the ports rely on
// ---------------------------------------------------------------------------

/// CT_0 `ScriptLink.showQuestChooseWindow`: text links labelled with the
/// quest description and the state suffix.
#[test]
fn ct0_chooser_lists_descriptions_with_state_suffixes() {
    let (mut world, mut rx) = world_with_player(60);
    // Sara (30180) talks for Q652 only; give her a second option by having
    // Q652 started — talk npcs with a state + start npcs.
    add_test_npc(&mut world, NPC_OID, 31520, "Folk", 5, 50, 0, 0); // Leikar: Q037 talk
    {
        let q = world
            .objects
            .get_component_mut::<model::components::social::Quests>(&PLAYER)
            .unwrap();
        let qs = q.0.entry("Q00037_MakeFormalWear".to_string()).or_default();
        qs.state = model::quest::state::STARTED;
        qs.vars.insert("cond".into(), "1".into());
    }
    let registry = world.quests.clone();
    let options: Vec<_> = registry
        .start_quests(31520)
        .into_iter()
        .chain(registry.talk_quests(31520).into_iter().filter(|q| q.name() == "Q00037_MakeFormalWear"))
        .filter(|q| q.id() > 0)
        .map(|q| q.name())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    drain(&mut rx);
    handle_request_bypass_to_server(&mut world, 1, &bypass_body(&format!("npc_{NPC_OID}_Quest")));
    let html = last_html(&drain(&mut rx)).unwrap();
    if options.len() > 1 {
        assert!(
            html.contains(&format!(
                "<a action=\"bypass npc_{NPC_OID}_Script Q00037_MakeFormalWear\">[Make Formal Wear (In Progress)]</a><br>"
            )),
            "{html}"
        );
    } else {
        // Only Q037 → straight into its talk.
        assert_eq!(html, page("Q00037_MakeFormalWear", "31520-0.htm", NPC_OID));
    }
}

/// `showResult`: a result that is neither a file nor `<html…>` is
/// `player.sendMessage`.
#[test]
fn plain_text_results_are_sent_as_messages() {
    let (mut world, mut rx) = world_with_player(10);
    add_test_npc(&mut world, NPC_OID, 30048, "Folk", 5, 50, 0, 0);
    talk(&mut world, &mut rx, NPC_OID, "Q00001_LettersOfLove");
    drain(&mut rx);
    // Q001 echoes any event.
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("Script Q00001_LettersOfLove hello there"),
    );
    let pkts = drain(&mut rx);
    assert!(
        pkts.iter()
            .filter_map(|p| sysmsg_text(p))
            .any(|t| t == "hello there"),
        "sendMessage"
    );
}

/// An echoed event can't climb out of the quest's html folder.
#[test]
fn echoed_page_names_cannot_escape_the_quest_folder() {
    let (mut world, mut rx) = world_with_player(10);
    add_test_npc(&mut world, NPC_OID, 30048, "Folk", 5, 50, 0, 0);
    talk(&mut world, &mut rx, NPC_OID, "Q00001_LettersOfLove");
    assert_eq!(
        event(&mut world, &mut rx, "Q00001_LettersOfLove", "../Q00002_WhatWomenWant/30223-01.htm"),
        None
    );
}

/// CT_0 `giveItems`: quest items × `QuestItemDropAmountMultiplier`, others
/// untouched; `rewardItems` with `UseQuestRewardMultipliers` scales by the
/// EtcItem type and leaves non-Etc items alone.
#[test]
fn give_and_reward_item_rates() {
    let (mut world, mut rx) = world_with_player(2);
    add_quest_items(&mut world, &[(687, "Darin's Letter", true)]);
    add_test_npc(&mut world, NPC_OID, 30048, "Folk", 5, 50, 0, 0);
    world.cfg.rates.quest_item_drop_amount_multiplier = 2.0;
    talk(&mut world, &mut rx, NPC_OID, "Q00001_LettersOfLove");
    event(&mut world, &mut rx, "Q00001_LettersOfLove", "30048-06.htm");
    assert_eq!(item_count(&world, PLAYER, 687), 2, "quest item × 2");

    let registry = world.quests.clone();
    let script = registry.by_name("Q00001_LettersOfLove").unwrap();
    world.data.item_data.insert_for_test(crate::data::item_data::template::ItemTemplate {
        item_id: 90001,
        name: "Test Potion".into(),
        kind: crate::data::item_data::kinds::ItemKind::Etc,
        etc_item_type: crate::data::item_data::kinds::EtcItemType::Potion,
        is_stackable: true,
        ..crate::data::item_data::template::ItemTemplate::for_test()
    });
    world.cfg.rates.use_quest_reward_multipliers = true;
    world.cfg.rates.rate_quest_reward_potion = 3.0;
    world.cfg.rates.rate_quest_reward = 5.0;
    let mut ctx = quests::QuestCtx::new_for_test(&mut world, 1, PLAYER, NPC_OID, script);
    ctx.reward_items(90001, 2);
    assert_eq!(item_count(&world, PLAYER, 90001), 6, "potion × 3");
}

/// CT_0 script timers: a duplicate start is refused, cancel stops it, and a
/// timer bound to a vanished NPC is dropped instead of fired.
#[test]
fn script_timers_dedup_cancel_and_npc_binding() {
    const Q: &str = "Q00652_AnAgedExAdventurer";
    let (mut world, _rx) = world_with_player(46);
    add_test_npc(&mut world, NPC_OID, 32012, "Folk", 70, 50, 0, 0);
    let script = world.quests.by_name(Q).unwrap();
    let key = (Q, "apparition_npc".to_string(), NPC_OID, PLAYER);
    {
        let mut ctx = quests::QuestCtx::new_for_test(&mut world, 1, PLAYER, NPC_OID, script.clone());
        ctx.start_script_timer("apparition_npc", 1000, NPC_OID, PLAYER, false);
        ctx.start_script_timer("apparition_npc", 50, NPC_OID, PLAYER, false);
        assert!(ctx.has_script_timer("apparition_npc", NPC_OID, PLAYER));
        ctx.cancel_script_timer("apparition_npc", NPC_OID, PLAYER);
        assert!(!ctx.has_script_timer("apparition_npc", NPC_OID, PLAYER));
        ctx.start_script_timer("apparition_npc", 1000, NPC_OID, PLAYER, false);
    }
    assert!(world.script_timers.contains_key(&key));
    // The NPC goes away before the timer fires: no relocation spawn.
    crate::game_loop::npc::despawn_npc_by_oid(&mut world, NPC_OID);
    advance_ticks(&mut world, 12);
    assert!(world.script_timers.is_empty());
    assert!(npcs_of(&mut world, 32012).is_empty(), "nothing fired");
}
