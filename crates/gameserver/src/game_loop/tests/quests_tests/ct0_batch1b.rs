//! CT_0 quest batch 1 tests (part b): Q021–Q025 (the Forest of the Dead
//! story chain: spawns, script timers, NPC chat) and Q027–Q031.

use super::*;
use crate::model::quest::state;

// ---------------------------------------------------------------------------
// Local helpers
// ---------------------------------------------------------------------------

/// Give `player` a COMPLETED `quest` (an earlier link of a chain).
fn seed_completed(world: &mut World, quest: &str) {
    let q = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    q.0.entry(quest.to_string()).or_default().state = state::COMPLETED;
}

/// Set a quest variable on the test player's `quest`.
fn seed_var(world: &mut World, quest: &str, var: &str, value: &str) {
    let q = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    q.0.get_mut(quest)
        .unwrap()
        .vars
        .insert(var.to_string(), value.to_string());
}

/// `getNoQuestMsg(player)` as served.
fn no_quest(world: &World) -> String {
    crate::data::htm_cache::read_htm_for(
        world,
        PLAYER,
        format!("{}data/html/noquest.htm", world.data.root),
    )
    .unwrap()
}

/// `getAlreadyCompletedMsg(player)` as served.
fn already_completed(world: &World) -> String {
    crate::data::htm_cache::read_htm_for(
        world,
        PLAYER,
        format!("{}data/html/alreadycompleted.htm", world.data.root),
    )
    .unwrap()
}

fn set_level(world: &mut World, level: i32) {
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().level = level;
}

/// Put an (already spawned) NPC next to the test player so it can be talked to.
fn move_next_to_player(world: &mut World, oid: i32) {
    let p = world.objects.get_component_mut::<Position>(&oid).unwrap();
    p.x = 60;
    p.y = 0;
    p.z = 0;
}

fn pos(world: &World, oid: i32) -> Option<(i32, i32, i32)> {
    crate::game_loop::space::position::pos_of(world, oid)
}

fn has_timer(world: &World, quest: &'static str, name: &str, npc: i32, player: i32) -> bool {
    world
        .script_timers
        .contains_key(&(quest, name.to_string(), npc, player))
}

fn script_value(world: &World, oid: i32) -> i32 {
    world
        .objects
        .get_component::<model::npc::Npc>(&oid)
        .map_or(0, |n| n.script_value)
}

/// The texts of the `NpcSay` packets in `pkts` (opcode, objId, chat type,
/// npc id, then the UTF-16 string).
fn npc_says(pkts: &[Vec<u8>]) -> Vec<String> {
    pkts.iter()
        .filter(|p| p.first() == Some(&crate::network::server_packets::opcodes::NPC_SAY))
        .map(|p| {
            let units: Vec<u16> = p[13..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c))
                .take_while(|&u| u != 0)
                .collect();
            String::from_utf16_lossy(&units)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Q00021 Hidden Truth
// ---------------------------------------------------------------------------

const Q21: &str = "Q00021_HiddenTruth";

/// Q021 keeps its Duke and Page in process-wide statics, as Java does, so its
/// tests must not run at the same time on parallel test threads.
static Q21_STATICS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock_q21_statics() -> std::sync::MutexGuard<'static, ()> {
    Q21_STATICS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[test]
fn q00021_level_gate_and_start() {
    let _q21_statics = lock_q21_statics();
    let (mut world, mut rx) = world_with_player(62);
    add_test_npc(&mut world, NPC_OID, 31522, "Folk", 70, 50, 0, 0);
    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q21), Some(page(Q21, "31522-03.htm", NPC_OID)));
    // The accept button is refused below level 63 (the page still shows).
    event(&mut world, &mut rx, Q21, "31522-02.htm");
    assert!(!quest_started(&world, PLAYER, Q21));

    set_level(&mut world, 63);
    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q21), Some(page(Q21, "31522-01.htm", NPC_OID)));
    assert_eq!(
        event(&mut world, &mut rx, Q21, "31522-02.htm"),
        Some(page(Q21, "31522-02.htm", NPC_OID))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(1));
    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q21), Some(page(Q21, "31522-05.htm", NPC_OID)));
}

/// Tombstone → the Duke rises (one for the server, despawn timer); Duke →
/// the Page spawns and walks its eight timed legs, then asks for the
/// bookcase; the bookshelf removes both and their timers.
#[test]
fn q00021_duke_page_walk_and_bookshelf() {
    let _q21_statics = lock_q21_statics();
    const TOMBSTONE: i32 = 31523;
    const DUKE: i32 = 31524;
    const PAGE: i32 = 31525;
    const BOOKSHELF: i32 = 31526;
    let (mut world, mut rx) = world_with_player(63);
    register_npc(&mut world, DUKE, "Folk", 70);
    register_npc(&mut world, PAGE, "Folk", 70);
    add_test_npc(&mut world, NPC_OID, TOMBSTONE, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, NPC_OID + 1, BOOKSHELF, "Folk", 70, 50, 20, 0);
    seed_started(&mut world, PLAYER, Q21, 1);

    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q21), Some(page(Q21, "31523-01.htm", NPC_OID)));
    event(&mut world, &mut rx, Q21, "31523-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(2));
    let dukes = npcs_of(&mut world, DUKE);
    assert_eq!(dukes.len(), 1);
    let duke = dukes[0];
    assert_eq!(pos(&world, duke), Some((51432, -54570, -3136)));
    assert!(has_timer(&world, Q21, "dukeDespawn", duke, PLAYER));

    // Cond 2: the tombstone re-calls the Duke only when there is none.
    assert_eq!(talk(&mut world, &mut rx, NPC_OID, Q21), Some(page(Q21, "31523-04.htm", NPC_OID)));
    assert_eq!(npcs_of(&mut world, DUKE).len(), 1);

    move_next_to_player(&mut world, duke);
    assert_eq!(talk(&mut world, &mut rx, duke, Q21), Some(page(Q21, "31524-01.htm", duke)));
    event(&mut world, &mut rx, Q21, "31524-06.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(3));
    let pages = npcs_of(&mut world, PAGE);
    assert_eq!(pages.len(), 1);
    let pg = pages[0];
    assert_eq!(pos(&world, pg), Some((51608, -54520, -3168)));
    assert!(has_timer(&world, Q21, "1", pg, PLAYER));
    assert!(has_timer(&world, Q21, "pageDespawn", pg, PLAYER));

    // The Duke at cond 3 sends the player to the (single) Page.
    assert_eq!(talk(&mut world, &mut rx, duke, Q21), Some(page(Q21, "31524-07.htm", duke)));
    assert_eq!(npcs_of(&mut world, PAGE).len(), 1);

    // The bookshelf is not ready before the walk ends.
    assert_eq!(talk(&mut world, &mut rx, NPC_OID + 1, Q21), Some(no_quest(&world)));

    // Timers 1..8: 4 + 3 + 6 + 7 + 9 + 16 + 8 + 5 = 58 s.
    advance_ticks(&mut world, 40);
    assert!(has_timer(&world, Q21, "2", pg, PLAYER), "leg 1 armed leg 2");
    advance_ticks(&mut world, 579 - 40);
    assert_eq!(quest_var_int(&world, PLAYER, Q21, "end_walk"), 0);
    advance_ticks(&mut world, 2);
    assert_eq!(quest_var_int(&world, PLAYER, Q21, "end_walk"), 1);
    assert!(has_timer(&world, Q21, "9", pg, PLAYER));

    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID + 1, Q21),
        Some(page(Q21, "31526-01.htm", NPC_OID + 1))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(5));
    assert!(npcs_of(&mut world, PAGE).is_empty());
    assert!(npcs_of(&mut world, DUKE).is_empty());
    assert!(world.script_timers.is_empty(), "9, pageDespawn and dukeDespawn cancelled");
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID + 1, Q21),
        Some(page(Q21, "31526-10.htm", NPC_OID + 1))
    );
}

