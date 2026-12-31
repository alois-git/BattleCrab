//! Tests of quests 21 to 25, the story of the Forest of the Dead, and 27 to 31.

use super::*;
use crate::model::quest::state;

// Local helpers

/// Give `player` a COMPLETED `quest` (an earlier link of a chain).
fn seed_completed(world: &mut World, quest: &str) {
    let q = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    q.0.entry(quest.to_string()).or_default().state = state::COMPLETED;
}

/// The player has given `quest` up.
fn forget_quest(world: &mut World, quest: &str) {
    world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap()
        .0
        .remove(quest);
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

fn no_quest(world: &World) -> String {
    crate::data::htm_cache::read_htm_for(
        world,
        PLAYER,
        format!("{}data/html/noquest.htm", world.data.root),
    )
    .unwrap()
}

fn already_completed(world: &World) -> String {
    crate::data::htm_cache::read_htm_for(
        world,
        PLAYER,
        format!("{}data/html/alreadycompleted.htm", world.data.root),
    )
    .unwrap()
}

fn set_level(world: &mut World, level: i32) {
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = level;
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

pub(super) fn has_timer(
    world: &World,
    quest: &'static str,
    name: &str,
    npc: i32,
    player: i32,
) -> bool {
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

// Q00021 Hidden Truth

const Q21: &str = "Q00021_HiddenTruth";

/// Quest 21 keeps its NPCs in statics, so its tests must not run at the same time.
static Q21_STATICS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock_q21_statics() -> std::sync::MutexGuard<'static, ()> {
    Q21_STATICS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[test]
fn q00021_level_gate_and_start() {
    let _q21_statics = lock_q21_statics();
    let (mut world, mut rx) = world_with_player(62);
    add_test_npc(&mut world, NPC_OID, 31522, "Folk", 70, 50, 0, 0);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q21),
        Some(page(Q21, "31522-03.htm", NPC_OID))
    );
    // The accept button is refused below level 63 (the page still shows).
    event(&mut world, &mut rx, Q21, "31522-02.htm");
    assert!(!quest_started(&world, PLAYER, Q21));

    set_level(&mut world, 63);
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q21),
        Some(page(Q21, "31522-01.htm", NPC_OID))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q21, "31522-02.htm"),
        Some(page(Q21, "31522-02.htm", NPC_OID))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q21),
        Some(page(Q21, "31522-05.htm", NPC_OID))
    );
}

/// The tombstone calls the Duke, only one for the whole server. The Duke calls the Page,
/// who walks eight timed steps and then asks for the bookcase. The bookshelf removes both.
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

    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q21),
        Some(page(Q21, "31523-01.htm", NPC_OID))
    );
    event(&mut world, &mut rx, Q21, "31523-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(2));
    let dukes = npcs_of(&mut world, DUKE);
    assert_eq!(dukes.len(), 1);
    let duke = dukes[0];
    assert_eq!(pos(&world, duke), Some((51432, -54570, -3136)));

    // Cond 2: the tombstone re-calls the Duke only when there is none.
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID, Q21),
        Some(page(Q21, "31523-04.htm", NPC_OID))
    );
    assert_eq!(npcs_of(&mut world, DUKE).len(), 1);

    move_next_to_player(&mut world, duke);
    assert_eq!(
        talk(&mut world, &mut rx, duke, Q21),
        Some(page(Q21, "31524-01.htm", duke))
    );
    event(&mut world, &mut rx, Q21, "31524-06.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(3));
    let pages = npcs_of(&mut world, PAGE);
    assert_eq!(pages.len(), 1);
    let pg = pages[0];
    assert_eq!(pos(&world, pg), Some((51608, -54520, -3168)));
    assert!(has_timer(&world, Q21, "1", pg, PLAYER));

    // The Duke at cond 3 sends the player to the (single) Page.
    assert_eq!(
        talk(&mut world, &mut rx, duke, Q21),
        Some(page(Q21, "31524-07.htm", duke))
    );
    assert_eq!(npcs_of(&mut world, PAGE).len(), 1);

    // The bookshelf is not ready before the walk ends.
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID + 1, Q21),
        Some(no_quest(&world))
    );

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
    assert!(world.script_timers.is_empty(), "9 cancelled");
    assert_eq!(
        talk(&mut world, &mut rx, NPC_OID + 1, Q21),
        Some(page(Q21, "31526-10.htm", NPC_OID + 1))
    );
}

#[test]
fn q00021_the_ghosts_leave_also_when_their_caller_gives_the_quest_up() {
    let _q21_statics = lock_q21_statics();
    const DUKE: i32 = 31524;
    const PAGE: i32 = 31525;
    let (mut world, mut rx) = world_with_player(63);
    register_npc(&mut world, DUKE, "Folk", 70);
    register_npc(&mut world, PAGE, "Folk", 70);
    let tombstone = NPC_OID;
    add_test_npc(&mut world, tombstone, 31523, "Folk", 70, 50, 0, 0);
    let call_both = |world: &mut World, rx: &mut Rx| {
        seed_started(world, PLAYER, Q21, 1);
        talk(world, rx, tombstone, Q21);
        event(world, rx, Q21, "31523-03.htm");
        let duke = npcs_of(world, DUKE)[0];
        move_next_to_player(world, duke);
        talk(world, rx, duke, Q21);
        event(world, rx, Q21, "31524-06.htm");
        assert_eq!(npcs_of(world, PAGE).len(), 1);
    };
    call_both(&mut world, &mut rx);
    forget_quest(&mut world, Q21);
    advance_ticks(&mut world, 1201);
    assert!(
        npcs_of(&mut world, PAGE).is_empty(),
        "the Page leaves after 120 s"
    );
    advance_ticks(&mut world, 1800);
    assert!(
        npcs_of(&mut world, DUKE).is_empty(),
        "the Duke leaves after 300 s"
    );
    call_both(&mut world, &mut rx);
}

