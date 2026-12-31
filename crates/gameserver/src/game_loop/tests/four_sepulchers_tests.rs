//! `ai/areas/ImperialTomb/FourSepulchers`, on the real zones and spawn rows.

use super::*;

use crate::game_loop::quests::{self, QuestCtx};
use crate::model::npc::{Npc, NpcAi, NpcIntention};
use crate::model::quest::state;
use crate::scripts::four_sepulchers;

const MINUTE_MS: i64 = 60_000;
const NOON_MS: i64 = 1_800_000_000_000 / (60 * MINUTE_MS) * (60 * MINUTE_MS);
const ENTRY_TIME_MS: i64 = NOON_MS + 57 * MINUTE_MS;

const PARTY: [i32; 4] = [5001, 5002, 5003, 5004];
const LEADER: i32 = PARTY[0];
const LEADER_CLIENT: u32 = 10;

const MANAGER: i32 = 31921;
const MANAGER_OID: i32 = NPC_OID + 800;
const MANAGER_LOC: (i32, i32, i32) = (181061, -85595, -7200);
const ROOM_1: (i32, i32, i32) = (182074, -85579, -7216);
const ROOM_4: (i32, i32, i32) = (187498, -85566, -7216);

const MYSTERIOUS_CHEST: i32 = 31468;
const KEY_CHEST: i32 = 31467;
const TELEPORTER: i32 = 31452;
const GATEKEEPER: i32 = 31925;
const GATEKEEPER_OID: i32 = NPC_OID + 801;
const VICTIM: i32 = 18150;
const STATUE_GUARD: i32 = 18232;
const BOSS: i32 = 25346;

const ENTRANCE_PASS: i32 = 7075;
const CHAPEL_KEY: i32 = 7260;
const USED_PASS: i32 = 7261;
const ANTIQUE_BROOCH: i32 = 7262;
const CONQUEROR_GOBLET: i32 = 7256;

const TICKS_PER_MINUTE: u64 = 600;

fn sepulcher_world() -> (World, Vec<UnboundedReceiver<bytes::Bytes>>) {
    let (mut world, _db, _l) = quest_test_world();
    world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
    world.data.four_sepulchers = crate::data::FourSepulchersData::load_from(crate::data::DIST_GAME);
    let monsters: std::collections::BTreeSet<i32> = world
        .data
        .four_sepulchers
        .spawns
        .iter()
        .map(|spawn| spawn.npc_id)
        .collect();
    for npc_id in monsters.into_iter().chain([18158]) {
        register_npc_hp(&mut world, npc_id, "Monster", 80, 1000.0);
    }
    for npc_id in [MANAGER, MYSTERIOUS_CHEST, KEY_CHEST, TELEPORTER, GATEKEEPER] {
        register_npc_kind(&mut world, npc_id, "Folk");
    }
    let items = [
        ENTRANCE_PASS,
        CHAPEL_KEY,
        USED_PASS,
        ANTIQUE_BROOCH,
        CONQUEROR_GOBLET,
    ];
    add_quest_items(&mut world, &items.map(|id| (id, "Item", true)));
    let (x, y, z) = MANAGER_LOC;
    add_test_npc(&mut world, MANAGER_OID, MANAGER, "Folk", 70, x, y, z);

    let mut receivers = Vec::new();
    for (i, oid) in PARTY.into_iter().enumerate() {
        let client_id = LEADER_CLIENT + i as u32;
        receivers.push(ingame_player(&mut world, client_id, oid, x - 50, y, z));
        set_four_goblets(&mut world, oid, state::STARTED);
        world.objects.add_components(&oid, PartyRef(77));
        give_item(&mut world, oid, ENTRANCE_PASS);
    }
    let mut party = model::party::Party::new(LEADER, LootRule::FindersKeepers, 1);
    party.members = PARTY.to_vec();
    world.parties.insert(77, party);
    (world, receivers)
}

fn set_four_goblets(world: &mut World, player: i32, quest_state: u8) {
    let mut quests = model::components::social::Quests::default();
    quests.0.insert(
        "Q00620_FourGoblets".into(),
        model::quest::QuestState {
            state: quest_state,
            vars: Default::default(),
        },
    );
    world.objects.add_components(&player, quests);
}