/// The Page walk's chat: the greeting on spawn and the bookcase line.
#[test]
fn q00021_page_chat() {
    let _q21_statics = lock_q21_statics();
    const PAGE: i32 = 31525;
    // Stand where the Page spawns, so its chat reaches the player.
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let mut rx = ingame_player(&mut world, 1, PLAYER, 51608, -54420, -3168);
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().level = 63;
    drain_db(&mut db_rx);
    register_npc(&mut world, 31524, "Folk", 70);
    register_npc(&mut world, PAGE, "Folk", 70);
    add_test_npc(&mut world, NPC_OID, 31524, "Folk", 70, 51608, -54400, -3168);
    seed_started(&mut world, PLAYER, Q21, 2);
    talk(&mut world, &mut rx, NPC_OID, Q21);
    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, &format!("Script {Q21} 31524-06.htm"));
    let says = npc_says(&drain(&mut rx));
    assert!(
        says.contains(&format!("My master has instructed me to be your guide, P{PLAYER}.")),
        "{says:?}"
    );
    advance_ticks(&mut world, 41); // timer "1" (4 s)
    let says = npc_says(&drain(&mut rx));
    assert!(says.contains(&"Follow me...".to_string()), "{says:?}");
}

#[test]
fn q00021_bishops_then_innocentin_complete() {
    let _q21_statics = lock_q21_statics();
    let (mut world, mut rx) = world_with_player(63);
    add_quest_items(
        &mut world,
        &[(7140, "Cross of Einhasad", true), (7141, "Cross of Einhasad", true)],
    );
    let (agripel, benedict, dominic, innocentin) = (NPC_OID, NPC_OID + 1, NPC_OID + 2, NPC_OID + 3);
    add_test_npc(&mut world, agripel, 31348, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, benedict, 31349, "Folk", 70, 50, 10, 0);
    add_test_npc(&mut world, dominic, 31350, "Folk", 70, 50, 20, 0);
    add_test_npc(&mut world, innocentin, 31328, "Folk", 70, 50, 30, 0);
    add_test_npc(&mut world, NPC_OID + 4, 31526, "Folk", 70, 50, 40, 0);
    seed_started(&mut world, PLAYER, Q21, 5);

    talk(&mut world, &mut rx, NPC_OID + 4, Q21);
    assert_eq!(
        event(&mut world, &mut rx, Q21, "31526-14.htm"),
        Some(page(Q21, "31526-14.htm", NPC_OID + 4))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(6));
    assert_eq!(item_count(&world, PLAYER, 7140), 1);

    // Innocentin waits for the three priests.
    assert_ne!(
        talk(&mut world, &mut rx, innocentin, Q21),
        Some(page(Q21, "31328-01.htm", innocentin))
    );
    assert_eq!(talk(&mut world, &mut rx, agripel, Q21), Some(page(Q21, "31348-01.htm", agripel)));
    assert_eq!(quest_var_int(&world, PLAYER, Q21, "31348"), 1);
    assert_eq!(talk(&mut world, &mut rx, benedict, Q21), Some(page(Q21, "31349-01.htm", benedict)));
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(6));
    assert_eq!(talk(&mut world, &mut rx, dominic, Q21), Some(page(Q21, "31350-01.htm", dominic)));
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(7));

    assert_eq!(
        talk(&mut world, &mut rx, innocentin, Q21),
        Some(page(Q21, "31328-01.htm", innocentin))
    );
    // Fixed CT_0 bug: the page Innocentin offers at cond 7 completes the
    // quest (Java checked cond 6, which made Q021 uncompletable).
    assert_eq!(
        event(&mut world, &mut rx, Q21, "31328-05.htm"),
        Some(page(Q21, "31328-05.htm", innocentin))
    );
    assert!(quest_completed(&world, PLAYER, Q21));
    assert_eq!(item_count(&world, PLAYER, 7140), 0);
    assert_eq!(item_count(&world, PLAYER, 7141), 1);
    assert_eq!(
        talk(&mut world, &mut rx, innocentin, Q21),
        Some(page(Q21, "31328-06.htm", innocentin))
    );
}

// ---------------------------------------------------------------------------
// Q00022 Tragedy in von Hellmann Forest
// ---------------------------------------------------------------------------

const Q22: &str = "Q00022_TragedyInVonHellmannForest";

fn q22_items(world: &mut World) {
    add_quest_items(
        world,
        &[
            (7141, "Cross of Einhasad", true),
            (7142, "Lost Skull of Elf", true),
            (7143, "Letter of Innocentin", true),
            (7144, "Jewel of Adventurer", true),
            (7145, "Jewel of Adventurer", true),
            (7146, "Sealed Report Box", true),
            (7147, "Report Box", true),
        ],
    );
}