/// The Page walk's chat: the greeting on spawn and the bookcase line.
#[test]
fn q00021_page_chat() {
    let _q21_statics = lock_q21_statics();
    const PAGE: i32 = 31525;
    // Stand where the Page spawns, so its chat reaches the player.
    let (mut world, mut db_rx, _link_rx) = quest_test_world();
    let mut rx = ingame_player(&mut world, 1, PLAYER, 51608, -54420, -3168);
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = 63;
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
        says.contains(&format!(
            "My master has instructed me to be your guide, P{PLAYER}."
        )),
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
        &[
            (7140, "Cross of Einhasad", true),
            (7141, "Cross of Einhasad", true),
        ],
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
    assert_eq!(
        talk(&mut world, &mut rx, agripel, Q21),
        Some(page(Q21, "31348-01.htm", agripel))
    );
    assert_eq!(quest_var_int(&world, PLAYER, Q21, "31348"), 1);
    assert_eq!(
        talk(&mut world, &mut rx, benedict, Q21),
        Some(page(Q21, "31349-01.htm", benedict))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(6));
    assert_eq!(
        talk(&mut world, &mut rx, dominic, Q21),
        Some(page(Q21, "31350-01.htm", dominic))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q21), Some(7));

    assert_eq!(
        talk(&mut world, &mut rx, innocentin, Q21),
        Some(page(Q21, "31328-01.htm", innocentin))
    );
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

// Q00022 Tragedy in von Hellmann Forest

const Q22: &str = "Q00022_TragedyInVonHellmannForest";

/// The Ghost of Priest and the Soul of the Well are process-wide statics.
static Q22_STATICS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn lock_q22_statics() -> std::sync::MutexGuard<'static, ()> {
    Q22_STATICS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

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

    assert_eq!(
        talk(&mut world, &mut rx, tifaren, Q22),
        Some(page(Q22, "31334-01.htm", tifaren))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31334-02.htm"),
        Some(page(Q22, "31334-03.htm", tifaren))
    );
    seed_completed(&mut world, Q21);
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31334-02.htm"),
        Some(page(Q22, "31334-02.htm", tifaren))
    );
    // An unknown event shows nothing.
    assert_eq!(event(&mut world, &mut rx, Q22, "31334-99.htm"), None);
    event(&mut world, &mut rx, Q22, "31334-04.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(1));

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

#[test]
fn q00022_ghost_and_soul_leave_also_when_their_caller_gives_the_quest_up() {
    let _q22_statics = lock_q22_statics();
    const GHOST: i32 = 31528;
    const SOUL: i32 = 27217;
    let (mut world, mut rx) = world_with_player(63);
    q22_items(&mut world);
    register_npc(&mut world, GHOST, "Folk", 70);
    register_npc(&mut world, SOUL, "Monster", 65);
    // Not the id of a ghost that another test has left in the static.
    let (tifaren, well) = (NPC_OID + 1000, NPC_OID + 1001);
    add_test_npc(&mut world, tifaren, 31334, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, well, 31527, "Folk", 70, 50, 20, 0);
    inventory::add_inventory_item(&mut world, PLAYER, 7141, 1).unwrap();
    inventory::add_inventory_item(&mut world, PLAYER, 7144, 1).unwrap();
    let call_both = |world: &mut World, rx: &mut Rx| {
        inventory::add_inventory_item(world, PLAYER, 7142, 1).unwrap();
        seed_started(world, PLAYER, Q22, 5);
        assert_eq!(
            talk(world, rx, tifaren, Q22),
            Some(page(Q22, "31334-10.htm", tifaren))
        );
        event(world, rx, Q22, "31334-12.htm");
        event(world, rx, Q22, "31334-13.htm");
        assert_eq!(npcs_of(world, GHOST).len(), 1);
        set_quest_cond(world, PLAYER, Q22, 10);
        talk(world, rx, well, Q22);
        event(world, rx, Q22, "31527-02.htm");
        assert_eq!(npcs_of(world, SOUL).len(), 1);
    };
    call_both(&mut world, &mut rx);
    forget_quest(&mut world, Q22);
    advance_ticks(&mut world, 1201);
    assert!(npcs_of(&mut world, GHOST).is_empty());
    assert!(npcs_of(&mut world, SOUL).is_empty());
    call_both(&mut world, &mut rx);
}

/// The priest's ghost: one summoner at a time, bound to the player by its
/// script value, gone after its despawn timer.
#[test]
fn q00022_ghost_of_priest_owner_and_despawn() {
    let _q22_statics = lock_q22_statics();
    const GHOST: i32 = 31528;
    let (mut world, mut rx) = world_with_player(63);
    q22_items(&mut world);
    register_npc(&mut world, GHOST, "Folk", 70);
    let tifaren = NPC_OID;
    add_test_npc(&mut world, tifaren, 31334, "Folk", 70, 50, 0, 0);
    seed_started(&mut world, PLAYER, Q22, 5);
    inventory::add_inventory_item(&mut world, PLAYER, 7141, 1).unwrap();
    inventory::add_inventory_item(&mut world, PLAYER, 7142, 1).unwrap();

    assert_eq!(
        talk(&mut world, &mut rx, tifaren, Q22),
        Some(page(Q22, "31334-10.htm", tifaren))
    );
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
    assert!(
        (gx - 38354).abs() <= 100 && (gy + 49777).abs() <= 100,
        "random offset spawn"
    );
    assert_eq!(script_value(&world, ghost), PLAYER);
    assert!(has_timer(&world, Q22, "DESPAWN_GHOST2", ghost, 0));
    // The owner is this player.
    assert_eq!(
        talk(&mut world, &mut rx, tifaren, Q22),
        Some(page(Q22, "31334-15.htm", tifaren))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31334-13.htm"),
        Some(page(Q22, "31334-14.htm", tifaren))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(6));

    move_next_to_player(&mut world, ghost);
    assert_eq!(
        talk(&mut world, &mut rx, ghost, Q22),
        Some(page(Q22, "31528-01.htm", ghost))
    );
    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, &format!("Script {Q22} 31528-04.htm"));
    assert!(sound_names(&drain(&mut rx)).contains(&"ItemSound.quest_accept".to_string()));
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31528-08.htm"),
        Some(page(Q22, "31528-08.htm", ghost))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q22), Some(8));
    assert_eq!(script_value(&world, ghost), 0);
    // The ghost does not know the player any more.
    assert_eq!(
        talk(&mut world, &mut rx, ghost, Q22),
        Some(page(Q22, "31528-03.htm", ghost))
    );

    // The ghost leaves after 3 seconds, and then it can be called again.
    advance_ticks(&mut world, 31);
    assert!(npcs_of(&mut world, GHOST).is_empty());
    set_quest_cond(&mut world, PLAYER, Q22, 7);
    assert_eq!(
        talk(&mut world, &mut rx, tifaren, Q22),
        Some(page(Q22, "31334-17.htm", tifaren))
    );
}