fn give_item(world: &mut World, player: i32, item_id: i32) {
    let World { data, objects, .. } = world;
    objects
        .get_component_mut::<Inventory>(&player)
        .unwrap()
        .add_item(
            &data.item_data,
            8_100_000 + player * 10_000 + item_id,
            item_id,
            1,
        );
}

fn move_to(world: &mut World, oid: i32, (x, y, z): (i32, i32, i32)) {
    let pos = world.objects.get_component_mut::<Position>(&oid).unwrap();
    (pos.x, pos.y, pos.z) = (x, y, z);
}

fn enter_at(world: &mut World, player: i32, now_ms: i64) -> Option<String> {
    let client_id = crate::game_loop::helpers::client_for_player(world, player).unwrap();
    let script = world.quests.by_name("FourSepulchers").unwrap();
    let mut ctx = QuestCtx::new_for_test(world, client_id, player, MANAGER_OID, script);
    four_sepulchers::enter(&mut ctx, now_ms)
}

fn first_talk(world: &mut World, player: i32, npc_id: i32) {
    let npc_oid = find_npc_object_id(world, npc_id).expect("the npc is there");
    let client_id = crate::game_loop::helpers::client_for_player(world, player).unwrap();
    let script = world.quests.by_name("FourSepulchers").unwrap();
    let mut ctx = QuestCtx::new_for_test(world, client_id, player, npc_oid, script.clone());
    script.on_first_talk(&mut ctx);
}

fn mark_dead(world: &mut World, npc_id: i32) {
    for oid in npcs_of(world, npc_id) {
        world
            .objects
            .get_component_mut::<Vitals>(&oid)
            .unwrap()
            .dead = true;
    }
}

fn effect_zones_enabled(world: &World, (x, y, z): (i32, i32, i32)) -> Vec<bool> {
    world
        .data
        .zone_data
        .zones_at(x, y, z)
        .filter_map(|zone| zone.effect.as_ref())
        .map(|effect| effect.enabled)
        .collect()
}

#[test]
fn a_party_enters_and_pays_with_its_passes() {
    let (mut world, _rx) = sepulcher_world();
    give_item(&mut world, PARTY[1], ANTIQUE_BROOCH);
    give_item(&mut world, PARTY[2], CHAPEL_KEY);

    let page = enter_at(&mut world, LEADER, ENTRY_TIME_MS);

    assert_eq!(page.as_deref(), Some("31921-OK.html"));
    for member in PARTY {
        let pos = *world.objects.get_component::<Position>(&member).unwrap();
        assert!((pos.x - 181632).abs() <= 80 && (pos.y + 85587).abs() <= 80);
        assert_eq!(item_count(&world, member, ENTRANCE_PASS), 0);
    }
    assert_eq!(item_count(&world, LEADER, USED_PASS), 1);
    assert_eq!(item_count(&world, PARTY[1], USED_PASS), 0, "has the brooch");
    assert_eq!(
        item_count(&world, PARTY[2], CHAPEL_KEY),
        0,
        "old keys are taken"
    );
}

#[test]
fn members_too_far_from_the_leader_stay_outside() {
    let (mut world, _rx) = sepulcher_world();
    let (x, y, z) = MANAGER_LOC;
    let far_away = (x - 2000, y, z);
    move_to(&mut world, PARTY[3], far_away);
    move_to(&mut world, PARTY[2], (x - 1000, y, z));

    enter_at(&mut world, LEADER, ENTRY_TIME_MS);

    let pos = *world.objects.get_component::<Position>(&PARTY[3]).unwrap();
    assert_eq!((pos.x, pos.y, pos.z), far_away);
    assert_eq!(item_count(&world, PARTY[3], ENTRANCE_PASS), 1);
    assert_eq!(
        item_count(&world, PARTY[2], ENTRANCE_PASS),
        0,
        "he is inside"
    );
}