#[test]
fn q00022_start_gate_and_cross() {
    let (mut world, mut rx) = world_with_player(63);
    q22_items(&mut world);
    let (tifaren, innocentin) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, tifaren, 31334, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, innocentin, 31328, "Folk", 70, 50, 20, 0);

    assert_eq!(talk(&mut world, &mut rx, tifaren, Q22), Some(page(Q22, "31334-01.htm", tifaren)));
    // Q021 not done → 03.
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31334-02.htm"),
        Some(page(Q22, "31334-03.htm", tifaren))
    );
    seed_completed(&mut world, Q21);
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31334-02.htm"),
        Some(page(Q22, "31334-02.htm", tifaren))
    );
    // An unknown event shows nothing (htmltext starts null).
    assert_eq!(event(&mut world, &mut rx, Q22, "31334-99.htm"), None);
    event(&mut world, &mut rx, Q22, "31334-04.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(1));

    // No cross → cond 2, Innocentin hands one out (cond 3).
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31334-07.htm"),
        Some(page(Q22, "31334-07.htm", tifaren))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, innocentin, Q22),
        Some(page(Q22, "31328-01.htm", innocentin))
    );
    assert_eq!(item_count(&world, PLAYER, 7141), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(3));
    talk(&mut world, &mut rx, tifaren, Q22);
    event(&mut world, &mut rx, Q22, "31334-08.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(4));
}

#[test]
fn q00022_skull_drop_chance() {
    let (mut world, _rx) = world_with_player(63);
    q22_items(&mut world);
    seed_started(&mut world, PLAYER, Q22, 4);
    inventory::add_inventory_item(&mut world, PLAYER, 7141, 1).unwrap();
    kill_mob(&mut world, NPC_OID, 21553, 60, 10); // getRandom(100) < 10 fails
    assert_eq!(item_count(&world, PLAYER, 7142), 0);
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(4));
    kill_mob(&mut world, NPC_OID + 1, 21561, 60, 9);
    assert_eq!(item_count(&world, PLAYER, 7142), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(5));
}

/// The priest's ghost: one summoner at a time (`_tifarenOwner`), bound to
/// the player by its script value, released by its despawn timer.
#[test]
fn q00022_ghost_of_priest_owner_and_despawn() {
    const GHOST: i32 = 31528;
    let (mut world, mut rx) = world_with_player(63);
    q22_items(&mut world);
    register_npc(&mut world, GHOST, "Folk", 70);
    let tifaren = NPC_OID;
    add_test_npc(&mut world, tifaren, 31334, "Folk", 70, 50, 0, 0);
    seed_started(&mut world, PLAYER, Q22, 5);
    inventory::add_inventory_item(&mut world, PLAYER, 7141, 1).unwrap();
    inventory::add_inventory_item(&mut world, PLAYER, 7142, 1).unwrap();

    assert_eq!(talk(&mut world, &mut rx, tifaren, Q22), Some(page(Q22, "31334-10.htm", tifaren)));
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31334-13.htm"),
        Some(page(Q22, "31334-13.htm", tifaren))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(7));
    assert_eq!(item_count(&world, PLAYER, 7142), 0);
    let ghosts = npcs_of(&mut world, GHOST);
    assert_eq!(ghosts.len(), 1);
    let ghost = ghosts[0];
    let (gx, gy, _) = pos(&world, ghost).unwrap();
    assert!((gx - 38354).abs() <= 100 && (gy + 49777).abs() <= 100, "random offset spawn");
    assert_eq!(script_value(&world, ghost), PLAYER);
    assert!(has_timer(&world, Q22, "DESPAWN_GHOST2", ghost, PLAYER));
    // The owner is this player.
    assert_eq!(talk(&mut world, &mut rx, tifaren, Q22), Some(page(Q22, "31334-15.htm", tifaren)));
    // A second call while owned → 14, cond 6.
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31334-13.htm"),
        Some(page(Q22, "31334-14.htm", tifaren))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(6));

    move_next_to_player(&mut world, ghost);
    assert_eq!(talk(&mut world, &mut rx, ghost, Q22), Some(page(Q22, "31528-01.htm", ghost)));
    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, &format!("Script {Q22} 31528-04.htm"));
    assert!(sound_names(&drain(&mut rx)).contains(&"ItemSound.quest_accept".to_string()));
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31528-08.htm"),
        Some(page(Q22, "31528-08.htm", ghost))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(8));
    assert_eq!(script_value(&world, ghost), 0);
    // The ghost no longer knows the player.
    assert_eq!(talk(&mut world, &mut rx, ghost, Q22), Some(page(Q22, "31528-03.htm", ghost)));

    // Re-armed for 3 s: the ghost leaves and frees the owner slot.
    advance_ticks(&mut world, 31);
    assert!(npcs_of(&mut world, GHOST).is_empty());
    set_quest_cond(&mut world, PLAYER, Q22, 7);
    assert_eq!(talk(&mut world, &mut rx, tifaren, Q22), Some(page(Q22, "31334-17.htm", tifaren)));
}

/// The well's soul: spawned on the player, the first hit only marks the
/// memo, the jewel swaps once the 90 s activation timer has run; the 120 s
/// timer removes it.
#[test]
fn q00022_soul_of_well_attack_and_timers() {
    const SOUL: i32 = 27217;
    let (mut world, mut rx) = world_with_player(63);
    q22_items(&mut world);
    register_npc(&mut world, SOUL, "Monster", 65);
    let well = NPC_OID;
    add_test_npc(&mut world, well, 31527, "Folk", 70, 50, 0, 0);
    seed_started(&mut world, PLAYER, Q22, 10);
    seed_var(&mut world, Q22, "memoState", "10");
    inventory::add_inventory_item(&mut world, PLAYER, 7144, 1).unwrap();

    assert_eq!(talk(&mut world, &mut rx, well, Q22), Some(page(Q22, "31527-01.htm", well)));
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31527-02.htm"),
        Some(page(Q22, "31527-02.htm", well))
    );
    let souls = npcs_of(&mut world, SOUL);
    assert_eq!(souls.len(), 1);
    let soul = souls[0];
    assert!(has_timer(&world, Q22, "activateSoulOfWell", soul, PLAYER));
    assert!(has_timer(&world, Q22, "despawnSoulOfWell", soul, PLAYER));
    // One soul at a time.
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31527-02.htm"),
        Some(page(Q22, "31527-03.htm", well))
    );

    quests::notify_attack(&mut world, PLAYER, soul, SOUL, None, false);
    assert_eq!(quest_var_int(&world, PLAYER, Q22, "memoState"), 11);
    quests::notify_attack(&mut world, PLAYER, soul, SOUL, None, false);
    assert_eq!(item_count(&world, PLAYER, 7145), 0, "not activated yet");

    advance_ticks(&mut world, 901);
    assert_eq!(script_value(&world, soul), 1);
    quests::notify_attack(&mut world, PLAYER, soul, SOUL, None, false);
    assert_eq!(item_count(&world, PLAYER, 7144), 0);
    assert_eq!(item_count(&world, PLAYER, 7145), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(11));

    advance_ticks(&mut world, 300);
    assert!(npcs_of(&mut world, SOUL).is_empty(), "despawned at 120 s");
    // The slot is free again.
    set_quest_cond(&mut world, PLAYER, Q22, 10);
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31527-02.htm"),
        Some(page(Q22, "31527-02.htm", well))
    );
    assert_eq!(npcs_of(&mut world, SOUL).len(), 1);
}

