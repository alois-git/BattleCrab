//! The timed spawns of `random_spawn` and the Seven Signs rule that switches
//! them on and off; the Mammon landing pages.

use super::*;
use crate::data::spawn_data::{FixedLoc, NpcSpawnDef, SpawnGroup, SpawnTemplate};
use crate::game_loop::seven_signs::spawns::{
    CREST_OF_DAWN, CREST_OF_DUSK, MAMMON_BLACKSMITH, MAMMON_MERCHANT, ORATOR_OF_REVELATIONS,
    PREACHER_OF_DOOM,
};
use crate::game_loop::{auto_spawn, seven_signs};
use crate::model::seven_signs::{Cabal, Period, Seal};
use models::entity::{random_spawn, random_spawn_loc};

const TANTAN: i32 = 32012;
const MERCHANT_SPOTS: [(i32, i32); 3] = [(1000, 0), (2000, 0), (3000, 0)];
const TICKS_PER_SECOND: u64 = 10;
const HALF_HOUR_MS: i32 = 1_800_000;

fn group(
    group_id: i32,
    npc_id: i32,
    respawn: i32,
    despawn: i32,
    broadcast: bool,
    random: bool,
) -> random_spawn::Model {
    random_spawn::Model {
        group_id,
        npc_id,
        count: 1,
        initial_delay: -1,
        respawn_delay: respawn,
        despawn_delay: despawn,
        broadcast_spawn: broadcast.to_string(),
        random_spawn: random.to_string(),
    }
}

fn spot(group_id: i32, x: i32, y: i32) -> random_spawn_loc::Model {
    random_spawn_loc::Model {
        group_id,
        x,
        y,
        z: 0,
        heading: -1,
    }
}

/// One row for each NPC, each with its own place.
const LILITH: i32 = 25283;
const ANAKIM: i32 = 25286;
const CATACOMB_CREST_GROUP: i32 = 88;
const CREST_AT_THE_CATACOMB_OF_DARK_OMENS: (i32, i32) = (-22594, 13760);

fn ct0_rows() -> (Vec<random_spawn::Model>, Vec<random_spawn_loc::Model>) {
    let groups = vec![
        group(11, MAMMON_MERCHANT, HALF_HOUR_MS, HALF_HOUR_MS, true, true),
        group(
            12,
            MAMMON_BLACKSMITH,
            HALF_HOUR_MS,
            HALF_HOUR_MS,
            true,
            true,
        ),
        group(13, ORATOR_OF_REVELATIONS, 60, 0, false, false),
        group(41, PREACHER_OF_DOOM, 60, 0, false, false),
        group(82, CREST_OF_DUSK, 60, 0, false, false),
        group(83, CREST_OF_DAWN, 60, 0, false, false),
        group(133, TANTAN, 3_600_000, 0, false, true),
        group(CATACOMB_CREST_GROUP, CREST_OF_DAWN, 60, 0, false, false),
    ];
    let mut locations: Vec<_> = MERCHANT_SPOTS
        .iter()
        .map(|&(x, y)| spot(11, x, y))
        .collect();
    for (i, g) in groups.iter().enumerate().skip(1) {
        let (x, y) = if g.group_id == CATACOMB_CREST_GROUP {
            CREST_AT_THE_CATACOMB_OF_DARK_OMENS
        } else {
            (0, 5000 * i as i32)
        };
        locations.push(spot(g.group_id, x, y));
    }
    (groups, locations)
}

fn world_with(period: Period) -> (World, db::CmdRx) {
    let (mut world, db, _link) = quest_test_world();
    for id in [
        MAMMON_MERCHANT,
        MAMMON_BLACKSMITH,
        ORATOR_OF_REVELATIONS,
        PREACHER_OF_DOOM,
        CREST_OF_DUSK,
        CREST_OF_DAWN,
        TANTAN,
    ] {
        register_npc_kind(&mut world, id, "Folk");
    }
    register_npc_hp(&mut world, LILITH, "RaidBoss", 80, 1000.0);
    register_npc_hp(&mut world, ANAKIM, "RaidBoss", 80, 1000.0);
    world.seven_signs.loaded = true;
    world.seven_signs.period = period;
    (world, db)
}

fn load(world: &mut World) {
    add_necropolis_bosses(world, Vec::new());
    let (groups, locations) = ct0_rows();
    auto_spawn::apply_loaded(world, groups, locations);
    seven_signs::spawns::update(world);
}