#[test]
fn the_manager_refuses_a_party_that_does_not_qualify() {
    let (mut world, _rx) = sepulcher_world();
    let too_early = NOON_MS + 54 * MINUTE_MS;
    assert_eq!(
        enter_at(&mut world, LEADER, too_early).unwrap(),
        "31921-NE.html"
    );
    assert_eq!(
        enter_at(&mut world, PARTY[1], ENTRY_TIME_MS).unwrap(),
        "31921-NL.html"
    );

    let stranger = 5009;
    let _stranger_rx = {
        let (x, y, z) = ROOM_1;
        ingame_player(&mut world, 30, stranger, x, y, z)
    };
    assert_eq!(
        enter_at(&mut world, stranger, ENTRY_TIME_MS).unwrap(),
        "31921-SP.html"
    );
    assert_eq!(
        enter_at(&mut world, LEADER, ENTRY_TIME_MS).unwrap(),
        "31921-FULL.html"
    );
    move_to(&mut world, stranger, (0, 0, 0));

    set_four_goblets(&mut world, PARTY[2], state::CREATED);
    let page = enter_at(&mut world, LEADER, ENTRY_TIME_MS).unwrap();
    assert!(page.contains("P5003"), "names who lacks the quest: {page}");
    set_four_goblets(&mut world, PARTY[2], state::COMPLETED);

    world
        .objects
        .get_component_mut::<Inventory>(&PARTY[1])
        .unwrap()
        .remove_item(ENTRANCE_PASS, 1);
    let page = enter_at(&mut world, LEADER, ENTRY_TIME_MS).unwrap();
    assert!(page.contains("P5002"), "names who lacks the pass: {page}");

    world.parties.get_mut(&77).unwrap().members.pop();
    assert_eq!(
        enter_at(&mut world, LEADER, ENTRY_TIME_MS).unwrap(),
        "31921-SP.html"
    );
}

#[test]
fn the_first_chest_comes_with_the_full_hour_and_starts_the_first_wave() {
    let (mut world, _rx) = sepulcher_world();
    enter_at(&mut world, LEADER, ENTRY_TIME_MS);

    advance_ticks(&mut world, 3 * TICKS_PER_MINUTE - 1);
    assert_eq!(npc_count(&mut world, MYSTERIOUS_CHEST), 0);
    advance_ticks(&mut world, 1);
    assert_eq!(npc_count(&mut world, MYSTERIOUS_CHEST), 1);

    first_talk(&mut world, LEADER, MYSTERIOUS_CHEST);
    assert_eq!(npc_count(&mut world, MYSTERIOUS_CHEST), 0);
    assert_eq!(npc_count(&mut world, 18120), 1, "the monster with the key");

    let rewarder = find_npc_object_id(&mut world, 18120).unwrap();
    quests::notify_kill(&mut world, LEADER, rewarder, 18120, false);
    first_talk(&mut world, LEADER, KEY_CHEST);
    assert_eq!(npc_count(&mut world, KEY_CHEST), 0);
    assert_eq!(item_count(&world, LEADER, CHAPEL_KEY), 1);
}

#[test]
fn everyone_is_sent_to_town_at_minute_50() {
    let (mut world, _rx) = sepulcher_world();
    world.data.map_region =
        crate::data::map_region::MapRegionData::load_from(crate::data::DIST_GAME);
    enter_at(&mut world, LEADER, ENTRY_TIME_MS);
    let inside =
        |world: &World| crate::game_loop::space::zones::players_in_zone(world, 200221).len();

    advance_ticks(&mut world, 53 * TICKS_PER_MINUTE - 1);
    assert_eq!(inside(&world), 4);
    advance_ticks(&mut world, 1);
    assert_eq!(inside(&world), 0);
}