#[test]
fn q00022_report_box_and_reward() {
    let (mut world, mut rx) = world_with_player(63);
    q22_items(&mut world);
    let (innocentin, adventurer, well) = (NPC_OID, NPC_OID + 1, NPC_OID + 2);
    add_test_npc(&mut world, innocentin, 31328, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, adventurer, 31529, "Folk", 70, 50, 10, 0);
    add_test_npc(&mut world, well, 31527, "Folk", 70, 50, 20, 0);
    seed_started(&mut world, PLAYER, Q22, 11);
    inventory::add_inventory_item(&mut world, PLAYER, 7145, 1).unwrap();

    assert_eq!(
        talk(&mut world, &mut rx, adventurer, Q22),
        Some(page(Q22, "31529-15.htm", adventurer))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(12));
    assert_eq!(talk(&mut world, &mut rx, well, Q22), Some(page(Q22, "31527-04.htm", well)));
    assert_eq!(item_count(&world, PLAYER, 7146), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(13));
    assert_eq!(
        talk(&mut world, &mut rx, adventurer, Q22),
        Some(page(Q22, "31529-16.htm", adventurer))
    );
    assert_eq!(item_count(&world, PLAYER, 7147), 1);
    assert_eq!(item_count(&world, PLAYER, 7145), 0);
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(14));

    assert_eq!(
        talk(&mut world, &mut rx, innocentin, Q22),
        Some(page(Q22, "31328-10.htm", innocentin))
    );
    event(&mut world, &mut rx, Q22, "31328-11.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(15));
    event(&mut world, &mut rx, Q22, "31328-19.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(16));
    // The reward XP must not re-derive the fixture's level from 0 exp.
    world.data.experience = crate::data::ExperienceData::load_from(crate::data::DIST_GAME);
    let lvl63 = world.data.experience.exp_for_level(63);
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().exp = lvl63;
    let exp = world.objects.get_component::<Player>(&PLAYER).unwrap().exp;
    // Still 63: Lidia's Heart needs 64.
    assert_eq!(
        talk(&mut world, &mut rx, innocentin, Q22),
        Some(page(Q22, "31328-21.htm", innocentin))
    );
    assert!(quest_completed(&world, PLAYER, Q22));
    assert!(world.objects.get_component::<Player>(&PLAYER).unwrap().exp > exp);
}

// ---------------------------------------------------------------------------
// Q00023 Lidia's Heart
// ---------------------------------------------------------------------------

const Q23: &str = "Q00023_LidiasHeart";

fn q23_items(world: &mut World) {
    add_quest_items(
        world,
        &[
            (7063, "Map of the Forest of the Dead", false),
            (7149, "Silver Key", true),
            (7148, "Lidia's Hairpin", true),
            (7064, "Lidia's Diary", true),
            (7150, "Silver Spear", true),
        ],
    );
}

#[test]
fn q00023_gates_start_and_bookshelf() {
    let (mut world, mut rx) = world_with_player(63);
    q23_items(&mut world);
    let (innocentin, shelf) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, innocentin, 31328, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, shelf, 31526, "Folk", 70, 50, 20, 0);

    assert_eq!(
        talk(&mut world, &mut rx, innocentin, Q23),
        Some(page(Q23, "31328-00.htm", innocentin))
    );
    seed_completed(&mut world, Q22);
    assert_eq!(
        talk(&mut world, &mut rx, innocentin, Q23),
        Some(page(Q23, "31328-00a.htm", innocentin))
    );
    set_level(&mut world, 64);
    assert_eq!(
        talk(&mut world, &mut rx, innocentin, Q23),
        Some(page(Q23, "31328-01.htm", innocentin))
    );
    event(&mut world, &mut rx, Q23, "31328-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(1));
    assert_eq!(item_count(&world, PLAYER, 7063), 1);
    assert_eq!(item_count(&world, PLAYER, 7149), 1);
    event(&mut world, &mut rx, Q23, "31328-06.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(2));

    assert_eq!(talk(&mut world, &mut rx, shelf, Q23), Some(page(Q23, "31526-00.htm", shelf)));
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(3));
    assert_eq!(talk(&mut world, &mut rx, shelf, Q23), Some(page(Q23, "31526-02.htm", shelf)));
    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, &format!("Script {Q23} 31526-05.htm"));
    assert!(sound_names(&drain(&mut rx)).contains(&"ItemSound.quest_itemget".to_string()));
    assert_eq!(item_count(&world, PLAYER, 7148), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(3));
    assert_eq!(talk(&mut world, &mut rx, shelf, Q23), Some(page(Q23, "31526-06.htm", shelf)));
    event(&mut world, &mut rx, Q23, "31526-11.htm");
    assert_eq!(item_count(&world, PLAYER, 7064), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(4));
}