/// The well's soul: spawned on the player, the first hit only marks the
/// memo, the jewel swaps once the 90 s activation timer has run; the 120 s
/// timer removes it.
#[test]
fn q00022_soul_of_well_attack_and_timers() {
    let _q22_statics = lock_q22_statics();
    const SOUL: i32 = 27217;
    let (mut world, mut rx) = world_with_player(63);
    q22_items(&mut world);
    register_npc(&mut world, SOUL, "Monster", 65);
    let well = NPC_OID;
    add_test_npc(&mut world, well, 31527, "Folk", 70, 50, 0, 0);
    seed_started(&mut world, PLAYER, Q22, 10);
    seed_var(&mut world, Q22, "memoState", "10");
    inventory::add_inventory_item(&mut world, PLAYER, 7144, 1).unwrap();

    assert_eq!(
        talk(&mut world, &mut rx, well, Q22),
        Some(page(Q22, "31527-01.htm", well))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q22, "31527-02.htm"),
        Some(page(Q22, "31527-02.htm", well))
    );
    let souls = npcs_of(&mut world, SOUL);
    assert_eq!(souls.len(), 1);
    let soul = souls[0];
    assert!(has_timer(&world, Q22, "activateSoulOfWell", soul, 0));
    assert!(has_timer(&world, Q22, "despawnSoulOfWell", soul, 0));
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
    assert_eq!(
        talk(&mut world, &mut rx, well, Q22),
        Some(page(Q22, "31527-04.htm", well))
    );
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
    let exp = world.objects.get_component::<Player>(&PLAYER).unwrap().exp;
    // Still 63: Lidia's Heart needs 64.
    assert_eq!(
        talk(&mut world, &mut rx, innocentin, Q22),
        Some(page(Q22, "31328-21.htm", innocentin))
    );
    assert!(quest_completed(&world, PLAYER, Q22));
    assert_eq!(
        world.objects.get_component::<Player>(&PLAYER).unwrap().exp,
        exp,
        "no XP"
    );
}

