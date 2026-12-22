//! The timed spawns of `random_spawn` and the Seven Signs rule that switches
//! them on and off; the Mammon landing pages.

use super::*;
use crate::game_loop::seven_signs::spawns::{
    ANAKIM, CREST_OF_DAWN, CREST_OF_DUSK, LILITH, MAMMON_BLACKSMITH, MAMMON_MERCHANT,
    ORATOR_OF_REVELATIONS, PREACHER_OF_DOOM,
};
use crate::game_loop::{auto_spawn, seven_signs};
use crate::model::seven_signs::{Cabal, Period, Seal};
use crate::network::server_packets::sm_ids;
use models::entity::{random_spawn, random_spawn_loc};

const TANTAN: i32 = 32012;
const MERCHANT_SPOTS: [(i32, i32); 3] = [(1000, 0), (2000, 0), (3000, 0)];
const TICKS_PER_SECOND: u64 = 10;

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

/// CT_0's rows for one of each NPC, each standing at its own place.
fn ct0_rows() -> (Vec<random_spawn::Model>, Vec<random_spawn_loc::Model>) {
    let groups = vec![
        group(11, MAMMON_MERCHANT, -1, -1, true, true),
        group(12, MAMMON_BLACKSMITH, -1, -1, true, true),
        group(13, ORATOR_OF_REVELATIONS, 60, 0, false, false),
        group(41, PREACHER_OF_DOOM, 60, 0, false, false),
        group(82, CREST_OF_DUSK, 60, 0, false, false),
        group(83, CREST_OF_DAWN, 60, 0, false, false),
        group(110, LILITH, 86400, 0, false, false),
        group(111, ANAKIM, 86400, 0, false, false),
        group(133, TANTAN, 3_600_000, 0, false, true),
    ];
    let mut locations: Vec<_> = MERCHANT_SPOTS
        .iter()
        .map(|&(x, y)| spot(11, x, y))
        .collect();
    for (i, g) in groups.iter().enumerate().skip(1) {
        locations.push(spot(g.group_id, 0, 5000 * i as i32));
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

#[test]
fn every_group_starts_on_and_spawns_thirty_seconds_after_boot() {
    let (mut world, _db) = world_with(Period::SealValidation);
    let (groups, locations) = ct0_rows();
    auto_spawn::apply_loaded(&mut world, groups, locations);
    wait_seconds(&mut world, 29);
    assert_eq!(standing(&mut world, TANTAN), 0);
    wait_seconds(&mut world, 1);
    for id in [
        TANTAN,
        ORATOR_OF_REVELATIONS,
        LILITH,
        ANAKIM,
        MAMMON_MERCHANT,
    ] {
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
fn the_mammon_merchant_moves_every_hour() {
    let (mut world, _db) = world_with(Period::SealValidation);
    dawn_holds_avarice_and_gnosis(&mut world);
    world.force_roll(1);
    load(&mut world);
    wait_seconds(&mut world, 30);
    assert_eq!(
        insert_positions_for(&mut world, MAMMON_MERCHANT),
        vec![(2000, 0, 0)]
    );
    wait_seconds(&mut world, 3599);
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
        CREST_OF_DAWN,
    ] {
        assert_eq!(standing(&mut world, id), 1, "{id}");
    }
    assert_eq!(standing(&mut world, ANAKIM), 0);
    assert_eq!(standing(&mut world, CREST_OF_DUSK), 0);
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
fn strict_seven_signs_keeps_the_mammon_merchant_for_the_seal_holders() {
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
    world.cfg.feature.seven_signs_strict = true;
    drain(&mut rx);
    handle_action(&mut world, 1, &action_body(700, 0));
    handle_action(&mut world, 1, &action_body(700, 0));
    let out = drain(&mut rx);
    assert!(
        out.iter()
            .any(|p| sysmsg_id(p) == Some(sm_ids::ONLY_A_LORD_OF_DAWN_MAY_USE_THIS))
    );
    assert!(out.iter().all(|p| decode_npc_html(p).is_none()));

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