/// The tombstone's ghost (one for the server, cleanup timer at 58 s, despawn
/// at 60 s) and the 10 s `tomb_digger` timer that shows a page by itself.
#[test]
fn q00023_ghost_and_tomb_digger_timers() {
    const GHOST: i32 = 31524;
    let (mut world, mut rx) = world_with_player(64);
    q23_items(&mut world);
    register_npc(&mut world, GHOST, "Folk", 70);
    let tomb = NPC_OID;
    add_test_npc(&mut world, tomb, 31523, "Folk", 70, 50, 0, 0);
    seed_started(&mut world, PLAYER, Q23, 6);

    assert_eq!(talk(&mut world, &mut rx, tomb, Q23), Some(page(Q23, "31523-01.htm", tomb)));
    event(&mut world, &mut rx, Q23, "31523-02.htm");
    let ghosts = npcs_of(&mut world, GHOST);
    assert_eq!(ghosts.len(), 1);
    assert_eq!(pos(&world, ghosts[0]), Some((51432, -54570, -3136)));
    assert!(has_timer(&world, Q23, "ghost_cleanup", 0, PLAYER));
    assert_eq!(talk(&mut world, &mut rx, tomb, Q23), Some(page(Q23, "31523-03.htm", tomb)));
    event(&mut world, &mut rx, Q23, "31523-02.htm");
    assert_eq!(npcs_of(&mut world, GHOST).len(), 1, "no second ghost");

    advance_ticks(&mut world, 581);
    assert_eq!(talk(&mut world, &mut rx, tomb, Q23), Some(page(Q23, "31523-01.htm", tomb)));
    advance_ticks(&mut world, 30);
    assert!(
        !world.objects.has_component::<model::npc::Npc>(&ghosts[0]),
        "addSpawn despawn delay 60 s"
    );

    // Ghost's story told: cond 7, dig.
    set_quest_cond(&mut world, PLAYER, Q23, 7);
    assert_eq!(talk(&mut world, &mut rx, tomb, Q23), Some(page(Q23, "31523-04.htm", tomb)));
    event(&mut world, &mut rx, Q23, "31523-05.htm");
    assert!(has_timer(&world, Q23, "tomb_digger", 0, PLAYER));
    event(&mut world, &mut rx, Q23, "31523-05.htm");
    drain(&mut rx);
    advance_ticks(&mut world, 101);
    assert_eq!(last_html(&drain(&mut rx)), Some(page(Q23, "31523-06.htm", 0)));
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(8));
    assert_eq!(item_count(&world, PLAYER, 7149), 1);
}

#[test]
fn q00023_violet_and_box_complete() {
    let (mut world, mut rx) = world_with_player(64);
    q23_items(&mut world);
    let (violet, chest) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, violet, 31386, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, chest, 31530, "Folk", 70, 50, 20, 0);
    seed_started(&mut world, PLAYER, Q23, 8);
    inventory::add_inventory_item(&mut world, PLAYER, 7149, 1).unwrap();
    inventory::add_inventory_item(&mut world, PLAYER, 7063, 1).unwrap();

    assert_eq!(talk(&mut world, &mut rx, violet, Q23), Some(page(Q23, "31386-01.htm", violet)));
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(9));
    assert_eq!(talk(&mut world, &mut rx, chest, Q23), Some(page(Q23, "31530-01.htm", chest)));
    event(&mut world, &mut rx, Q23, "31530-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(10));
    assert_eq!(item_count(&world, PLAYER, 7149), 0);
    assert_eq!(item_count(&world, PLAYER, 7150), 1);

    let adena = item_count(&world, PLAYER, 57);
    assert_eq!(talk(&mut world, &mut rx, violet, Q23), Some(page(Q23, "31386-03.htm", violet)));
    assert!(quest_completed(&world, PLAYER, Q23));
    assert_eq!(item_count(&world, PLAYER, 57), adena + 100000);
    assert_eq!(item_count(&world, PLAYER, 7150), 0);
    assert_eq!(item_count(&world, PLAYER, 7063), 1, "the map is not a quest item of Q023");
    assert_eq!(talk(&mut world, &mut rx, violet, Q23), Some(page(Q23, "31386-04.htm", violet)));
}

// ---------------------------------------------------------------------------
// Q00024 Inhabitants of the Forest of the Dead
// ---------------------------------------------------------------------------

const Q24: &str = "Q00024_InhabitantsOfTheForestOfTheDead";

fn q24_items(world: &mut World) {
    add_quest_items(
        world,
        &[
            (7065, "Letter", true),
            (7148, "Lidia's Hairpin", true),
            (7151, "Totem", true),
            (7152, "Flower", true),
            (7153, "Silver Cross", true),
            (7154, "Broken Silver Cross", true),
            (7156, "Suspicious Totem", true),
        ],
    );
}

#[test]
fn q00024_start_and_tombstone() {
    let (mut world, mut rx) = world_with_player(65);
    q24_items(&mut world);
    let (dorian, tomb) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, dorian, 31389, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, tomb, 31531, "Folk", 70, 50, 20, 0);

    assert_eq!(talk(&mut world, &mut rx, dorian, Q24), Some(page(Q24, "31389-02.htm", dorian)));
    seed_completed(&mut world, Q23);
    assert_eq!(talk(&mut world, &mut rx, dorian, Q24), Some(page(Q24, "31389-01.htm", dorian)));
    event(&mut world, &mut rx, Q24, "31389-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(1));
    assert_eq!(quest_var_int(&world, PLAYER, Q24, "state"), 1);
    assert_eq!(item_count(&world, PLAYER, 7152), 1);
    assert_eq!(talk(&mut world, &mut rx, dorian, Q24), Some(page(Q24, "31389-04.htm", dorian)));

    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, &format!("npc_{tomb}_Script {Q24}"));
    let pkts = drain(&mut rx);
    assert_eq!(last_html(&pkts), Some(page(Q24, "31531-01.htm", tomb)));
    assert!(sound_names(&pkts).contains(&"AmdSound.d_wind_loot_02".to_string()));
    event(&mut world, &mut rx, Q24, "31531-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(2));
    assert_eq!(quest_var_int(&world, PLAYER, Q24, "state"), 2);
    assert_eq!(item_count(&world, PLAYER, 7152), 0);
    assert_eq!(talk(&mut world, &mut rx, tomb, Q24), Some(page(Q24, "31531-03.htm", tomb)));
}

/// Walking into 25332's aggro range with the silver cross breaks it.
#[test]
fn q00024_aggro_breaks_the_silver_cross() {
    const LIDIA_GUARD: i32 = 25332;
    let (mut world, mut rx) = world_with_player(65);
    q24_items(&mut world);
    add_test_npc(&mut world, NPC_OID, LIDIA_GUARD, "Monster", 70, 50, 0, 0);
    seed_started(&mut world, PLAYER, Q24, 3);
    seed_var(&mut world, Q24, "state", "4");

    // Nothing to break yet.
    quests::notify_aggro_range_enter(&mut world, NPC_OID, LIDIA_GUARD, PLAYER);
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(3));

    inventory::add_inventory_item(&mut world, PLAYER, 7153, 1).unwrap();
    drain(&mut rx);
    quests::notify_aggro_range_enter(&mut world, NPC_OID, LIDIA_GUARD, PLAYER);
    assert_eq!(item_count(&world, PLAYER, 7153), 0);
    assert_eq!(item_count(&world, PLAYER, 7154), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(4));
    assert_eq!(npc_says(&drain(&mut rx)), vec!["That sign!".to_string()]);
}