#[test]
fn a_gatekeeper_takes_the_key_and_opens_his_gate_once() {
    let (mut world, mut rx) = sepulcher_world();
    let (x, y, z) = ROOM_1;
    add_test_npc(
        &mut world,
        GATEKEEPER_OID,
        GATEKEEPER,
        "Folk",
        70,
        x + 100,
        y,
        z,
    );
    move_to(&mut world, LEADER, ROOM_1);
    let open_gate = |world: &mut World, npc_oid: i32| {
        let link = format!("npc_{npc_oid}_Script FourSepulchers OPEN_GATE");
        bypass_from_open_page(world, LEADER_CLIENT, &link);
    };

    drain(&mut rx[0]);
    open_gate(&mut world, GATEKEEPER_OID);
    let page = served_html(&mut rx[0]).expect("a page");
    assert!(page.contains("There is no key."), "{page}");
    assert_eq!(world.sepulcher_runs.progress[1], 1);

    give_item(&mut world, LEADER, CHAPEL_KEY);
    open_gate(&mut world, GATEKEEPER_OID);
    assert_eq!(item_count(&world, LEADER, CHAPEL_KEY), 0);
    assert_eq!(world.sepulcher_runs.progress[1], 2);
    assert_eq!(
        npc_count(&mut world, MYSTERIOUS_CHEST),
        1,
        "in the next room"
    );

    give_item(&mut world, LEADER, CHAPEL_KEY);
    open_gate(&mut world, GATEKEEPER_OID);
    assert_eq!(
        world.sepulcher_runs.progress[1], 2,
        "the gate was opened before"
    );
}

#[test]
fn only_a_gatekeeper_opens_gates() {
    let (mut world, _rx) = sepulcher_world();
    give_item(&mut world, LEADER, CHAPEL_KEY);
    let link = format!("npc_{MANAGER_OID}_Script FourSepulchers OPEN_GATE");
    bypass_from_open_page(&mut world, LEADER_CLIENT, &link);
    assert_eq!(item_count(&world, LEADER, CHAPEL_KEY), 1);
}

#[test]
fn the_second_wave_ends_in_a_key_chest_or_in_the_same_wave_again() {
    let (mut world, _rx) = sepulcher_world();
    move_to(&mut world, LEADER, ROOM_1);
    world.sepulcher_runs.progress[1] = 2;
    crate::game_loop::npc::spawn_npc_at(&mut world, MYSTERIOUS_CHEST, 182074, -85579, -7216, 0);
    first_talk(&mut world, LEADER, MYSTERIOUS_CHEST);
    let wave: Vec<i32> = world.sepulcher_runs.wave_monsters[1].clone();
    assert_eq!(wave.len(), 10);

    advance_ticks(&mut world, 50);
    assert_eq!(npc_count(&mut world, KEY_CHEST), 0, "the monsters live");

    mark_dead(&mut world, 18141);
    world.force_roll(0);
    advance_ticks(&mut world, 50);
    world.clear_forced_rolls();
    assert_eq!(world.sepulcher_runs.wave_monsters[1].len(), 10, "again");
    assert_eq!(npc_count(&mut world, KEY_CHEST), 0);

    mark_dead(&mut world, 18141);
    world.force_roll(1);
    advance_ticks(&mut world, 50);
    world.clear_forced_rolls();
    assert_eq!(npc_count(&mut world, KEY_CHEST), 1);
}

#[test]
fn the_fifth_wave_is_followed_by_the_sixth() {
    let (mut world, _rx) = sepulcher_world();
    move_to(&mut world, LEADER, ROOM_1);
    world.sepulcher_runs.progress[1] = 5;
    crate::game_loop::npc::spawn_npc_at(&mut world, MYSTERIOUS_CHEST, 182074, -85579, -7216, 0);
    first_talk(&mut world, LEADER, MYSTERIOUS_CHEST);

    for oid in world.sepulcher_runs.wave_monsters[1].clone() {
        world
            .objects
            .get_component_mut::<Vitals>(&oid)
            .unwrap()
            .dead = true;
    }
    advance_ticks(&mut world, 50);

    assert_eq!(world.sepulcher_runs.progress[1], 6);
    assert!(
        npc_count(&mut world, 18212) > 0,
        "the monsters with the key"
    );
}