// Q00023 Lidia's Heart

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

    assert_eq!(
        talk(&mut world, &mut rx, shelf, Q23),
        Some(page(Q23, "31526-00.htm", shelf))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(3));
    assert_eq!(
        talk(&mut world, &mut rx, shelf, Q23),
        Some(page(Q23, "31526-02.htm", shelf))
    );
    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, &format!("Script {Q23} 31526-05.htm"));
    assert!(sound_names(&drain(&mut rx)).contains(&"ItemSound.quest_itemget".to_string()));
    assert_eq!(item_count(&world, PLAYER, 7148), 1);
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(3));
    assert_eq!(
        talk(&mut world, &mut rx, shelf, Q23),
        Some(page(Q23, "31526-06.htm", shelf))
    );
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

    assert_eq!(
        talk(&mut world, &mut rx, tomb, Q23),
        Some(page(Q23, "31523-01.htm", tomb))
    );
    event(&mut world, &mut rx, Q23, "31523-02.htm");
    let ghosts = npcs_of(&mut world, GHOST);
    assert_eq!(ghosts.len(), 1);
    assert_eq!(pos(&world, ghosts[0]), Some((51432, -54570, -3136)));
    assert_eq!(
        talk(&mut world, &mut rx, tomb, Q23),
        Some(page(Q23, "31523-03.htm", tomb))
    );
    event(&mut world, &mut rx, Q23, "31523-02.htm");
    assert_eq!(npcs_of(&mut world, GHOST).len(), 1, "no second ghost");

    advance_ticks(&mut world, 2990);
    assert_eq!(npcs_of(&mut world, GHOST).len(), 1);
    advance_ticks(&mut world, 20);
    assert!(npcs_of(&mut world, GHOST).is_empty(), "gone after 300 s");
    assert_eq!(
        talk(&mut world, &mut rx, tomb, Q23),
        Some(page(Q23, "31523-01.htm", tomb))
    );

    // Ghost's story told: cond 7, dig.
    set_quest_cond(&mut world, PLAYER, Q23, 7);
    assert_eq!(
        talk(&mut world, &mut rx, tomb, Q23),
        Some(page(Q23, "31523-04.htm", tomb))
    );
    event(&mut world, &mut rx, Q23, "31523-05.htm");
    assert!(has_timer(&world, Q23, "tomb_digger", 0, PLAYER));
    event(&mut world, &mut rx, Q23, "31523-05.htm");
    drain(&mut rx);
    advance_ticks(&mut world, 101);
    assert_eq!(
        last_html(&drain(&mut rx)),
        Some(page(Q23, "31523-06.htm", 0))
    );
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

    assert_eq!(
        talk(&mut world, &mut rx, violet, Q23),
        Some(page(Q23, "31386-01.htm", violet))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(9));
    assert_eq!(
        talk(&mut world, &mut rx, chest, Q23),
        Some(page(Q23, "31530-01.htm", chest))
    );
    event(&mut world, &mut rx, Q23, "31530-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q23), Some(10));
    assert_eq!(item_count(&world, PLAYER, 7149), 0);
    assert_eq!(item_count(&world, PLAYER, 7150), 1);

    let adena = item_count(&world, PLAYER, 57);
    assert_eq!(
        talk(&mut world, &mut rx, violet, Q23),
        Some(page(Q23, "31386-03.htm", violet))
    );
    assert!(quest_completed(&world, PLAYER, Q23));
    assert_eq!(item_count(&world, PLAYER, 57), adena + 100000);
    assert_eq!(item_count(&world, PLAYER, 7150), 0);
    assert_eq!(
        item_count(&world, PLAYER, 7063),
        1,
        "the map is not a quest item of Q023"
    );
    assert_eq!(
        talk(&mut world, &mut rx, violet, Q23),
        Some(page(Q23, "31386-04.htm", violet))
    );
}

// Q00024 Inhabitants of the Forest of the Dead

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
fn q00024_the_killer_must_be_near_to_get_the_totem() {
    const TOTEM: i32 = 7151;
    const BONE_SNATCHER: i32 = 21557;
    let (mut world, _rx) = world_with_player(65);
    add_quest_items(&mut world, &[(TOTEM, "Suspicious Totem Doll", true)]);
    seed_started(&mut world, PLAYER, Q24, 9);
    for (monster, distance, totems) in [(NPC_OID + 1, 5000, 0), (NPC_OID + 2, 50, 1)] {
        add_test_npc(
            &mut world,
            monster,
            BONE_SNATCHER,
            "Monster",
            60,
            distance,
            0,
            0,
        );
        world.force_roll(9);
        npc::npc_do_die(&mut world, monster, PLAYER);
        world.clear_forced_rolls();
        assert_eq!(item_count(&world, PLAYER, TOTEM), totems);
    }
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(10));
}