#[test]
fn q00024_totem_drop_chance_and_hairpin() {
    let (mut world, mut rx) = world_with_player(65);
    q24_items(&mut world);
    seed_started(&mut world, PLAYER, Q24, 9);
    kill_mob(&mut world, NPC_OID, 21557, 65, 10);
    assert_eq!(item_count(&world, PLAYER, 7151), 0);
    kill_mob(&mut world, NPC_OID + 1, 21567, 65, 9);
    assert_eq!(item_count(&world, PLAYER, 7151), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(10));

    // The maid without the hairpin → 07, then Dorian gives it.
    let (maid, dorian) = (NPC_OID + 10, NPC_OID + 11);
    add_test_npc(&mut world, maid, 31532, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, dorian, 31389, "Folk", 70, 50, 20, 0);
    set_quest_cond(&mut world, PLAYER, Q24, 6);
    seed_var(&mut world, Q24, "state", "6");
    inventory::add_inventory_item(&mut world, PLAYER, 7065, 1).unwrap();
    assert_eq!(talk(&mut world, &mut rx, maid, Q24), Some(page(Q24, "31532-05.htm", maid)));
    assert_eq!(
        event(&mut world, &mut rx, Q24, "31532-06.htm"),
        Some(page(Q24, "31532-07.htm", maid))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(7));
    assert_eq!(talk(&mut world, &mut rx, dorian, Q24), Some(page(Q24, "31389-21.htm", dorian)));
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(8));
    assert_eq!(item_count(&world, PLAYER, 7148), 1);
    assert_eq!(talk(&mut world, &mut rx, maid, Q24), Some(page(Q24, "31532-07a.htm", maid)));
    assert_eq!(
        event(&mut world, &mut rx, Q24, "31532-06.htm"),
        Some(page(Q24, "31532-06.htm", maid))
    );
    assert_eq!(quest_var_int(&world, PLAYER, Q24, "state"), 8);
    assert_eq!(item_count(&world, PLAYER, 7148), 0);
    assert_eq!(item_count(&world, PLAYER, 7065), 0);
}

#[test]
fn q00024_wizard_completes() {
    let (mut world, mut rx) = world_with_player(65);
    q24_items(&mut world);
    let wizard = NPC_OID;
    add_test_npc(&mut world, wizard, 31522, "Folk", 70, 50, 0, 0);
    seed_started(&mut world, PLAYER, Q24, 10);
    seed_var(&mut world, Q24, "state", "11");
    inventory::add_inventory_item(&mut world, PLAYER, 7151, 1).unwrap();

    assert_eq!(talk(&mut world, &mut rx, wizard, Q24), Some(page(Q24, "31522-01.htm", wizard)));
    event(&mut world, &mut rx, Q24, "31522-03.htm");
    assert_eq!(item_count(&world, PLAYER, 7151), 0);
    event(&mut world, &mut rx, Q24, "31522-08.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(11));
    assert_eq!(talk(&mut world, &mut rx, wizard, Q24), Some(page(Q24, "31522-09.htm", wizard)));
    event(&mut world, &mut rx, Q24, "31522-17.htm");
    assert_eq!(talk(&mut world, &mut rx, wizard, Q24), Some(page(Q24, "31522-18.htm", wizard)));
    event(&mut world, &mut rx, Q24, "31522-21.htm");
    assert!(quest_completed(&world, PLAYER, Q24));
    assert_eq!(item_count(&world, PLAYER, 7156), 1, "the next quest's totem survives exitQuest");
    assert_eq!(talk(&mut world, &mut rx, wizard, Q24), Some(page(Q24, "31522-22.htm", wizard)));
}

// ---------------------------------------------------------------------------
// Q00025 Hiding Behind the Truth
// ---------------------------------------------------------------------------

const Q25: &str = "Q00025_HidingBehindTheTruth";

fn q25_items(world: &mut World) {
    add_quest_items(
        world,
        &[
            (874, "Earring of Blessing", false),
            (905, "Ring of Blessing", false),
            (936, "Necklace of Blessing", false),
            (7063, "Map of the Forest of the Dead", false),
            (7066, "Contract", false),
            (7155, "Dress", true),
            (7156, "Suspicious Totem", true),
            (7157, "Gemstone Key", true),
            (7158, "Totem Doll", true),
        ],
    );
}

#[test]
fn q00025_start_gate_and_wizard_totem() {
    let (mut world, mut rx) = world_with_player(66);
    q25_items(&mut world);
    let (benedict, wizard) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, benedict, 31349, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, wizard, 31522, "Folk", 70, 50, 20, 0);

    assert_eq!(talk(&mut world, &mut rx, benedict, Q25), Some(page(Q25, "31349-00.htm", benedict)));
    seed_completed(&mut world, Q24);
    assert_eq!(talk(&mut world, &mut rx, benedict, Q25), Some(page(Q25, "31349-01.htm", benedict)));
    event(&mut world, &mut rx, Q25, "31349-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(1));
    event(&mut world, &mut rx, Q25, "31349-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(2));
    assert_eq!(talk(&mut world, &mut rx, wizard, Q25), Some(page(Q25, "31522-01.htm", wizard)));
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(3));
    assert_eq!(item_count(&world, PLAYER, 7156), 1);
    // Holding the totem, Benedict's 03 becomes 05.
    talk(&mut world, &mut rx, benedict, Q25);
    assert_eq!(
        event(&mut world, &mut rx, Q25, "31349-03.htm"),
        Some(page(Q25, "31349-05.htm", benedict))
    );
}

/// Opening the sealed box calls Triol on the player; killing it hands over
/// the totem doll and moves the box to its "step 2" page.
#[test]
fn q00025_triol_spawn_and_kill() {
    const TRIOL: i32 = 27218;
    let (mut world, mut rx) = world_with_player(66);
    q25_items(&mut world);
    register_npc(&mut world, TRIOL, "Monster", 66);
    let shelf = NPC_OID;
    add_test_npc(&mut world, shelf, 31535, "Folk", 70, 50, 0, 0);
    seed_started(&mut world, PLAYER, Q25, 6);

    assert_eq!(talk(&mut world, &mut rx, shelf, Q25), Some(page(Q25, "31535-01.htm", shelf)));
    assert_eq!(
        event(&mut world, &mut rx, Q25, "31535-03.htm"),
        Some(page(Q25, "31535-03.htm", shelf))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(7));
    assert_eq!(quest_var_int(&world, PLAYER, Q25, "step"), 1);
    let triols = npcs_of(&mut world, TRIOL);
    assert_eq!(triols.len(), 1);
    assert_eq!(pos(&world, triols[0]), Some((59712, -47568, -2712)));
    // Step 1: the button does nothing more.
    event(&mut world, &mut rx, Q25, "31535-03.htm");
    assert_eq!(npcs_of(&mut world, TRIOL).len(), 1);

    drain(&mut rx);
    kill_mob(&mut world, NPC_OID + 5, TRIOL, 66, 0);
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(8));
    assert_eq!(item_count(&world, PLAYER, 7158), 1);
    assert_eq!(quest_var_int(&world, PLAYER, Q25, "step"), 2);
    assert!(
        npc_says(&drain(&mut rx)).contains(
            &"You've ended my immortal life! You're protected by the feudal lord, aren't you?"
                .to_string()
        )
    );
    assert_eq!(
        event(&mut world, &mut rx, Q25, "31535-03.htm"),
        Some(page(Q25, "31535-04.htm", shelf))
    );
}