fn wait_seconds(world: &mut World, seconds: u64) {
    world.tick += seconds * TICKS_PER_SECOND - 1;
    advance_ticks(world, 1);
}

fn standing(world: &mut World, npc_id: i32) -> usize {
    insert_positions_for(world, npc_id).len()
}

/// The validation period after Dawn won and took both seals.
fn dawn_holds_avarice_and_gnosis(world: &mut World) {
    world.seven_signs.dawn_stone_score = 100;
    world.seven_signs.seal_owners[Seal::Avarice.index()] = Cabal::Dawn;
    world.seven_signs.seal_owners[Seal::Gnosis.index()] = Cabal::Dawn;
}

/// Lilith and Anakim as `RaidbossSpawns.xml` has them, with the stored rows.
fn add_necropolis_bosses(world: &mut World, stored: Vec<db::NpcRespawnRow>) {
    let boss_group = |name: &str, npc_id: i32, y: i32| SpawnGroup {
        name: Some(name.to_string()),
        spawn_by_default: false,
        picks_one_line: false,
        territories: Vec::new(),
        npcs: vec![NpcSpawnDef {
            npc_id,
            count: 1,
            loc: Some(FixedLoc {
                x: 9000,
                y,
                z: 0,
                heading: 0,
            }),
            respawn_secs: 36 * 3600,
            respawn_random_secs: 24 * 3600,
            chase_range: 0,
            db_save: true,
        }],
    };
    world.data.spawn_data.spawns.push(SpawnTemplate {
        name: Some("RaidbossSpawns".to_string()),
        file: "RaidbossSpawns.xml".to_string(),
        ai: None,
        parameters: Default::default(),
        territories: Vec::new(),
        banned_territories: Vec::new(),
        groups: vec![
            boss_group("necropolis_lilith", LILITH, 1000),
            boss_group("necropolis_anakim", ANAKIM, 3000),
        ],
    });
    crate::game_loop::boss_respawn::resolve_boot(world, stored);
}

#[test]
fn every_group_starts_on_and_spawns_thirty_seconds_after_boot() {
    let (mut world, _db) = world_with(Period::SealValidation);
    let (groups, locations) = ct0_rows();
    auto_spawn::apply_loaded(&mut world, groups, locations);
    wait_seconds(&mut world, 29);
    assert_eq!(standing(&mut world, TANTAN), 0);
    wait_seconds(&mut world, 1);
    for id in [TANTAN, ORATOR_OF_REVELATIONS, MAMMON_MERCHANT] {
        assert_eq!(standing(&mut world, id), 1, "{id}");
    }
    wait_seconds(&mut world, 7200);
    assert_eq!(
        standing(&mut world, TANTAN),
        1,
        "a group without despawn spawns once"
    );
}