#[test]
fn q00024_start_and_tombstone() {
    let (mut world, mut rx) = world_with_player(65);
    q24_items(&mut world);
    let (dorian, tomb) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, dorian, 31389, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, tomb, 31531, "Folk", 70, 50, 20, 0);

    assert_eq!(
        talk(&mut world, &mut rx, dorian, Q24),
        Some(page(Q24, "31389-02.htm", dorian))
    );
    seed_completed(&mut world, Q23);
    assert_eq!(
        talk(&mut world, &mut rx, dorian, Q24),
        Some(page(Q24, "31389-01.htm", dorian))
    );
    event(&mut world, &mut rx, Q24, "31389-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(1));
    assert_eq!(quest_var_int(&world, PLAYER, Q24, "state"), 1);
    assert_eq!(item_count(&world, PLAYER, 7152), 1);
    assert_eq!(
        talk(&mut world, &mut rx, dorian, Q24),
        Some(page(Q24, "31389-04.htm", dorian))
    );

    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, &format!("npc_{tomb}_Script {Q24}"));
    let pkts = drain(&mut rx);
    assert_eq!(last_html(&pkts), Some(page(Q24, "31531-01.htm", tomb)));
    assert!(sound_names(&pkts).contains(&"AmdSound.d_wind_loot_02".to_string()));
    event(&mut world, &mut rx, Q24, "31531-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(2));
    assert_eq!(quest_var_int(&world, PLAYER, Q24, "state"), 2);
    assert_eq!(item_count(&world, PLAYER, 7152), 0);
    assert_eq!(
        talk(&mut world, &mut rx, tomb, Q24),
        Some(page(Q24, "31531-03.htm", tomb))
    );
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

    let (maid, dorian) = (NPC_OID + 10, NPC_OID + 11);
    add_test_npc(&mut world, maid, 31532, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, dorian, 31389, "Folk", 70, 50, 20, 0);
    set_quest_cond(&mut world, PLAYER, Q24, 6);
    seed_var(&mut world, Q24, "state", "6");
    inventory::add_inventory_item(&mut world, PLAYER, 7065, 1).unwrap();
    assert_eq!(
        talk(&mut world, &mut rx, maid, Q24),
        Some(page(Q24, "31532-05.htm", maid))
    );
    assert_eq!(
        event(&mut world, &mut rx, Q24, "31532-06.htm"),
        Some(page(Q24, "31532-07.htm", maid))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(7));
    assert_eq!(
        talk(&mut world, &mut rx, dorian, Q24),
        Some(page(Q24, "31389-21.htm", dorian))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(8));
    assert_eq!(item_count(&world, PLAYER, 7148), 1);
    assert_eq!(
        talk(&mut world, &mut rx, maid, Q24),
        Some(page(Q24, "31532-07a.htm", maid))
    );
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

    assert_eq!(
        talk(&mut world, &mut rx, wizard, Q24),
        Some(page(Q24, "31522-01.htm", wizard))
    );
    event(&mut world, &mut rx, Q24, "31522-03.htm");
    assert_eq!(item_count(&world, PLAYER, 7151), 0);
    event(&mut world, &mut rx, Q24, "31522-08.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q24), Some(11));
    assert_eq!(
        talk(&mut world, &mut rx, wizard, Q24),
        Some(page(Q24, "31522-09.htm", wizard))
    );
    event(&mut world, &mut rx, Q24, "31522-17.htm");
    assert_eq!(
        talk(&mut world, &mut rx, wizard, Q24),
        Some(page(Q24, "31522-18.htm", wizard))
    );
    event(&mut world, &mut rx, Q24, "31522-21.htm");
    assert!(quest_completed(&world, PLAYER, Q24));
    assert_eq!(
        item_count(&world, PLAYER, 7156),
        1,
        "the next quest's totem survives exitQuest"
    );
    assert_eq!(
        talk(&mut world, &mut rx, wizard, Q24),
        Some(page(Q24, "31522-22.htm", wizard))
    );
}

// Q00025 Hiding Behind the Truth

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

    assert_eq!(
        talk(&mut world, &mut rx, benedict, Q25),
        Some(page(Q25, "31349-00.htm", benedict))
    );
    seed_completed(&mut world, Q24);
    assert_eq!(
        talk(&mut world, &mut rx, benedict, Q25),
        Some(page(Q25, "31349-01.htm", benedict))
    );
    event(&mut world, &mut rx, Q25, "31349-02.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(1));
    event(&mut world, &mut rx, Q25, "31349-03.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(2));
    assert_eq!(
        talk(&mut world, &mut rx, wizard, Q25),
        Some(page(Q25, "31522-01.htm", wizard))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(3));
    assert_eq!(item_count(&world, PLAYER, 7156), 1);
    // Holding the totem, Benedict's 03 becomes 05.
    talk(&mut world, &mut rx, benedict, Q25);
    assert_eq!(
        event(&mut world, &mut rx, Q25, "31349-03.htm"),
        Some(page(Q25, "31349-05.htm", benedict))
    );
}

/// Q024 leaves its Suspicious Totem Doll in the player's bag.
#[test]
fn q00025_the_totem_of_q024_is_enough() {
    let (mut world, mut rx) = world_with_player(66);
    q25_items(&mut world);
    let (benedict, agripel) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, benedict, 31349, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, agripel, 31348, "Folk", 70, 50, 20, 0);
    seed_completed(&mut world, Q24);
    inventory::add_inventory_item(&mut world, PLAYER, 7156, 1).unwrap();
    talk(&mut world, &mut rx, benedict, Q25);
    event(&mut world, &mut rx, Q25, "31349-02.htm");
    assert_eq!(
        event(&mut world, &mut rx, Q25, "31349-03.htm"),
        Some(page(Q25, "31349-05.htm", benedict))
    );
    for link in ["31349-06.htm", "31349-07.htm", "31349-10.htm"] {
        event(&mut world, &mut rx, Q25, link);
    }
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(4));
    assert_eq!(
        talk(&mut world, &mut rx, agripel, Q25),
        Some(page(Q25, "31348-01.htm", agripel))
    );
}

const PAWN: i32 = 27218;