#[test]
fn q00025_coffin_dress_and_reward() {
    const COFFIN: i32 = 31536;
    let (mut world, mut rx) = world_with_player(66);
    q25_items(&mut world);
    register_npc(&mut world, COFFIN, "Folk", 70);
    let (tomb, lidia, wizard) = (NPC_OID, NPC_OID + 1, NPC_OID + 2);
    add_test_npc(&mut world, tomb, 31531, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, lidia, 31532, "Folk", 70, 50, 20, 0);
    add_test_npc(&mut world, wizard, 31522, "Folk", 70, 50, 40, 0);
    seed_started(&mut world, PLAYER, Q25, 11);
    inventory::add_inventory_item(&mut world, PLAYER, 7063, 1).unwrap();

    assert_eq!(talk(&mut world, &mut rx, tomb, Q25), Some(page(Q25, "31531-01.htm", tomb)));
    event(&mut world, &mut rx, Q25, "31531-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(12));
    let coffins = npcs_of(&mut world, COFFIN);
    assert_eq!(coffins.len(), 1);
    let coffin = coffins[0];
    assert_eq!(pos(&world, coffin), Some((60104, -35820, -664)));
    move_next_to_player(&mut world, coffin);
    assert_eq!(talk(&mut world, &mut rx, coffin, Q25), Some(page(Q25, "31536-01.htm", coffin)));
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(13));
    assert_eq!(item_count(&world, PLAYER, 7155), 1);
    assert!(npcs_of(&mut world, COFFIN).is_empty(), "the coffin deletes itself");

    assert_eq!(talk(&mut world, &mut rx, lidia, Q25), Some(page(Q25, "31532-07.htm", lidia)));
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(14));
    assert_eq!(item_count(&world, PLAYER, 7155), 0);

    // Final choice at Lidia: earring + two rings.
    set_quest_cond(&mut world, PLAYER, Q25, 18);
    assert_eq!(talk(&mut world, &mut rx, lidia, Q25), Some(page(Q25, "31532-21.htm", lidia)));
    let exp = world.objects.get_component::<Player>(&PLAYER).unwrap().exp;
    event(&mut world, &mut rx, Q25, "31532-20.htm");
    assert!(quest_completed(&world, PLAYER, Q25));
    assert_eq!(item_count(&world, PLAYER, 874), 1);
    assert_eq!(item_count(&world, PLAYER, 905), 2);
    assert_eq!(item_count(&world, PLAYER, 936), 0);
    assert_eq!(item_count(&world, PLAYER, 7063), 0);
    assert!(world.objects.get_component::<Player>(&PLAYER).unwrap().exp > exp);
    assert_eq!(talk(&mut world, &mut rx, wizard, Q25), Some(already_completed(&world)));
}

#[test]
fn q00025_wizard_reward_necklace() {
    let (mut world, mut rx) = world_with_player(66);
    q25_items(&mut world);
    let wizard = NPC_OID;
    add_test_npc(&mut world, wizard, 31522, "Folk", 70, 50, 0, 0);
    seed_started(&mut world, PLAYER, Q25, 18);
    assert_eq!(talk(&mut world, &mut rx, wizard, Q25), Some(page(Q25, "31522-14.htm", wizard)));
    event(&mut world, &mut rx, Q25, "31522-15.htm");
    assert!(quest_completed(&world, PLAYER, Q25));
    assert_eq!(item_count(&world, PLAYER, 874), 1);
    assert_eq!(item_count(&world, PLAYER, 936), 1);
    assert_eq!(item_count(&world, PLAYER, 905), 0);
}

// ---------------------------------------------------------------------------
// Q00027–Q00030 Chest caught with a bait of …
// ---------------------------------------------------------------------------

/// One fishing-chest quest end to end: level gate, the bait quest gate,
/// accept, no chest → 08, chest → letter (cond 2), second NPC → reward.
#[allow(clippy::too_many_arguments)]
fn chest_quest(
    q: &str,
    bait_quest: &str,
    (giver_id, giver): (i32, &str),
    (receiver_id, receiver): (i32, &str),
    min_level: i32,
    chest: i32,
    letter: i32,
    reward: i32,
) {
    let (mut world, mut rx) = world_with_player(min_level - 1);
    add_quest_items(
        &mut world,
        &[(chest, "Chest", false), (letter, "Letter", true), (reward, "Reward", false)],
    );
    let (g, r) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, g, giver_id, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, r, receiver_id, "Folk", 70, 50, 20, 0);
    let p = |f: &str, oid: i32| Some(page(q, &format!("{f}.htm"), oid));

    assert_eq!(talk(&mut world, &mut rx, g, q), p(&format!("{giver}-02"), g));
    set_level(&mut world, min_level);
    assert_eq!(talk(&mut world, &mut rx, g, q), p(&format!("{giver}-03"), g));
    seed_completed(&mut world, bait_quest);
    assert_eq!(talk(&mut world, &mut rx, g, q), p(&format!("{giver}-01"), g));
    event(&mut world, &mut rx, q, &format!("{giver}-04.htm"));
    assert_eq!(quest_cond(&world, PLAYER, q), Some(1));
    assert_eq!(talk(&mut world, &mut rx, g, q), p(&format!("{giver}-06"), g));
    assert_eq!(
        event(&mut world, &mut rx, q, &format!("{giver}-07.htm")),
        p(&format!("{giver}-08"), g)
    );
    assert_eq!(quest_cond(&world, PLAYER, q), Some(1));

    inventory::add_inventory_item(&mut world, PLAYER, chest, 2).unwrap();
    assert_eq!(talk(&mut world, &mut rx, g, q), p(&format!("{giver}-05"), g));
    assert_eq!(
        event(&mut world, &mut rx, q, &format!("{giver}-07.htm")),
        p(&format!("{giver}-07"), g)
    );
    assert_eq!(quest_cond(&world, PLAYER, q), Some(2));
    assert_eq!(item_count(&world, PLAYER, chest), 1);
    assert_eq!(item_count(&world, PLAYER, letter), 1);
    assert_eq!(talk(&mut world, &mut rx, g, q), p(&format!("{giver}-09"), g));

    assert_eq!(talk(&mut world, &mut rx, r, q), p(&format!("{receiver}-01"), r));
    assert_eq!(
        event(&mut world, &mut rx, q, &format!("{receiver}-02.htm")),
        p(&format!("{receiver}-02"), r)
    );
    assert!(quest_completed(&world, PLAYER, q));
    assert_eq!(item_count(&world, PLAYER, letter), 0);
    assert_eq!(item_count(&world, PLAYER, reward), 1);
    assert_eq!(talk(&mut world, &mut rx, g, q), Some(already_completed(&world)));
}