#[test]
fn a_wave_still_ends_after_the_player_who_started_it_has_left() {
    let (mut world, _rx) = sepulcher_world();
    move_to(&mut world, LEADER, ROOM_1);
    move_to(&mut world, PARTY[1], ROOM_1);
    world.sepulcher_runs.progress[1] = 5;
    crate::game_loop::npc::spawn_npc_at(&mut world, MYSTERIOUS_CHEST, 182074, -85579, -7216, 0);
    first_talk(&mut world, LEADER, MYSTERIOUS_CHEST);

    move_to(&mut world, LEADER, MANAGER_LOC);
    advance_ticks(&mut world, 50);
    for oid in world.sepulcher_runs.wave_monsters[1].clone() {
        world
            .objects
            .get_component_mut::<Vitals>(&oid)
            .unwrap()
            .dead = true;
    }
    advance_ticks(&mut world, 50);

    assert_eq!(world.sepulcher_runs.progress[1], 6);
}

#[test]
fn a_destroyed_charm_switches_off_its_effect_zone_in_room_4() {
    let (mut world, _rx) = sepulcher_world();
    move_to(&mut world, LEADER, ROOM_4);
    for zone in &mut world.data.zone_data.zones {
        if let Some(effect) = zone.effect.as_mut() {
            effect.enabled = false;
        }
    }
    world.sepulcher_runs.progress[1] = 4;
    let (x, y, z) = ROOM_4;
    crate::game_loop::npc::spawn_npc_at(&mut world, MYSTERIOUS_CHEST, x, y, z, 0);
    first_talk(&mut world, LEADER, MYSTERIOUS_CHEST);
    let zones = effect_zones_enabled(&world, ROOM_4);
    assert!(
        zones.len() >= 4 && zones.iter().all(|&enabled| enabled),
        "{zones:?}"
    );

    let charm = find_npc_object_id(&mut world, 18196).unwrap();
    quests::notify_kill(&mut world, LEADER, charm, 18196, false);

    let disabled = effect_zones_enabled(&world, ROOM_4)
        .iter()
        .filter(|&&enabled| !enabled)
        .count();
    assert_eq!(disabled, 1);
}

#[test]
fn the_boss_leaves_a_goblet_for_each_member_who_needs_one() {
    let (mut world, _rx) = sepulcher_world();
    for member in PARTY {
        move_to(&mut world, member, ROOM_1);
    }
    give_item(&mut world, PARTY[1], ANTIQUE_BROOCH);
    give_item(&mut world, PARTY[2], CONQUEROR_GOBLET);
    set_four_goblets(&mut world, PARTY[3], state::COMPLETED);
    world.sepulcher_runs.progress[1] = 7;
    let (x, y, z) = ROOM_1;
    let boss = crate::game_loop::npc::spawn_npc_at(&mut world, BOSS, x, y, z, 0).unwrap();

    quests::notify_kill(&mut world, LEADER, boss, BOSS, false);

    let goblets = PARTY.map(|member| item_count(&world, member, CONQUEROR_GOBLET));
    assert_eq!(goblets, [1, 0, 1, 0]);
    let quests = world
        .objects
        .get_component::<crate::model::components::social::Quests>(&LEADER);
    let four_goblets = &quests.unwrap().0["Q00620_FourGoblets"];
    assert_eq!(
        four_goblets.get_int("halisha_defeated"),
        1,
        "Wigoth opens his boxes now"
    );
    assert_eq!(npc_count(&mut world, TELEPORTER), 1);
    assert_eq!(npc_count(&mut world, 18256), 58, "the reward chests");
}

#[test]
fn the_victim_of_room_3_runs_around_and_does_not_fight_back() {
    let (mut world, _rx) = sepulcher_world();
    let (x, y, z) = (0, 0, 0);
    let victim = crate::game_loop::npc::spawn_npc_at(&mut world, VICTIM, x, y, z, 0).unwrap();

    advance_ticks(&mut world, 11);
    let ai = world.objects.get_component::<NpcAi>(&victim).unwrap();
    assert_eq!(ai.intention, NpcIntention::MoveTo);
    assert!(
        world
            .objects
            .get_component::<Npc>(&victim)
            .unwrap()
            .core_ai_disabled
    );

    quests::notify_kill(&mut world, LEADER, victim, VICTIM, false);
    assert_eq!(npc_count(&mut world, 18158), 1);
}