/// Three bookshelves next to the player, who searches from cond 6 on.
fn q25_bookshelves() -> (World, Rx, [i32; 3]) {
    let (mut world, rx) = world_with_player(66);
    q25_items(&mut world);
    let pawn = crate::data::dist::npcs().get(PAWN).unwrap().clone();
    world.data.npc_data.insert_for_test(pawn);
    let shelves = [NPC_OID, NPC_OID + 1, NPC_OID + 2];
    for (i, &shelf) in shelves.iter().enumerate() {
        add_test_npc(
            &mut world,
            shelf,
            31533 + i as i32,
            "Folk",
            70,
            50,
            20 * i as i32,
            0,
        );
    }
    seed_started(&mut world, PLAYER, Q25, 6);
    inventory::add_inventory_item(&mut world, PLAYER, 7157, 1).unwrap();
    (world, rx, shelves)
}

fn q25_break_lock(world: &mut World, rx: &mut Rx, shelf: i32) -> Option<String> {
    let npc_id = 31533 + shelf - NPC_OID;
    assert_eq!(
        talk(world, rx, shelf, Q25),
        Some(page(Q25, &format!("{npc_id}-01.htm"), shelf))
    );
    event(world, rx, Q25, &format!("{npc_id}-02.htm"))
}

#[test]
fn q00025_the_box_is_in_the_last_shelf_and_the_pawn_can_be_called_again() {
    let (mut world, mut rx, [first, second, third]) = q25_bookshelves();
    let nothing = |shelf| Some(page(Q25, "31533-02.htm", shelf));
    assert_eq!(q25_break_lock(&mut world, &mut rx, third), nothing(third));
    assert_eq!(q25_break_lock(&mut world, &mut rx, first), nothing(first));
    assert_eq!(talk(&mut world, &mut rx, third, Q25), nothing(third));
    let box_shelf = second;
    let box_page = Some(page(Q25, "31535-02.htm", box_shelf));
    assert_eq!(q25_break_lock(&mut world, &mut rx, box_shelf), box_page);
    assert_eq!(talk(&mut world, &mut rx, third, Q25), nothing(third));

    assert_eq!(talk(&mut world, &mut rx, box_shelf, Q25), box_page);
    assert_eq!(
        event(&mut world, &mut rx, Q25, "31535-03.htm"),
        Some(page(Q25, "31535-03.htm", box_shelf))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(7));
    let pawns = npcs_of(&mut world, PAWN);
    assert_eq!(pawns.len(), 1);
    assert_eq!(pos(&world, pawns[0]), Some((50055, -47020, -3396)));
    talk(&mut world, &mut rx, box_shelf, Q25);
    assert_eq!(
        event(&mut world, &mut rx, Q25, "31535-03.htm"),
        Some(page(Q25, "31535-07.htm", box_shelf))
    );

    advance_ticks(&mut world, 1201);
    assert!(npcs_of(&mut world, PAWN).is_empty(), "gone after 120 s");
    talk(&mut world, &mut rx, box_shelf, Q25);
    event(&mut world, &mut rx, Q25, "31535-03.htm");
    let pawn = npcs_of(&mut world, PAWN)[0];

    // Another player's hit gives nothing, the caller's gives the doll. The pawn never dies.
    let _rx2 = ingame_player(&mut world, 2, 3002, 10, 0, 0);
    seed_started(&mut world, 3002, Q25, 7);
    game_loop::combat::npc_receive_damage(&mut world, pawn, 3002, 1_000_000.0, true);
    assert_eq!(item_count(&world, 3002, 7158), 0);
    assert_eq!(npcs_of(&mut world, PAWN).len(), 1);
    game_loop::combat::npc_receive_damage(&mut world, pawn, PLAYER, 1.0, true);
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(8));
    assert_eq!(item_count(&world, PLAYER, 7158), 1);
    assert!(npcs_of(&mut world, PAWN).is_empty());

    talk(&mut world, &mut rx, box_shelf, Q25);
    assert_eq!(
        event(&mut world, &mut rx, Q25, "31535-03.htm"),
        Some(page(Q25, "31535-04.htm", box_shelf))
    );
    event(&mut world, &mut rx, Q25, "31535-05.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(9));
    assert_eq!(
        (
            item_count(&world, PLAYER, 7066),
            item_count(&world, PLAYER, 7157)
        ),
        (1, 0)
    );
}

/// Players whose pawn was lost in the old script stand at cond 7 without the variable.
#[test]
fn q00025_players_who_lost_the_pawn_earlier_can_call_it_at_the_third_shelf() {
    let (mut world, mut rx, [_, _, third]) = q25_bookshelves();
    set_quest_cond(&mut world, PLAYER, Q25, 7);
    seed_var(&mut world, Q25, "step", "1");
    assert_eq!(
        talk(&mut world, &mut rx, third, Q25),
        Some(page(Q25, "31535-02.htm", third))
    );
    event(&mut world, &mut rx, Q25, "31535-03.htm");
    assert_eq!(npcs_of(&mut world, PAWN).len(), 1);
}