#[test]
fn the_mammon_merchant_moves_every_half_hour() {
    let (mut world, _db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    world.force_roll(1);
    load(&mut world);
    wait_seconds(&mut world, 30);
    assert_eq!(
        insert_positions_for(&mut world, MAMMON_MERCHANT),
        vec![(2000, 0, 0)]
    );
    wait_seconds(&mut world, 1799);
    assert_eq!(
        standing(&mut world, MAMMON_MERCHANT),
        0,
        "gone a second before the next spawn"
    );
    world.force_roll(2);
    wait_seconds(&mut world, 1);
    assert_eq!(
        insert_positions_for(&mut world, MAMMON_MERCHANT),
        vec![(3000, 0, 0)]
    );
}

#[test]
fn two_mammon_merchants_stand_in_different_dungeons() {
    let (mut world, _db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    let (mut groups, mut locations) = ct0_rows();
    groups.push(group(
        137,
        MAMMON_MERCHANT,
        HALF_HOUR_MS,
        HALF_HOUR_MS,
        true,
        true,
    ));
    locations.push(spot(137, 9000, 9000));
    add_necropolis_bosses(&mut world, Vec::new());
    auto_spawn::apply_loaded(&mut world, groups, locations);
    seven_signs::spawns::update(&mut world);
    wait_seconds(&mut world, 30);
    let places = insert_positions_for(&mut world, MAMMON_MERCHANT);
    assert_eq!(places.len(), 2);
    assert!(places.contains(&(9000, 9000, 0)));
}

#[test]
fn nothing_of_the_seven_signs_appears_during_the_competition() {
    let (mut world, _db) = world_with(Period::Competition);
    load(&mut world);
    wait_seconds(&mut world, 60);
    for id in [
        MAMMON_MERCHANT,
        MAMMON_BLACKSMITH,
        ORATOR_OF_REVELATIONS,
        PREACHER_OF_DOOM,
        LILITH,
        ANAKIM,
        CREST_OF_DAWN,
        CREST_OF_DUSK,
    ] {
        assert_eq!(standing(&mut world, id), 0, "{id}");
    }
    assert_eq!(standing(&mut world, TANTAN), 1, "not a Seven Signs NPC");
}

#[test]
fn the_winners_seals_bring_out_their_npcs() {
    let (mut world, _db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    load(&mut world);
    wait_seconds(&mut world, 30);
    for id in [
        MAMMON_MERCHANT,
        MAMMON_BLACKSMITH,
        ORATOR_OF_REVELATIONS,
        PREACHER_OF_DOOM,
        LILITH,
    ] {
        assert_eq!(standing(&mut world, id), 1, "{id}");
    }
    assert_eq!(standing(&mut world, CREST_OF_DAWN), 2);
    assert_eq!(standing(&mut world, ANAKIM), 0);
    assert_eq!(standing(&mut world, CREST_OF_DUSK), 0);
}

#[test]
fn a_crest_stands_only_at_the_dungeons_of_the_own_seal() {
    let (mut world, _db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    world.seven_signs.seal_owners[Seal::Gnosis.index()] = Cabal::None;
    load(&mut world);
    wait_seconds(&mut world, 30);
    assert_eq!(
        standing(&mut world, CREST_OF_DAWN),
        1,
        "not at the catacomb"
    );
}

#[test]
fn without_gnosis_the_blacksmith_and_orators_stay_away() {
    let (mut world, _db) = world_with(Period::Results);
    world.seven_signs.dusk_stone_score = 100;
    world.seven_signs.seal_owners[Seal::Avarice.index()] = Cabal::Dusk;
    load(&mut world);
    wait_seconds(&mut world, 30);
    for id in [
        MAMMON_BLACKSMITH,
        ORATOR_OF_REVELATIONS,
        PREACHER_OF_DOOM,
        LILITH,
        CREST_OF_DAWN,
    ] {
        assert_eq!(standing(&mut world, id), 0, "{id}");
    }
    for id in [MAMMON_MERCHANT, ANAKIM, CREST_OF_DUSK] {
        assert_eq!(standing(&mut world, id), 1, "{id}");
    }
}

#[test]
fn the_new_cycle_takes_them_all_away() {
    let (mut world, _db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    load(&mut world);
    wait_seconds(&mut world, 30);
    assert_eq!(standing(&mut world, LILITH), 1);
    world.forced_now_millis = Some(1_797_811_200_000);
    seven_signs::handle_period_change(&mut world);
    assert_eq!(world.seven_signs.period, Period::Recruiting);
    for id in [
        MAMMON_MERCHANT,
        MAMMON_BLACKSMITH,
        ORATOR_OF_REVELATIONS,
        LILITH,
        CREST_OF_DAWN,
    ] {
        assert_eq!(standing(&mut world, id), 0, "{id}");
    }
}

#[test]
fn the_mammon_spawn_is_announced_only_when_configured() {
    let (mut world, _db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    let mut rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    load(&mut world);
    drain(&mut rx);
    wait_seconds(&mut world, 30);
    let said = |rx: &mut UnboundedReceiver<bytes::Bytes>| {
        drain(rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::CREATURE_SAY)
    };
    assert!(!said(&mut rx), "AnnounceMammonSpawn is off on this dist");

    let (mut world, _db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    world.cfg.npc.announce_mammon_spawn = true;
    let mut rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    load(&mut world);
    drain(&mut rx);
    wait_seconds(&mut world, 30);
    let packets = drain(&mut rx);
    let say = packets
        .iter()
        .find(|p| p[0] == server_packets::opcodes::CREATURE_SAY)
        .expect("an announcement");
    let name = world
        .data
        .npc_data
        .get(MAMMON_MERCHANT)
        .unwrap()
        .name
        .clone();
    assert!(contains_utf16(say, &format!("The {name} has spawned near")));
}

#[test]
fn the_mammon_merchant_serves_only_the_side_with_the_seal() {
    let (mut world, _db) = world_with(Period::SealValidation);
    world.data.npc_data.insert_for_test({
        let mut t = crate::data::npc_data::default_template(MAMMON_MERCHANT);
        t.type_name = "SignsPriest".into();
        t
    });
    dawn_holds_avarice_and_gnosis(&mut world);
    let mut rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    add_test_npc(
        &mut world,
        700,
        MAMMON_MERCHANT,
        "SignsPriest",
        70,
        50,
        0,
        0,
    );
    drain(&mut rx);
    handle_action(&mut world, 1, &action_body(700, 0));
    handle_action(&mut world, 1, &action_body(700, 0));
    let refusal = served_html(&mut rx).expect("a page");
    assert!(refusal.contains("only deal with those who control the Seal of Avarice"));

    world.seven_signs.sign_up(100, Cabal::Dawn, Seal::Avarice);
    handle_action(&mut world, 1, &action_body(700, 0));
    let html = served_html(&mut rx).expect("the merchant's page");
    let expected = std::fs::read_to_string(format!(
        "{}data/html/seven_signs/mammmerch_1.htm",
        crate::data::DIST_GAME
    ))
    .unwrap();
    let squash = |s: &str| s.split_whitespace().collect::<String>();
    assert_eq!(
        squash(&html),
        squash(&expected.replace("%objectId%", "700"))
    );
}

#[test]
fn the_blacksmith_of_mammon_exchanges_only_in_the_seal_validation_and_for_a_side() {
    let (mut world, _db) = world_with(Period::SealValidation);
    let refuses = |world: &World| {
        crate::game_loop::seven_signs::npc_pages::blacksmith_refuses_exchange(
            world,
            100,
            MAMMON_BLACKSMITH,
        )
    };
    assert!(refuses(&world), "not signed up");
    world.seven_signs.sign_up(100, Cabal::Dawn, Seal::Gnosis);
    assert!(!refuses(&world));
    world.seven_signs.period = Period::Competition;
    assert!(refuses(&world));
}

#[test]
fn the_festival_guides_say_when_the_festival_resumes() {
    let (mut world, _db) = world_with(Period::SealValidation);
    let mut rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    add_test_npc(&mut world, 701, 31127, "Folk", 70, 50, 0, 0);
    drain(&mut rx);
    handle_action(&mut world, 1, &action_body(701, 0));
    handle_action(&mut world, 1, &action_body(701, 0));
    let html = served_html(&mut rx).expect("the guide's page");
    assert!(!html.contains("%festivalMins%"));
}

#[test]
fn a_killed_lilith_returns_in_the_same_period() {
    let (mut world, mut db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    load(&mut world);
    let lilith = find_npc_object_id(&mut world, LILITH).expect("she waits for Dawn");
    drain_db(&mut db);
    world.force_roll(0);
    crate::game_loop::npc::npc_do_die(&mut world, lilith, 0);
    let respawn_time = drain_db(&mut db)
        .into_iter()
        .find_map(|command| match command {
            db::DbCommand::StoreNpcRespawn {
                npc_id: LILITH,
                respawn_time,
                ..
            } => Some(respawn_time),
            _ => None,
        })
        .expect("her death is stored at once");
    crate::game_loop::npc::handle_npc_decay(&mut world, lilith);
    assert_eq!(standing(&mut world, LILITH), 0);
    world.forced_now_millis = Some(respawn_time);
    wait_seconds(&mut world, 12 * 3600);
    assert_eq!(standing(&mut world, LILITH), 1);
}

#[test]
fn a_restart_does_not_bring_a_killed_lilith_back() {
    let (mut world, _db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    let respawn_time = world.now_millis() + 3_600_000;
    let killed = db::NpcRespawnRow {
        npc_id: LILITH,
        x: 0,
        y: 0,
        z: 0,
        heading: 0,
        respawn_time,
        cur_hp: 0.0,
        cur_mp: 0.0,
    };
    add_necropolis_bosses(&mut world, vec![killed]);
    auto_spawn::apply_loaded(&mut world, Vec::new(), Vec::new());
    seven_signs::spawns::update(&mut world);
    assert_eq!(standing(&mut world, LILITH), 0);
    world.forced_now_millis = Some(respawn_time);
    wait_seconds(&mut world, 3600);
    assert_eq!(standing(&mut world, LILITH), 1);
}

#[test]
fn lilith_keeps_her_wounds_until_dawn_wins_again() {
    let (mut world, _db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    load(&mut world);
    let lilith = find_npc_object_id(&mut world, LILITH).unwrap();
    world
        .objects
        .get_component_mut::<Vitals>(&lilith)
        .unwrap()
        .cur_hp = 400.0;
    world.seven_signs.period = Period::Competition;
    seven_signs::spawns::update(&mut world);
    assert_eq!(standing(&mut world, LILITH), 0);
    world.seven_signs.period = Period::SealValidation;
    seven_signs::spawns::update(&mut world);
    let lilith = find_npc_object_id(&mut world, LILITH).unwrap();
    let health = world.objects.get_component::<Vitals>(&lilith).unwrap();
    assert_eq!(health.cur_hp, 400.0);
}

const LITH: i32 = 21166;
const NEPHILIM: i32 = 21187;
const UNDEAD: i32 = 21139;

/// One room of a catacomb and one of a necropolis, with an undead for every group.
fn add_dungeon_rooms(world: &mut World) {
    for id in [LITH, NEPHILIM, UNDEAD] {
        register_npc_kind(world, id, "Monster");
    }
    let monster_group = |name: &str, npc_ids: &[i32]| SpawnGroup {
        name: Some(name.to_string()),
        spawn_by_default: false,
        picks_one_line: false,
        territories: Vec::new(),
        npcs: npc_ids
            .iter()
            .map(|&npc_id| NpcSpawnDef {
                npc_id,
                count: 1,
                loc: Some(FixedLoc {
                    x: 9000,
                    y: 9000,
                    z: 0,
                    heading: 0,
                }),
                respawn_secs: 60,
                respawn_random_secs: 0,
                chase_range: 0,
                db_save: false,
            })
            .collect(),
    };
    for seal in ["ssq_seal1", "ssq_seal2"] {
        world.data.spawn_data.spawns.push(SpawnTemplate {
            name: Some(seal.to_string()),
            file: "Catacombs/Room.xml".to_string(),
            ai: None,
            parameters: Default::default(),
            territories: Vec::new(),
            banned_territories: Vec::new(),
            groups: vec![
                monster_group("ssq_event", &[UNDEAD, LITH, NEPHILIM]),
                monster_group(&format!("{seal}_none"), &[UNDEAD]),
                monster_group(&format!("{seal}_dawn"), &[UNDEAD, LITH]),
                monster_group(&format!("{seal}_twilight"), &[UNDEAD, NEPHILIM]),
            ],
        });
    }
}

#[test]
fn the_dungeon_monsters_follow_the_owner_of_the_seal() {
    let (mut world, _db) = world_with(Period::Competition);
    add_dungeon_rooms(&mut world);
    load(&mut world);
    let monsters = |world: &mut World| [UNDEAD, LITH, NEPHILIM].map(|id| standing(world, id));
    assert_eq!(monsters(&mut world), [2, 2, 2], "both sides");

    world.seven_signs.period = Period::Results;
    seven_signs::spawns::update(&mut world);
    assert_eq!(monsters(&mut world), [0, 0, 0], "empty between the periods");

    world.seven_signs.period = Period::SealValidation;
    world.seven_signs.seal_owners[Seal::Avarice.index()] = Cabal::Dawn;
    seven_signs::spawns::update(&mut world);
    assert_eq!(
        monsters(&mut world),
        [2, 1, 0],
        "Dawn in the necropolis, nobody in the catacomb"
    );

    world.seven_signs.seal_owners[Seal::Gnosis.index()] = Cabal::Dusk;
    seven_signs::spawns::update(&mut world);
    seven_signs::spawns::update(&mut world);
    assert_eq!(monsters(&mut world), [2, 1, 1]);
}

/// Dawn's monsters are Lilim and Lith (21166-21186), Dusk's are Nephilim and Gigants
/// (21187-21207).
#[test]
fn every_dungeon_room_has_monsters_for_each_owner() {
    let data = crate::data::spawn_data::SpawnData::load_from("../../dist/game/");
    let is_dungeon = |room: &&SpawnTemplate| room.file.starts_with("Catacombs/");
    let rooms: Vec<_> = data.spawns.iter().filter(is_dungeon).collect();
    assert_eq!(rooms.len(), 429);
    for room in rooms {
        let name = room.name.as_deref().unwrap_or_default();
        assert_eq!(room.groups.len(), 4, "{name}");
        for group in &room.groups {
            assert!(!group.spawn_by_default && !group.npcs.is_empty(), "{name}");
            let owner = group.name.as_deref().unwrap_or_default();
            for npc in &group.npcs {
                let is_dawn = (21166..=21186).contains(&npc.npc_id);
                let is_dusk = (21187..=21207).contains(&npc.npc_id);
                assert!(!is_dawn || owner == "ssq_event" || owner.ends_with("_dawn"));
                assert!(!is_dusk || owner == "ssq_event" || owner.ends_with("_twilight"));
            }
        }
    }
}