#[test]
fn q00027_chest_of_wind() {
    chest_quest(
        "Q00027_ChestCaughtWithABaitOfWind",
        "Q00050_LanoscosSpecialBait",
        (31570, "31570"),
        (31434, "31434"),
        27,
        6500,
        7625,
        880,
    );
}

#[test]
fn q00028_chest_of_icy_air() {
    chest_quest(
        "Q00028_ChestCaughtWithABaitOfIcyAir",
        "Q00051_OFullesSpecialBait",
        (31572, "31572"),
        (31442, "31442"),
        36,
        6503,
        7626,
        881,
    );
}

#[test]
fn q00029_chest_of_earth() {
    chest_quest(
        "Q00029_ChestCaughtWithABaitOfEarth",
        "Q00052_WilliesSpecialBait",
        (31574, "31574"),
        (30909, "30909"),
        48,
        6507,
        7627,
        2455,
    );
}

#[test]
fn q00030_chest_of_fire() {
    chest_quest(
        "Q00030_ChestCaughtWithABaitOfFire",
        "Q00053_LinnaeusSpecialBait",
        (31577, "31577"),
        (30629, "30629"),
        60,
        6511,
        7628,
        916,
    );
}

/// The receiver without the letter (cond 2) → 03, nothing given.
#[test]
fn q00027_receiver_without_blueprint() {
    const Q: &str = "Q00027_ChestCaughtWithABaitOfWind";
    let (mut world, mut rx) = world_with_player(27);
    add_test_npc(&mut world, NPC_OID, 31434, "Folk", 70, 50, 0, 0);
    seed_started(&mut world, PLAYER, Q, 2);
    talk(&mut world, &mut rx, NPC_OID, Q);
    assert_eq!(
        event(&mut world, &mut rx, Q, "31434-02.htm"),
        Some(page(Q, "31434-03.htm", NPC_OID))
    );
    assert!(quest_started(&world, PLAYER, Q));
}

// ---------------------------------------------------------------------------
// Q00031 Secret Buried in the Swamp
// ---------------------------------------------------------------------------

#[test]
fn q00031_journal_and_monuments() {
    const Q: &str = "Q00031_SecretBuriedInTheSwamp";
    let (mut world, mut rx) = world_with_player(65);
    add_quest_items(&mut world, &[(7252, "Krorin's Journal", true)]);
    let abercrombie = NPC_OID;
    let corpse = NPC_OID + 1;
    add_test_npc(&mut world, abercrombie, 31555, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, corpse, 31665, "Folk", 70, 50, 10, 0);
    for (i, id) in (31661..=31664).enumerate() {
        add_test_npc(&mut world, NPC_OID + 2 + i as i32, id, "Folk", 70, 50, 20 + 10 * i as i32, 0);
    }

    assert_eq!(
        talk(&mut world, &mut rx, abercrombie, Q),
        Some(page(Q, "31555-00a.htm", abercrombie))
    );
    event(&mut world, &mut rx, Q, "31555-01.htm");
    assert!(!quest_started(&world, PLAYER, Q), "level 66 required");
    set_level(&mut world, 66);
    assert_eq!(
        talk(&mut world, &mut rx, abercrombie, Q),
        Some(page(Q, "31555-00.htm", abercrombie))
    );
    event(&mut world, &mut rx, Q, "31555-01.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(1));
    assert_eq!(talk(&mut world, &mut rx, abercrombie, Q), Some(page(Q, "31555-02.htm", abercrombie)));

    assert_eq!(talk(&mut world, &mut rx, corpse, Q), Some(page(Q, "31665-00.htm", corpse)));
    event(&mut world, &mut rx, Q, "31665-01.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    assert_eq!(item_count(&world, PLAYER, 7252), 1);
    assert_eq!(talk(&mut world, &mut rx, corpse, Q), Some(page(Q, "31665-02.htm", corpse)));

    assert_eq!(talk(&mut world, &mut rx, abercrombie, Q), Some(page(Q, "31555-03.htm", abercrombie)));
    event(&mut world, &mut rx, Q, "31555-04.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));

    for (i, id) in (31661..=31664).enumerate() {
        let oid = NPC_OID + 2 + i as i32;
        let cond = 3 + i as i32;
        assert_eq!(talk(&mut world, &mut rx, oid, Q), Some(page(Q, &format!("{id}-00.htm"), oid)));
        // A button of the next monument does nothing yet.
        event(&mut world, &mut rx, Q, &format!("{}-01.htm", id + 1));
        assert_eq!(quest_cond(&world, PLAYER, Q), Some(cond));
        talk(&mut world, &mut rx, oid, Q);
        event(&mut world, &mut rx, Q, &format!("{id}-01.htm"));
        assert_eq!(quest_cond(&world, PLAYER, Q), Some(cond + 1));
        assert_eq!(talk(&mut world, &mut rx, oid, Q), Some(page(Q, &format!("{id}-02.htm"), oid)));
    }

    assert_eq!(talk(&mut world, &mut rx, abercrombie, Q), Some(page(Q, "31555-06.htm", abercrombie)));
    let adena = item_count(&world, PLAYER, 57);
    event(&mut world, &mut rx, Q, "31555-07.htm");
    assert!(quest_completed(&world, PLAYER, Q));
    assert_eq!(item_count(&world, PLAYER, 7252), 0);
    assert_eq!(item_count(&world, PLAYER, 57), adena + 40000);
    assert_eq!(talk(&mut world, &mut rx, abercrombie, Q), Some(already_completed(&world)));
}