#[test]
fn q00025_the_coffin_can_be_dug_out_again() {
    const COFFIN: i32 = 31536;
    let (mut world, mut rx) = world_with_player(66);
    q25_items(&mut world);
    register_npc(&mut world, COFFIN, "Folk", 70);
    let (tomb, lidia) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, tomb, 31531, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, lidia, 31532, "Folk", 70, 50, 20, 0);
    seed_started(&mut world, PLAYER, Q25, 11);

    for _ in 0..2 {
        assert_eq!(
            talk(&mut world, &mut rx, tomb, Q25),
            Some(page(Q25, "31531-01.htm", tomb))
        );
        event(&mut world, &mut rx, Q25, "31531-02.htm");
        assert_eq!(quest_cond(&world, PLAYER, Q25), Some(12));
        assert_eq!(npcs_of(&mut world, COFFIN).len(), 1);
        advance_ticks(&mut world, 201);
        assert!(npcs_of(&mut world, COFFIN).is_empty(), "gone after 20 s");
    }
    talk(&mut world, &mut rx, tomb, Q25);
    event(&mut world, &mut rx, Q25, "31531-02.htm");
    let coffin = npcs_of(&mut world, COFFIN)[0];
    assert_eq!(pos(&world, coffin), Some((60104, -35820, -664)));
    move_next_to_player(&mut world, coffin);
    assert_eq!(
        talk(&mut world, &mut rx, coffin, Q25),
        Some(page(Q25, "31536-01.htm", coffin))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(13));
    assert_eq!(item_count(&world, PLAYER, 7155), 1);
    assert!(
        npcs_of(&mut world, COFFIN).is_empty(),
        "the coffin deletes itself"
    );

    assert_eq!(
        talk(&mut world, &mut rx, lidia, Q25),
        Some(page(Q25, "31532-07.htm", lidia))
    );
    assert_eq!(quest_cond(&world, PLAYER, Q25), Some(14));
    assert_eq!(item_count(&world, PLAYER, 7155), 0);
    // She cries four times before she answers.
    assert_eq!(
        talk(&mut world, &mut rx, lidia, Q25),
        Some(page(Q25, "31532-08.htm", lidia))
    );
    let mut link = "31532-09.htm";
    for _ in 0..4 {
        assert_eq!(
            event(&mut world, &mut rx, Q25, link),
            Some(page(Q25, "31532-10.htm", lidia))
        );
        link = "31532-11.htm";
    }
    assert_eq!(
        event(&mut world, &mut rx, Q25, link),
        Some(page(Q25, "31532-11.htm", lidia))
    );
}

/// Agripel lets the player choose who gets the last visit; both ends pay.
#[test]
fn q00025_both_ends_can_be_chosen_and_pay() {
    const EARRING: i32 = 874;
    const RINGS: (i32, i64) = (905, 2);
    const NECKLACE: (i32, i64) = (936, 1);
    for (choice, end_npc, first_page, last_link, jewel) in [
        ("31348-15.htm", 31532, "31532-19.htm", "31532-20.htm", RINGS),
        (
            "31348-16.htm",
            31522,
            "31522-14.htm",
            "31522-15.htm",
            NECKLACE,
        ),
    ] {
        let (mut world, mut rx) = world_with_player(66);
        q25_items(&mut world);
        world.data.experience = crate::data::ExperienceData::load_from(crate::data::DIST_GAME);
        let level_exp = world.data.experience.exp_for_level(66);
        world
            .objects
            .get_component_mut::<Player>(&PLAYER)
            .unwrap()
            .exp = level_exp;
        let (agripel, end) = (NPC_OID, NPC_OID + 1);
        add_test_npc(&mut world, agripel, 31348, "Folk", 70, 50, 0, 0);
        add_test_npc(&mut world, end, end_npc, "Folk", 70, 50, 20, 0);
        seed_started(&mut world, PLAYER, Q25, 16);
        inventory::add_inventory_item(&mut world, PLAYER, 7158, 1).unwrap();
        inventory::add_inventory_item(&mut world, PLAYER, 7063, 1).unwrap();

        assert_eq!(
            talk(&mut world, &mut rx, agripel, Q25),
            Some(page(Q25, "31348-09.htm", agripel))
        );
        for i in 10..=14 {
            event(&mut world, &mut rx, Q25, &format!("31348-{i}.htm"));
        }
        assert_eq!(item_count(&world, PLAYER, 7158), 0);
        event(&mut world, &mut rx, Q25, choice);
        assert_eq!(
            talk(&mut world, &mut rx, end, Q25),
            Some(page(Q25, first_page, end))
        );
        event(&mut world, &mut rx, Q25, last_link);
        assert!(quest_completed(&world, PLAYER, Q25), "{choice}");
        assert_eq!(item_count(&world, PLAYER, EARRING), 1);
        assert_eq!(item_count(&world, PLAYER, jewel.0), jewel.1);
        assert_eq!(
            item_count(&world, PLAYER, RINGS.0) + item_count(&world, PLAYER, NECKLACE.0),
            jewel.1
        );
        assert_eq!(item_count(&world, PLAYER, 7063), 0);
        let exp = world.objects.get_component::<Player>(&PLAYER).unwrap().exp;
        assert_eq!(exp - level_exp, 1_607_062);
    }
}

// Q00027–Q00030 Chest caught with a bait of …