#[test]
fn a_statue_guard_is_stone_for_five_minutes() {
    let (mut world, _rx) = sepulcher_world();
    world.data.skill_data = crate::data::SkillData::load_from(crate::data::DIST_GAME);
    register_npc_vitals(&mut world, STATUE_GUARD, "Monster", 80, 1000.0, 1000.0);
    let (x, y, z) = ROOM_1;
    let statue = crate::game_loop::npc::spawn_npc_at(&mut world, STATUE_GUARD, x, y, z, 0).unwrap();
    let is_stone =
        |world: &World| crate::game_loop::abnormal::is_blocked_from_actions(world, statue);

    advance_ticks(&mut world, 100);
    assert!(is_stone(&world));
    advance_ticks(&mut world, 5 * TICKS_PER_MINUTE);
    assert!(!is_stone(&world));
}

#[test]
fn a_sepulcher_can_be_played_again() {
    const GATEKEEPER_OF_NEXT_SEPULCHER: i32 = 31930;
    let (mut world, _rx) = sepulcher_world();
    register_npc_kind(&mut world, GATEKEEPER_OF_NEXT_SEPULCHER, "Folk");
    let (x, y, z) = ROOM_1;
    let gatekeepers = [
        (GATEKEEPER_OID, GATEKEEPER),
        (GATEKEEPER_OID + 1, GATEKEEPER_OF_NEXT_SEPULCHER),
    ];
    for (oid, npc_id) in gatekeepers {
        add_test_npc(&mut world, oid, npc_id, "Folk", 70, x + 100, y, z);
        let npc = world.objects.get_component_mut::<model::npc::Npc>(&oid);
        npc.unwrap().script_value = 1;
    }
    world.sepulcher_runs.progress = [1, 8, 5, 1, 1];
    world.sepulcher_runs.wave_monsters[1].push(1);

    enter_at(&mut world, LEADER, ENTRY_TIME_MS);
    advance_ticks(&mut world, 6 * TICKS_PER_MINUTE);

    assert_eq!(world.sepulcher_runs.progress, [1, 1, 5, 1, 1]);
    assert!(world.sepulcher_runs.wave_monsters[1].is_empty());
    assert_eq!(npc_count(&mut world, MYSTERIOUS_CHEST), 1);
    let script_values = gatekeepers.map(|(oid, _)| {
        let npc = world.objects.get_component::<model::npc::Npc>(&oid);
        npc.unwrap().script_value
    });
    assert_eq!(script_values, [0, 1], "the other sepulcher is left alone");
}

#[test]
fn every_wave_of_every_sepulcher_has_monsters() {
    let data = crate::data::FourSepulchersData::load_from(crate::data::DIST_GAME);
    for sepulcher in 1..=4 {
        for wave in 1..=8 {
            let has_monsters = data
                .spawns
                .iter()
                .any(|spawn| spawn.sepulcher == sepulcher && spawn.wave == wave);
            assert!(has_monsters, "sepulcher {sepulcher} wave {wave}");
        }
    }
}

#[test]
fn an_overloaded_member_keeps_the_party_outside() {
    const BRICK: i32 = 9600;
    let (mut world, mut receivers) = sepulcher_world();
    let overloaded = PARTY[2];
    let brick = crate::data::item_data::template::ItemTemplate {
        item_id: BRICK,
        name: "Brick".into(),
        weight: crate::game_loop::stats::weight::max_load(&world, overloaded),
        ..Default::default()
    };
    world.data.item_data.insert_for_test(brick);
    give_item(&mut world, overloaded, BRICK);
    for receiver in &mut receivers {
        while receiver.try_recv().is_ok() {}
    }

    assert_eq!(enter_at(&mut world, LEADER, ENTRY_TIME_MS), None);

    assert_eq!(item_count(&world, LEADER, ENTRANCE_PASS), 1);
    assert!(receivers[0].try_recv().is_err(), "the leader is not told");
    assert!(receivers[2].try_recv().is_ok(), "the overloaded member is");
}