/// Plays one fishing chest quest from start to end, with its level and bait quest
/// conditions.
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
        &[
            (chest, "Chest", false),
            (letter, "Letter", true),
            (reward, "Reward", false),
        ],
    );
    let (g, r) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, g, giver_id, "Folk", 70, 50, 0, 0);
    add_test_npc(&mut world, r, receiver_id, "Folk", 70, 50, 20, 0);
    let p = |f: &str, oid: i32| Some(page(q, &format!("{f}.htm"), oid));

    assert_eq!(
        talk(&mut world, &mut rx, g, q),
        p(&format!("{giver}-02"), g)
    );
    set_level(&mut world, min_level);
    assert_eq!(
        talk(&mut world, &mut rx, g, q),
        p(&format!("{giver}-03"), g)
    );
    seed_completed(&mut world, bait_quest);
    assert_eq!(
        talk(&mut world, &mut rx, g, q),
        p(&format!("{giver}-01"), g)
    );
    event(&mut world, &mut rx, q, &format!("{giver}-04.htm"));
    assert_eq!(quest_cond(&world, PLAYER, q), Some(1));
    assert_eq!(
        talk(&mut world, &mut rx, g, q),
        p(&format!("{giver}-06"), g)
    );
    assert_eq!(
        event(&mut world, &mut rx, q, &format!("{giver}-07.htm")),
        p(&format!("{giver}-08"), g)
    );
    assert_eq!(quest_cond(&world, PLAYER, q), Some(1));

    inventory::add_inventory_item(&mut world, PLAYER, chest, 2).unwrap();
    assert_eq!(
        talk(&mut world, &mut rx, g, q),
        p(&format!("{giver}-05"), g)
    );
    assert_eq!(
        event(&mut world, &mut rx, q, &format!("{giver}-07.htm")),
        p(&format!("{giver}-07"), g)
    );
    assert_eq!(quest_cond(&world, PLAYER, q), Some(2));
    assert_eq!(item_count(&world, PLAYER, chest), 1);
    assert_eq!(item_count(&world, PLAYER, letter), 1);
    assert_eq!(
        talk(&mut world, &mut rx, g, q),
        p(&format!("{giver}-09"), g)
    );

    assert_eq!(
        talk(&mut world, &mut rx, r, q),
        p(&format!("{receiver}-01"), r)
    );
    assert_eq!(
        event(&mut world, &mut rx, q, &format!("{receiver}-02.htm")),
        p(&format!("{receiver}-02"), r)
    );
    assert!(quest_completed(&world, PLAYER, q));
    assert_eq!(item_count(&world, PLAYER, letter), 0);
    assert_eq!(item_count(&world, PLAYER, reward), 1);
    assert_eq!(
        talk(&mut world, &mut rx, g, q),
        Some(already_completed(&world))
    );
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

// Q00031 Secret Buried in the Swamp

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
        add_test_npc(
            &mut world,
            NPC_OID + 2 + i as i32,
            id,
            "Folk",
            70,
            50,
            20 + 10 * i as i32,
            0,
        );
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
    assert_eq!(
        talk(&mut world, &mut rx, abercrombie, Q),
        Some(page(Q, "31555-02.htm", abercrombie))
    );

    assert_eq!(
        talk(&mut world, &mut rx, corpse, Q),
        Some(page(Q, "31665-00.htm", corpse))
    );
    event(&mut world, &mut rx, Q, "31665-01.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(2));
    assert_eq!(item_count(&world, PLAYER, 7252), 1);
    assert_eq!(
        talk(&mut world, &mut rx, corpse, Q),
        Some(page(Q, "31665-02.htm", corpse))
    );

    assert_eq!(
        talk(&mut world, &mut rx, abercrombie, Q),
        Some(page(Q, "31555-03.htm", abercrombie))
    );
    event(&mut world, &mut rx, Q, "31555-04.htm");
    assert_eq!(quest_cond(&world, PLAYER, Q), Some(3));

    for (i, id) in (31661..=31664).enumerate() {
        let oid = NPC_OID + 2 + i as i32;
        let cond = 3 + i as i32;
        assert_eq!(
            talk(&mut world, &mut rx, oid, Q),
            Some(page(Q, &format!("{id}-00.htm"), oid))
        );
        // A button of the next monument does nothing yet.
        event(&mut world, &mut rx, Q, &format!("{}-01.htm", id + 1));
        assert_eq!(quest_cond(&world, PLAYER, Q), Some(cond));
        talk(&mut world, &mut rx, oid, Q);
        event(&mut world, &mut rx, Q, &format!("{id}-01.htm"));
        assert_eq!(quest_cond(&world, PLAYER, Q), Some(cond + 1));
        assert_eq!(
            talk(&mut world, &mut rx, oid, Q),
            Some(page(Q, &format!("{id}-02.htm"), oid))
        );
    }

    assert_eq!(
        talk(&mut world, &mut rx, abercrombie, Q),
        Some(page(Q, "31555-06.htm", abercrombie))
    );
    let adena = item_count(&world, PLAYER, 57);
    event(&mut world, &mut rx, Q, "31555-07.htm");
    assert!(quest_completed(&world, PLAYER, Q));
    assert_eq!(item_count(&world, PLAYER, 7252), 0);
    assert_eq!(item_count(&world, PLAYER, 57), adena + 40000);
    assert_eq!(
        talk(&mut world, &mut rx, abercrombie, Q),
        Some(already_completed(&world))
    );
}
