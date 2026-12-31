//! The Grand Olympiad: registration, the weekly points, the matches, the end of the round,
//! and the Olympiad Manager.

use super::*;

use crate::model::Player;
use crate::model::olympiad::{CompetitionType, NobleStats};
use crate::network::server_packets::{opcodes, sm_ids};

/// `Olympiad.ini`'s `OlympiadStartPoints`.
const START_POINTS: i32 = 18;
/// The Duelist, a 3rd class (`FOURTH_CLASS_GROUP`) and a hero class.
const DUELIST: i32 = 88;
/// The Olympiad Gate Pass, the battle reward and the round's payout.
const GATE_PASS: i32 = 6651;

/// True if a `SystemMessage` (0x62) with `id` was sent.
fn got_sm(packets: &[Vec<u8>], id: i16) -> bool {
    packets.iter().any(|p| {
        p.len() >= 3 && p[0] == opcodes::SYSTEM_MESSAGE && i16::from_le_bytes([p[1], p[2]]) == id
    })
}

/// Whether a `SystemMessage` with this plain text was sent.
fn got_text(packets: &[Vec<u8>], text: &str) -> bool {
    let utf16: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    packets
        .iter()
        .any(|p| p.windows(utf16.len()).any(|w| w == utf16.as_slice()))
}

/// A noble Duelist, level 76, on the main class.
fn make_noble(
    world: &mut World,
    client_id: u32,
    object_id: i32,
) -> UnboundedReceiver<bytes::Bytes> {
    world
        .data
        .categories
        .insert_for_test("FOURTH_CLASS_GROUP", &[DUELIST]);
    let rx = ingame_player(world, client_id, object_id, 0, 0, 0);
    set_level_class(world, object_id, 76, DUELIST);
    world
        .objects
        .get_component_mut::<Player>(&object_id)
        .unwrap()
        .is_noble = true;
    rx
}

/// Open the competition window with plenty of time left to register.
fn open_games(world: &mut World) {
    world.olympiad.in_comp_period = true;
    world.olympiad.comp_end_tick = world.tick + 100_000; // ~2.7h at 100ms/tick
}

fn register(world: &mut World, oid: i32, kind: CompetitionType) -> bool {
    crate::game_loop::olympiad::register(world, oid, kind)
        == crate::game_loop::olympiad::Registration::Joined
}

#[test]
fn a_noble_registers_for_a_non_classed_match_with_the_start_points() {
    let (mut world, _tx, _db, _l) = test_world();
    open_games(&mut world);
    let mut rx = make_noble(&mut world, 1, 100);

    assert!(register(&mut world, 100, CompetitionType::NonClassed));
    assert_eq!(world.olympiad.non_class_registers, vec![100]);
    assert_eq!(world.olympiad.nobles[&100].points, START_POINTS);
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_HAVE_BEEN_REGISTERED_IN_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST_FOR_A_NON_CLASS_SPECIFIC_MATCH
    ));
}

#[test]
fn a_classed_registration_joins_the_list_of_the_class() {
    let (mut world, _tx, _db, _l) = test_world();
    open_games(&mut world);
    let mut rx = make_noble(&mut world, 1, 100);

    assert!(register(&mut world, 100, CompetitionType::Classed));
    assert_eq!(world.olympiad.class_registers[&DUELIST], vec![100]);
    let _ = drain(&mut rx);
    assert!(!register(&mut world, 100, CompetitionType::Classed));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_HAVE_ALREADY_JOINED_THE_WAITING_LIST_FOR_A_CLASS_SPECIFIC_MATCH
    ));
    // The list for class matches is checked first, whichever match was asked for.
    assert!(!register(&mut world, 100, CompetitionType::NonClassed));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_HAVE_ALREADY_JOINED_THE_WAITING_LIST_FOR_A_CLASS_SPECIFIC_MATCH
    ));
}

#[test]
fn registration_checks_run_in_ct0_order() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = make_noble(&mut world, 1, 100);

    assert!(!register(&mut world, 100, CompetitionType::NonClassed));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::THE_GRAND_OLYMPIAD_GAMES_ARE_NOT_CURRENTLY_IN_PROGRESS
    ));
    open_games(&mut world);

    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .is_noble = false;
    assert!(!register(&mut world, 100, CompetitionType::NonClassed));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::ONLY_NOBLESSE_CAN_PARTICIPATE_IN_THE_OLYMPIAD
    ));
    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .is_noble = true;

    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .class_id = 2;
    assert!(!register(&mut world, 100, CompetitionType::NonClassed));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_CANNOT_PARTICIPATE_IN_THE_GRAND_OLYMPIAD_GAMES_WITH_A_CHARACTER_IN_THEIR_SUBCLASS
    ));
    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .class_id = DUELIST;

    // Registration closes ten minutes before the window does.
    world.olympiad.comp_end_tick = world.tick + 5_000; // 8m20s left
    assert!(!register(&mut world, 100, CompetitionType::NonClassed));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::THE_REQUEST_TO_PARTICIPATE_IN_THE_GAME_CANNOT_BE_MADE_STARTING_FROM_10_MINUTES_BEFORE_THE_END_OF_THE_GAME
    ));
    open_games(&mut world);

    world
        .olympiad
        .nobles
        .insert(100, NobleStats::fresh(DUELIST, "P100".into(), 1));
    assert!(
        register(&mut world, 100, CompetitionType::NonClassed),
        "one point is enough"
    );
}

#[test]
fn a_noble_unregisters_unless_already_picked_for_a_game() {
    let (mut world, _tx, _db, _l) = test_world();
    open_games(&mut world);
    let mut rx = make_noble(&mut world, 1, 100);

    assert!(!crate::game_loop::olympiad::unregister(&mut world, 100));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_ARE_NOT_CURRENTLY_REGISTERED_ON_ANY_GRAND_OLYMPIAD_GAMES_WAITING_LIST
    ));
    register(&mut world, 100, CompetitionType::NonClassed);
    world.olympiad.in_competition.insert(100);
    assert!(!crate::game_loop::olympiad::unregister(&mut world, 100));
    assert!(got_text(
        &drain(&mut rx),
        "Can't deregister whilst you are already selected for a game"
    ));
    world.olympiad.in_competition.clear();
    assert!(crate::game_loop::olympiad::unregister(&mut world, 100));
    assert!(!world.olympiad.is_registered(100));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_HAVE_BEEN_REMOVED_FROM_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST
    ));
}

use crate::db::{DbCommand, OlympiadNobleRow, SavedOlympiadSeason};
use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_HOUR};
use crate::network::client_packets::opcodes as cop;

/// 2026-12-01 00:00 UTC. Unit tests run in UTC.
const DECEMBER: i64 = 20_788 * MILLIS_PER_DAY;
const JANUARY: i64 = DECEMBER + 31 * MILLIS_PER_DAY;

fn load_season(
    world: &mut World,
    start_ms: i64,
    weekly_bonuses_given: i32,
    nobles: Vec<OlympiadNobleRow>,
) {
    let season = SavedOlympiadSeason {
        cycle: 3,
        start_ms,
        weekly_bonuses_given,
    };
    crate::game_loop::olympiad::apply_loaded(world, season, nobles, Vec::new());
}

fn noble_row(char_id: i32, points: i32, comp_done: i32) -> OlympiadNobleRow {
    OlympiadNobleRow {
        char_id,
        name: format!("N{char_id}"),
        class_id: DUELIST,
        points,
        comp_done,
        comp_won: comp_done,
        comp_lost: 0,
        comp_drawn: 0,
    }
}

#[test]
fn a_restart_keeps_the_season_and_every_point() {
    let (mut world, _tx, mut db_rx, _l) = test_world();
    load_season(
        &mut world,
        DECEMBER,
        2,
        vec![noble_row(500, 45, 7), noble_row(501, 45, 0)],
    );
    assert_eq!(world.olympiad.nobles[&500].points, 45);
    assert_eq!(
        world.olympiad.nobles[&501].points, 45,
        "no cut without matches"
    );
    assert_eq!(world.olympiad.nobles[&500].name, "N500");

    crate::game_loop::olympiad::save_all(&world);
    let (season, nobles) = drain_db(&mut db_rx)
        .into_iter()
        .find_map(|c| match c {
            DbCommand::SaveOlympiad { season, nobles } => Some((season, nobles)),
            _ => None,
        })
        .expect("SaveOlympiad emitted");
    assert_eq!(
        season,
        SavedOlympiadSeason {
            cycle: 3,
            start_ms: DECEMBER,
            weekly_bonuses_given: 2
        }
    );
    let saved = nobles.iter().find(|n| n.char_id == 500).unwrap();
    assert_eq!((saved.points, saved.comp_won), (45, 7));
}

#[test]
fn a_new_server_starts_in_the_middle_of_this_months_season() {
    let (mut world, _tx, _db, _l) = test_world();
    load_season(&mut world, 0, 0, Vec::new());
    let start = world.olympiad.season_start_ms;
    assert_eq!(start.rem_euclid(MILLIS_PER_DAY), 0);
    assert!(commons::util::now_millis() - start < 31 * MILLIS_PER_DAY);
    world
        .olympiad
        .nobles
        .insert(500, NobleStats::fresh(DUELIST, "N".into(), START_POINTS));
    crate::game_loop::olympiad::advance(&mut world, commons::util::now_millis());
    assert_eq!(
        world.olympiad.nobles[&500].points, START_POINTS,
        "no points for weeks before the start"
    );
}

#[test]
fn the_match_hours_open_and_close_with_their_messages() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    load_season(&mut world, DECEMBER, 0, Vec::new());
    crate::game_loop::olympiad::advance(&mut world, DECEMBER + 18 * MILLIS_PER_HOUR);
    assert!(world.olympiad.in_comp_period);
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::SHARPEN_YOUR_SWORDS_TIGHTEN_THE_STITCHINGS_IN_YOUR_ARMOR_AND_MAKE_HASTE_TO_A_GRAND_OLYMPIAD_MANAGER_BATTLES_IN_THE_GRAND_OLYMPIAD_GAMES_ARE_NOW_TAKING_PLACE
    ));
    let ten_minutes_before_the_end = DECEMBER + 24 * MILLIS_PER_HOUR - 600_000;
    crate::game_loop::olympiad::advance(&mut world, ten_minutes_before_the_end);
    let registration_ended = sm_ids::THE_GRAND_OLYMPIAD_REGISTRATION_PERIOD_HAS_ENDED;
    assert!(got_sm(&drain(&mut rx), registration_ended));
    crate::game_loop::olympiad::advance(&mut world, ten_minutes_before_the_end + 1000);
    assert!(!got_sm(&drain(&mut rx), registration_ended), "said once");

    world.olympiad.non_class_registers.push(42);
    stage_match(&mut world, 300, 400, 20, 20);
    crate::game_loop::olympiad::advance(&mut world, DECEMBER + 24 * MILLIS_PER_HOUR);
    assert!(!world.olympiad.in_comp_period);
    assert!(world.olympiad.non_class_registers.is_empty());
    assert_eq!(
        world.olympiad.matches.len(),
        1,
        "the running match plays out"
    );
}

/// The server was off from day 3 to day 16: both missed weeks are paid, once.
#[test]
fn weekly_points_are_caught_up_after_downtime() {
    let (mut world, _tx, _db, _l) = test_world();
    load_season(&mut world, DECEMBER, 0, vec![noble_row(500, 10, 0)]);
    for _ in 0..2 {
        crate::game_loop::olympiad::advance(&mut world, DECEMBER + 15 * MILLIS_PER_DAY);
        assert_eq!(world.olympiad.nobles[&500].points, 16);
    }
}

/// The server was off at the end of December and starts on 9 January.
#[test]
fn a_season_that_ended_during_downtime_ends_at_the_start() {
    let (mut world, _tx, mut db_rx, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    load_season(
        &mut world,
        DECEMBER,
        4,
        vec![noble_row(100, 60, 15), noble_row(101, 30, 2)],
    );
    crate::game_loop::olympiad::advance(&mut world, JANUARY + 8 * MILLIS_PER_DAY);
    assert_eq!(world.olympiad.heroes, vec![(100, DUELIST)]);
    assert_eq!(
        (world.olympiad.current_cycle, world.olympiad.season_start_ms),
        (4, JANUARY)
    );
    for oid in [100, 101] {
        let noble = &world.olympiad.nobles[&oid];
        assert_eq!(
            (noble.points, noble.comp_done),
            (START_POINTS + 3, 0),
            "start points and one week"
        );
    }
    let out = drain(&mut rx);
    assert!(got_sm(
        &out,
        sm_ids::PERIOD_S1_OF_THE_GRAND_OLYMPIAD_GAMES_HAS_NOW_ENDED
    ));
    assert!(got_sm(
        &out,
        sm_ids::PERIOD_S1_OF_THE_GRAND_OLYMPIAD_GAMES_HAS_STARTED
    ));
    // The last save holds the new season, so a restart does not end it again.
    let last_save = drain_db(&mut db_rx)
        .into_iter()
        .rev()
        .find_map(|c| match c {
            DbCommand::SaveOlympiad { season, nobles } => Some((season, nobles)),
            _ => None,
        });
    let (season, nobles) = last_save.unwrap();
    assert_eq!(
        (season.cycle, season.start_ms, season.weekly_bonuses_given),
        (4, JANUARY, 1)
    );
    assert!(
        nobles.iter().all(|n| n.comp_done == 0),
        "last season's matches are gone from the database"
    );
}

#[test]
fn the_season_waits_for_the_last_match() {
    let (mut world, _tx, _db, _l) = test_world();
    load_season(&mut world, DECEMBER, 4, Vec::new());
    stage_match(&mut world, 100, 200, 20, 20);
    crate::game_loop::olympiad::advance(&mut world, JANUARY);
    assert_eq!(world.olympiad.current_cycle, 3);
    world.olympiad.matches.clear();
    crate::game_loop::olympiad::advance(&mut world, JANUARY + 1000);
    assert_eq!(world.olympiad.current_cycle, 4);
}

#[test]
fn a_gm_can_end_the_season_early() {
    let (mut world, _tx, _db, _l) = test_world();
    load_season(&mut world, DECEMBER, 0, Vec::new());
    stage_match(&mut world, 100, 200, 20, 20);
    assert!(!crate::game_loop::olympiad::request_season_end(&mut world));
    assert_eq!(world.olympiad.current_cycle, 3, "not during a match");
    world.olympiad.matches.clear();
    crate::game_loop::olympiad::advance(&mut world, DECEMBER + MILLIS_PER_DAY);
    assert_eq!(world.olympiad.current_cycle, 4);
    crate::game_loop::olympiad::advance(&mut world, DECEMBER + MILLIS_PER_DAY + 1000);
    assert_eq!(world.olympiad.current_cycle, 4, "once");
}

fn make_matches(world: &mut World) {
    crate::game_loop::olympiad::matches::make_matches(world);
}

/// Queue `count` online nobles (object ids 1000..) for a non-classed match.
fn queue_non_classed(world: &mut World, count: i32) {
    for oid in 1000..1000 + count {
        let _ = ingame_player(world, oid as u32, oid, 0, 0, 0);
        world
            .olympiad
            .nobles
            .insert(oid, NobleStats::fresh(DUELIST, format!("N{oid}"), 20));
        world.olympiad.non_class_registers.push(oid);
    }
}

#[test]
fn the_match_maker_needs_nine_non_classed_nobles_then_pairs_them_all() {
    let (mut world, _tx, _db, _l) = test_world();
    world.olympiad.in_comp_period = true;
    queue_non_classed(&mut world, 8);
    make_matches(&mut world);
    assert!(world.olympiad.matches.is_empty(), "eight are not enough");

    world.olympiad.non_class_registers.push(1008);
    let _ = ingame_player(&mut world, 1008, 1008, 0, 0, 0);
    world
        .olympiad
        .nobles
        .insert(1008, NobleStats::fresh(DUELIST, "N1008".into(), 20));
    make_matches(&mut world);
    assert_eq!(world.olympiad.matches.len(), 4, "nine nobles, four matches");
    let arenas: Vec<usize> = world.olympiad.matches.iter().map(|m| m.arena).collect();
    assert_eq!(arenas, vec![0, 1, 2, 3]);
    assert_eq!(
        world.olympiad.non_class_registers.len(),
        1,
        "the odd one waits"
    );
    world.olympiad.non_class_registers.clear();
    assert!(
        world
            .olympiad
            .matches
            .iter()
            .all(|m| m.kind == CompetitionType::NonClassed)
    );
}

#[test]
fn the_match_maker_pairs_a_ready_class() {
    let (mut world, _tx, _db, _l) = test_world();
    world.olympiad.in_comp_period = true;
    for oid in 1000..1005 {
        let _ = ingame_player(&mut world, oid as u32, oid, 0, 0, 0);
        world
            .olympiad
            .nobles
            .insert(oid, NobleStats::fresh(DUELIST, format!("N{oid}"), 20));
        world
            .olympiad
            .class_registers
            .entry(DUELIST)
            .or_default()
            .push(oid);
    }
    make_matches(&mut world);
    assert_eq!(
        world.olympiad.matches.len(),
        2,
        "five Duelists, two matches"
    );
    assert!(
        world
            .olympiad
            .matches
            .iter()
            .all(|m| m.kind == CompetitionType::Classed)
    );
    assert_eq!(world.olympiad.class_registers[&DUELIST].len(), 1);
}

/// Even stadiums (counted from 0) take a class first, odd ones the free list.
#[test]
fn both_kinds_of_match_share_the_stadiums() {
    let (mut world, _tx, _db, _l) = test_world();
    world.olympiad.in_comp_period = true;
    queue_non_classed(&mut world, 9);
    for oid in 2000..2006 {
        world
            .olympiad
            .class_registers
            .entry(DUELIST)
            .or_default()
            .push(oid);
    }
    make_matches(&mut world);
    let kinds: Vec<CompetitionType> = world.olympiad.matches.iter().map(|m| m.kind).collect();
    use CompetitionType::{Classed, NonClassed};
    assert_eq!(
        kinds,
        [
            Classed, NonClassed, Classed, NonClassed, Classed, NonClassed, NonClassed
        ]
    );
}

#[test]
fn waiting_nobles_are_warned_every_five_minutes() {
    let (mut world, _tx, _db, _l) = test_world();
    world.olympiad.in_comp_period = true;
    queue_non_classed(&mut world, 1);
    let mut rx = ingame_player(&mut world, 1000, 1000, 0, 0, 0);
    let delayed = sm_ids::THE_GAMES_MAY_BE_DELAYED_DUE_TO_AN_INSUFFICIENT_NUMBER_OF_PLAYERS_WAITING;
    world.olympiad.last_non_classed_delay_notice_tick = world.tick;
    world.tick += 2_999;
    make_matches(&mut world);
    assert!(!got_sm(&drain(&mut rx), delayed));
    world.tick += 1;
    make_matches(&mut world);
    assert!(got_sm(&drain(&mut rx), delayed));
    make_matches(&mut world);
    assert!(!got_sm(&drain(&mut rx), delayed));
}

/// Two online nobles with the given points, in a non-classed match in
/// stadium 0 that has not started its countdown. Returns A's receiver.
fn stage_match(
    world: &mut World,
    a: i32,
    b: i32,
    points_a: i32,
    points_b: i32,
) -> UnboundedReceiver<bytes::Bytes> {
    let rx_a = ingame_player(world, a as u32, a, 500, 500, 0);
    let _rx_b = ingame_player(world, b as u32, b, 600, 600, 0);
    for (oid, points) in [(a, points_a), (b, points_b)] {
        world
            .olympiad
            .nobles
            .insert(oid, NobleStats::fresh(DUELIST, format!("N{oid}"), points));
    }
    crate::game_loop::olympiad::start_match(world, 0, CompetitionType::NonClassed, a, b, 0);
    rx_a
}

/// Declare the gate pass and give the world item ids to mint it with.
fn with_gate_passes(world: &mut World) {
    add_quest_items(world, &[(GATE_PASS, "Olympiad Gate Pass", false)]);
    world.id_pool = 0x2000_0000..0x2000_1000;
}

fn position(world: &World, oid: i32) -> (i32, i32) {
    let p = world
        .objects
        .get_component::<crate::model::components::space::Position>(&oid)
        .unwrap();
    (p.x, p.y)
}

/// The other fighter of the staged match (100 against 200) lands the last blow.
fn kill(world: &mut World, oid: i32) {
    let killer = if oid == 100 { 200 } else { 100 };
    crate::game_loop::combat::player_receive_damage(world, oid, killer, 10_000_000.0);
}

/// 30 s until the teleport, 5 s, a countdown of 45 s, the fight, the result, and 40 s until
/// the way home.
#[test]
fn a_match_runs_from_the_countdown_to_the_trip_home() {
    let (mut world, _tx, _db, _l) = test_world();
    with_gate_passes(&mut world);
    let mut rx = stage_match(&mut world, 100, 200, 30, 20);

    advance_ticks(&mut world, 1);
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_WILL_BE_MOVED_TO_THE_OLYMPIAD_STADIUM_IN_S1_SECOND_S
    ));
    assert_eq!(
        position(&world, 100),
        (500, 500),
        "still home during the countdown"
    );

    advance_ticks(&mut world, 300);
    assert_eq!(
        position(&world, 100),
        (-21680, -21028),
        "the first fighter has a place of its own"
    );
    assert_eq!(position(&world, 200), (-19953, -21028));
    assert!(crate::game_loop::olympiad::in_match(&world, 100));
    assert!(
        !crate::game_loop::combat::pvp::is_player_auto_attackable(&world, 100, 200),
        "not before the fight"
    );

    advance_ticks(&mut world, 510);
    assert!(world.olympiad.matches[0].started, "the fight is on");
    let out = drain(&mut rx);
    assert!(got_sm(
        &out,
        sm_ids::THE_GRAND_OLYMPIAD_MATCH_WILL_START_IN_S1_SECOND_S
    ));
    assert!(got_sm(&out, sm_ids::THE_MATCH_HAS_STARTED_FIGHT));
    assert!(crate::game_loop::combat::pvp::is_player_auto_attackable(
        &world, 100, 200
    ));

    // B dies: A wins min(30, 20) / 5 = 4 points and 30 gate passes.
    kill(&mut world, 200);
    advance_ticks(&mut world, 12);
    let (a, b) = (&world.olympiad.nobles[&100], &world.olympiad.nobles[&200]);
    assert_eq!((a.points, a.comp_won, a.comp_done), (34, 1, 1));
    assert_eq!((b.points, b.comp_lost, b.comp_done), (16, 1, 1));
    assert_eq!(
        inv_count(&world, GATE_PASS),
        30,
        "a non-classed win pays 30 gate passes"
    );
    let out = drain(&mut rx);
    assert!(got_sm(&out, sm_ids::CONGRATULATIONS_S1_YOU_WIN_THE_MATCH));
    assert!(got_sm(
        &out,
        sm_ids::S1_HAS_EARNED_S2_POINTS_IN_THE_GRAND_OLYMPIAD_GAMES
    ));

    advance_ticks(&mut world, 405);
    assert!(world.olympiad.matches.is_empty(), "the stadium is free");
    assert_eq!(position(&world, 100), (500, 500), "home again");
    assert!(
        !crate::game_loop::helpers::is_dead(&world, 200),
        "the loser is revived"
    );
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_WILL_BE_MOVED_BACK_TO_TOWN_IN_S1_SECOND_S
    ));
}

/// Fast-forward a staged match to its fight.
fn start_fight(world: &mut World) {
    advance_ticks(world, 811);
    assert!(world.olympiad.matches[0].started);
}

#[test]
fn a_fight_without_damage_is_a_draw_and_both_lose_a_fifth() {
    let (mut world, _tx, _db, _l) = test_world();
    let _rx = stage_match(&mut world, 100, 200, 30, 20);
    start_fight(&mut world);
    world.olympiad.matches[0].deadline_tick = 0;
    advance_ticks(&mut world, 12);
    let (a, b) = (&world.olympiad.nobles[&100], &world.olympiad.nobles[&200]);
    assert_eq!((a.points, a.comp_drawn, a.comp_done), (24, 1, 1));
    assert_eq!((b.points, b.comp_drawn, b.comp_done), (16, 1, 1));
}

#[test]
fn a_noble_gone_before_the_port_forfeits_a_third() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = stage_match(&mut world, 100, 200, 30, 20);
    world.objects.despawn(&200);
    advance_ticks(&mut world, 302);
    assert!(world.olympiad.matches.is_empty(), "the match is cancelled");
    assert_eq!(world.olympiad.nobles[&200].points, 14, "20 - 20 / 3");
    assert_eq!(world.olympiad.nobles[&100].points, 30);
    assert_eq!(
        world.olympiad.nobles[&100].comp_done, 0,
        "a forfeit counts for nobody"
    );
    assert_eq!(position(&world, 100), (500, 500), "never ported");
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOUR_OPPONENT_DOES_NOT_MEET_THE_REQUIREMENTS_TO_DO_BATTLE_THE_MATCH_HAS_BEEN_CANCELLED
    ));
}

#[test]
fn a_fighter_who_logs_out_in_the_stadium_loses() {
    let (mut world, _tx, _db, _l) = test_world();
    with_gate_passes(&mut world);
    let _rx = stage_match(&mut world, 100, 200, 30, 20);
    start_fight(&mut world);
    crate::game_loop::olympiad::remove_disconnected_competitor(&mut world, 200);
    world.objects.despawn(&200);
    advance_ticks(&mut world, 12);
    assert_eq!(world.olympiad.nobles[&100].points, 34);
    assert_eq!(world.olympiad.nobles[&200].points, 16);
    let passes = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&100)
        .unwrap()
        .count_of(GATE_PASS);
    assert_eq!(passes, 30, "the win is paid like any other");
    advance_ticks(&mut world, 405);
    assert!(world.olympiad.matches.is_empty());
    assert_eq!(position(&world, 100), (500, 500));
}

#[test]
fn a_classed_match_moves_a_third_of_the_points() {
    let (mut world, _tx, _db, _l) = test_world();
    with_gate_passes(&mut world);
    let _rx = stage_match(&mut world, 100, 200, 30, 21);
    world.olympiad.matches[0].kind = CompetitionType::Classed;
    start_fight(&mut world);
    kill(&mut world, 200);
    advance_ticks(&mut world, 12);
    assert_eq!(world.olympiad.nobles[&100].points, 37, "+ min(10, 21 / 3)");
    let passes = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&100)
        .unwrap()
        .count_of(GATE_PASS);
    assert_eq!(passes, 50, "a classed win pays 50");
}

/// A hero fights without the hero skills
/// and the auto-shots, and gets the skills back after the match.
#[test]
fn a_hero_fights_without_hero_skills_and_auto_shots() {
    use crate::model::components::skills::SkillBook;
    let (mut world, _tx, _db, _l) = test_world();
    world
        .data
        .skill_trees
        .set_hero_skills_for_test(vec![(395, 1)]);
    let mut rx = stage_match(&mut world, 100, 200, 30, 20);
    {
        let p = world.objects.get_component_mut::<Player>(&100).unwrap();
        p.is_hero = true;
        p.auto_shots.push(1835);
        p.charge_shot(crate::model::ShotType::Soulshots);
    }
    world
        .objects
        .get_component_mut::<SkillBook>(&100)
        .unwrap()
        .0
        .insert(395, 1);
    let has_hero_skill = |world: &World| {
        world
            .objects
            .get_component::<SkillBook>(&100)
            .unwrap()
            .0
            .contains_key(&395)
    };

    advance_ticks(&mut world, 302);
    assert!(crate::game_loop::olympiad::in_match(&world, 100));
    assert!(!has_hero_skill(&world), "no hero skills in the stadium");
    let p = world.objects.get_component::<Player>(&100).unwrap();
    assert!(p.auto_shots.is_empty() && !p.is_charged_shot(crate::model::ShotType::Soulshots));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::THE_AUTOMATIC_USE_OF_S1_HAS_BEEN_DEACTIVATED
    ));

    advance_ticks(&mut world, 510);
    kill(&mut world, 200);
    advance_ticks(&mut world, 12 + 405);
    assert!(world.olympiad.matches.is_empty());
    assert!(has_hero_skill(&world), "the hero skills come back");
}

/// The siege skills of a clan leader share the clan-skill channel a match
/// empties; without them the leader could not take a castle until a relog.
#[test]
fn a_clan_leader_keeps_the_siege_skills_after_a_match() {
    const SEAL_OF_RULER: i32 = 246;
    const BUILD_HEADQUARTERS: i32 = 247;
    let (mut world, _tx, _db, _l) = test_world();
    let _rx = stage_match(&mut world, 100, 200, 30, 20);
    clans_tests::install_clan(&mut world, 0x3000_0078, &[100]);
    crate::game_loop::clans::set_clan_level(&mut world, 0x3000_0078, 4);
    let has_siege_skills = |world: &World| {
        [SEAL_OF_RULER, BUILD_HEADQUARTERS]
            .iter()
            .all(|&id| has_clan_skill(world, 100, id))
    };
    assert!(has_siege_skills(&world));

    advance_ticks(&mut world, 302 + 510);
    kill(&mut world, 200);
    advance_ticks(&mut world, 12 + 405);
    assert!(world.olympiad.matches.is_empty());
    assert!(has_siege_skills(&world));
}

/// `OlympiadEnchantLimit`: in the stadium the stat formulas read an enchant
/// above the limit as the limit, and the full enchant counts again after.
#[test]
fn the_enchant_limit_caps_gear_during_a_match() {
    use crate::data::item_data::kinds::{CrystalType, ItemKind};
    use crate::data::item_data::template::ItemTemplate;
    use crate::model::components::stats::CombatStats;
    use crate::model::inventory::Inventory;
    const SWORD: i32 = 7701;
    const SWORD_OID: i32 = 0x1000_0001;
    let (mut world, _tx, _db, _l) = test_world();
    world.cfg.olympiad.enchant_limit = 3;
    world.data.item_data.insert_for_test(ItemTemplate {
        item_id: SWORD,
        name: "Sword".into(),
        kind: ItemKind::Weapon,
        body_part: crate::data::item_data::SLOT_R_HAND,
        crystal_type: CrystalType::A,
        ..ItemTemplate::for_test()
    });
    let _rx = stage_match(&mut world, 100, 200, 30, 20);
    let set_enchant = |world: &mut World, level: i32| {
        world
            .objects
            .get_component_mut::<Inventory>(&100)
            .unwrap()
            .set_enchant_level(SWORD_OID, level);
        crate::game_loop::helpers::recalculate_player_stats(world, 100);
        world
            .objects
            .get_component::<CombatStats>(&100)
            .unwrap()
            .p_atk
    };
    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&100).unwrap();
        inv.add_item(&data.item_data, SWORD_OID, SWORD, 1);
        inv.equip_item(&data.item_data, SWORD_OID);
    }
    let p_atk_at_3 = set_enchant(&mut world, 3);
    let p_atk_at_10 = set_enchant(&mut world, 10);
    assert!(
        p_atk_at_10 > p_atk_at_3,
        "the enchant counts outside a match"
    );

    advance_ticks(&mut world, 302);
    assert!(crate::game_loop::olympiad::in_match(&world, 100));
    let p_atk = world
        .objects
        .get_component::<CombatStats>(&100)
        .unwrap()
        .p_atk;
    assert_eq!(p_atk, p_atk_at_3, "+10 counts as +3 in the stadium");

    advance_ticks(&mut world, 510);
    kill(&mut world, 200);
    advance_ticks(&mut world, 12 + 405);
    assert!(world.olympiad.matches.is_empty());
    let p_atk = world
        .objects
        .get_component::<CombatStats>(&100)
        .unwrap()
        .p_atk;
    assert_eq!(
        p_atk, p_atk_at_10,
        "the full enchant is back after the match"
    );
}

#[test]
fn only_the_opponent_is_attackable_and_only_in_the_fight() {
    let (mut world, _tx, _db, _l) = test_world();
    let _rx = stage_match(&mut world, 100, 200, 30, 20);
    let _rx_c = ingame_player(&mut world, 3, 300, 0, 0, 0);
    start_fight(&mut world);
    use crate::game_loop::combat::pvp::is_player_auto_attackable;
    assert!(is_player_auto_attackable(&world, 100, 200));
    assert!(
        !is_player_auto_attackable(&world, 100, 300),
        "a bystander is not"
    );
}

/// Ctrl does not help: during the countdown and after the end nobody can be attacked.
#[test]
fn a_forced_attack_works_only_during_the_fight() {
    fn attacks(world: &mut World) -> bool {
        world
            .objects
            .remove_component::<crate::model::components::combat::Intent>(&100);
        handle_attack_request(world, 100, &attack_request_body(200));
        world
            .objects
            .has_component::<crate::model::components::combat::Intent>(&100)
    }
    use crate::game_loop::combat::pvp::may_never_attack;
    let (mut world, _tx, _db, _l) = test_world();
    let _rx = stage_match(&mut world, 100, 200, 30, 20);
    advance_ticks(&mut world, 400);
    assert!(
        may_never_attack(&world, 100, 200) && !attacks(&mut world),
        "the countdown"
    );

    start_fight(&mut world);
    assert!(
        !may_never_attack(&world, 100, 200) && attacks(&mut world),
        "the fight"
    );

    world.olympiad.matches[0].deadline_tick = 0;
    advance_ticks(&mut world, 12);
    assert!(
        may_never_attack(&world, 100, 200) && !attacks(&mut world),
        "the end"
    );
}

/// The exact class, at least 9 matches and a win; a tie with the runner-up on
/// points, wins and matches crowns nobody.
#[test]
fn a_hero_needs_nine_matches_a_win_and_no_equal() {
    let (mut world, _tx, _db, _l) = test_world();
    insert_noble(&mut world, 100, 88, 50, 9, 1);
    insert_noble(&mut world, 101, 88, 40, 20, 10);
    insert_noble(&mut world, 102, 88, 99, 8, 8); // too few matches
    insert_noble(&mut world, 103, 2, 99, 20, 20); // the 2nd-class parent does not count
    insert_noble(&mut world, 200, 89, 30, 9, 3);
    insert_noble(&mut world, 201, 89, 30, 9, 3); // tied: no hero
    let mut heroes = crate::game_loop::olympiad::compute_heroes(&world);
    heroes.sort_unstable();
    assert_eq!(heroes, vec![(100, 88)]);
}

/// Insert a noble record with the given competition record.
fn insert_noble(world: &mut World, oid: i32, class: i32, points: i32, done: i32, won: i32) {
    let mut n = NobleStats::fresh(class, format!("N{oid}"), START_POINTS);
    n.points = points;
    n.comp_done = done;
    n.comp_won = won;
    world.olympiad.nobles.insert(oid, n);
}

/// Points from 50 to 1000 count, a new hero gets 300 more, and the points of a
/// noble who is offline go to the database.
#[test]
fn the_season_end_banks_gate_pass_points() {
    use crate::model::components::player::PlayerVariables;
    let (mut world, _tx, mut db_rx, _l) = test_world();
    let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    insert_noble(&mut world, 100, 88, 50, 9, 5); // hero
    insert_noble(&mut world, 101, 88, 49, 8, 5); // one point short
    insert_noble(&mut world, 102, 91, 1200, 2, 0); // few matches do not matter
    insert_noble(&mut world, 103, 90, 20, 9, 1); // hero below 50 points
    crate::game_loop::olympiad::request_season_end(&mut world);

    let banked = world
        .objects
        .get_component::<PlayerVariables>(&100)
        .unwrap()
        .get_int(crate::game_loop::olympiad::UNCLAIMED_POINTS_VAR, 0);
    assert_eq!(banked, 350);
    let mut offline: Vec<(i32, String)> = drain_db(&mut db_rx)
        .into_iter()
        .filter_map(|c| match c {
            DbCommand::StoreCharVar { char_id, value, .. } => Some((char_id, value)),
            _ => None,
        })
        .collect();
    offline.sort();
    assert_eq!(
        offline,
        [(102, "1000".to_string()), (103, "300".to_string())]
    );
}

/// The ten best of last season with 9 matches or more, best first.
#[test]
fn the_ranking_shows_last_seasons_best_ten() {
    let (mut world, _tx, _db, _l) = test_world();
    insert_noble(&mut world, 100, 88, 90, 9, 1);
    insert_noble(&mut world, 101, 88, 120, 11, 9);
    insert_noble(&mut world, 102, 88, 500, 8, 3); // too few matches
    insert_noble(&mut world, 103, 89, 999, 20, 20);
    assert!(
        crate::game_loop::olympiad::class_leader_board(&world, 88).is_empty(),
        "nothing before a season end"
    );
    crate::game_loop::olympiad::request_season_end(&mut world);
    assert_eq!(
        crate::game_loop::olympiad::class_leader_board(&world, 88),
        vec!["N101", "N100"]
    );

    world.olympiad.eom_nobles.clear();
    for i in 0..12 {
        world.olympiad.eom_nobles.push(crate::db::OlympiadEomRow {
            class_id: 88,
            name: format!("Z{i:02}"),
            points: 50,
            comp_done: 10,
            comp_won: 5,
        });
    }
    assert_eq!(
        crate::game_loop::olympiad::class_leader_board(&world, 88).len(),
        10
    );
}

// ---------------------------------------------------------------------------
// The rules inside the stadium
// ---------------------------------------------------------------------------

/// A client packet: the opcode, then the fields.
fn send(world: &mut World, client_id: u32, opcode: u8, body: &[u8]) {
    let mut data = vec![opcode];
    data.extend_from_slice(body);
    on_packet(world, client_id, data);
}

/// No death window, no lost exp, no way to town, and the loser stands again in
/// the stadium as soon as the match is decided.
#[test]
fn losing_a_match_is_no_ordinary_death() {
    let (mut world, _tx, _db, _l) = test_world();
    with_gate_passes(&mut world);
    let mut rx = stage_match(&mut world, 100, 200, 30, 20);
    start_fight(&mut world);
    let exp = world.objects.get_component::<Player>(&100).unwrap().exp;
    drain(&mut rx);
    kill(&mut world, 100);
    assert!(crate::game_loop::helpers::is_dead(&world, 100));
    let in_stadium = position(&world, 100);
    send(
        &mut world,
        100,
        cop::REQUEST_RESTART_POINT,
        &0i32.to_le_bytes(),
    );
    advance_ticks(&mut world, 12);
    assert_eq!(position(&world, 100), in_stadium, "no way to town");
    assert!(!drain(&mut rx).iter().any(|p| p[0] == opcodes::DIE));
    assert!(
        !crate::game_loop::helpers::is_dead(&world, 100),
        "back on the feet with the result"
    );
    assert_eq!(
        world.objects.get_component::<Player>(&100).unwrap().exp,
        exp
    );
    assert_eq!(world.olympiad.nobles[&100].comp_lost, 1);
}

#[test]
fn more_damage_wins_when_the_time_runs_out() {
    let (mut world, _tx, _db, _l) = test_world();
    with_gate_passes(&mut world);
    let _rx = stage_match(&mut world, 100, 200, 30, 20);
    start_fight(&mut world);
    for oid in [100, 200] {
        let vitals = &mut world.objects.get_component_mut::<Vitals>(&oid).unwrap();
        (vitals.max_hp, vitals.cur_hp) = (1000, 1000.0);
    }
    crate::game_loop::combat::player_receive_damage(&mut world, 100, 200, 5.0);
    crate::game_loop::combat::player_receive_damage(&mut world, 200, 100, 3.0);
    let m = &world.olympiad.matches[0];
    assert_eq!((m.damage_by_a, m.damage_by_b), (3.0, 5.0));
    world.olympiad.matches[0].deadline_tick = 0;
    advance_ticks(&mut world, 12);
    assert_eq!(world.olympiad.nobles[&200].comp_won, 1);
    assert_eq!(
        (
            world.olympiad.nobles[&100].points,
            world.olympiad.nobles[&200].points
        ),
        (26, 24)
    );
}

#[test]
fn a_win_moves_at_least_one_point() {
    let (mut world, _tx, _db, _l) = test_world();
    with_gate_passes(&mut world);
    let _rx = stage_match(&mut world, 100, 200, 30, 1);
    start_fight(&mut world);
    kill(&mut world, 200);
    advance_ticks(&mut world, 12);
    assert_eq!(
        (
            world.olympiad.nobles[&100].points,
            world.olympiad.nobles[&200].points
        ),
        (31, 0)
    );
}

/// An escape scroll does nothing either if its cast began before the teleport.
#[test]
fn nobody_escapes_from_a_match() {
    const UNSTUCK: i32 = 52;
    let (mut world, _tx, _db, _l) = test_world();
    world.data.skill_data = dist::skills_owned();
    world.data.map_region = crate::data::MapRegionData::load_from(crate::data::DIST_GAME);
    let mut rx = stage_match(&mut world, 100, 200, 30, 20);
    advance_ticks(&mut world, 302);
    let in_stadium = position(&world, 100);
    drain(&mut rx);
    send(
        &mut world,
        100,
        cop::BYPASS_USER_CMD,
        &UNSTUCK.to_le_bytes(),
    );
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::AT_THE_CURRENT_TIME_THE_UNSTUCK_COMMAND_CANNOT_BE_USED_PLEASE_SEND_IN_A_PETITION
    ));
    const SCROLL_OF_ESCAPE_SKILL: i32 = 2013;
    let escape = crate::game_loop::skills::skill_by_id(&world, SCROLL_OF_ESCAPE_SKILL, 1).unwrap();
    assert!(crate::game_loop::skills::conditions::check_cast(&world, 100, &escape, 100).is_err());
    crate::game_loop::skills::effects::apply_skill_effects(&mut world, 100, 100, &escape);
    // A party recall from outside does not pull a fighter out either.
    let _rx_c = ingame_player(&mut world, 3, 300, 0, 0, 0);
    crate::game_loop::skills::effects::apply_skill_effects(&mut world, 300, 100, &escape);
    assert_eq!(position(&world, 100), in_stadium);
}

#[test]
fn a_fighter_who_is_teleporting_or_watching_forfeits() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = stage_match(&mut world, 100, 200, 30, 20);
    advance_ticks(&mut world, 295);
    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .teleporting = true;
    advance_ticks(&mut world, 8);
    assert!(world.olympiad.matches.is_empty());
    assert_eq!(world.olympiad.nobles[&100].points, 20, "30 - 30 / 3");
    assert_eq!(world.olympiad.nobles[&200].points, 20);
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD_DURING_TELEPORT
    ));
}

/// A present fighter whose opponent does not come keeps the buffs.
#[test]
fn a_cancelled_match_takes_nothing_from_the_one_who_came() {
    use crate::model::components::skills::Buffs;
    let (mut world, _tx, _db, _l) = test_world();
    let _rx = stage_match(&mut world, 100, 200, 30, 20);
    let buff = model::skill::active_buff::ActiveBuff {
        skill_id: 1204,
        ..test_buff()
    };
    world.objects.add_components(&100, Buffs(vec![buff]));
    world.objects.despawn(&200);
    advance_ticks(&mut world, 302);
    assert!(world.olympiad.matches.is_empty());
    assert_eq!(
        world.objects.get_component::<Buffs>(&100).unwrap().0.len(),
        1
    );
}

#[test]
fn blessed_spiritshots_are_refused_in_a_match() {
    use crate::data::item_data::kinds::ItemHandler;
    const BLESSED_SPIRITSHOT: i32 = 3947;
    let (mut world, _tx, _db, _l) = test_world();
    add_quest_items(
        &mut world,
        &[(BLESSED_SPIRITSHOT, "Blessed Spiritshot: No Grade", true)],
    );
    let mut shot = world
        .data
        .item_data
        .get(BLESSED_SPIRITSHOT)
        .unwrap()
        .clone();
    shot.handler = ItemHandler::BlessedSpiritShot;
    world.data.item_data.insert_for_test(shot);
    let mut rx = stage_match(&mut world, 100, 200, 30, 20);
    {
        let World { objects, data, .. } = &mut world;
        objects
            .get_component_mut::<crate::model::inventory::Inventory>(&100)
            .unwrap()
            .add_item(&data.item_data, 0x1000_0009, BLESSED_SPIRITSHOT, 10);
    }
    advance_ticks(&mut world, 302);
    drain(&mut rx);
    let refused = sm_ids::YOU_CANNOT_USE_THAT_ITEM_IN_A_GRAND_OLYMPIAD_GAMES_MATCH;
    let mut use_item = 0x1000_0009i32.to_le_bytes().to_vec();
    use_item.extend(0i32.to_le_bytes());
    send(&mut world, 100, cop::USE_ITEM, &use_item);
    assert!(got_sm(&drain(&mut rx), refused));

    let mut auto_shot = BLESSED_SPIRITSHOT.to_le_bytes().to_vec();
    auto_shot.extend(1i32.to_le_bytes());
    crate::game_loop::items::handle_request_auto_soul_shot(&mut world, 100, &auto_shot);
    assert!(got_sm(&drain(&mut rx), refused));
    assert!(
        world
            .objects
            .get_component::<Player>(&100)
            .unwrap()
            .auto_shots
            .is_empty()
    );
}

#[test]
fn a_fighter_cannot_trade() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = stage_match(&mut world, 100, 200, 30, 20);
    advance_ticks(&mut world, 302);
    drain(&mut rx);
    send(&mut world, 100, cop::TRADE_REQUEST, &200i32.to_le_bytes());
    assert!(got_text(
        &drain(&mut rx),
        "You cannot trade during Olympiad."
    ));
}

/// A cubic from Mass Summon Cubic goes, a fighter's own cubic stays.
#[test]
fn cubics_from_others_stay_outside() {
    use crate::game_loop::skills::cubic::{Cubics, give_cubic};
    use crate::model::skill::effects::CubicChances;
    const STORM_CUBIC: i32 = 1;
    const VAMPIRIC_CUBIC: i32 = 2;
    let (mut world, _tx, _db, _l) = test_world();
    world.data.cubic_data = crate::data::CubicData::load_from(crate::data::DIST_GAME);
    world.id_pool = 0x4300_0000..0x4300_0100;
    let _rx = stage_match(&mut world, 100, 200, 30, 20);
    let chances = CubicChances {
        attack: 0,
        heal: [0; 3],
    };
    let cubics = |world: &World| world.objects.get_component::<Cubics>(&100).unwrap().ids();
    give_cubic(&mut world, 100, 100, STORM_CUBIC, 1, chances);
    crate::game_loop::skills::cubic::remove_cubics_given_by_others(&mut world, 100);
    assert_eq!(cubics(&world), [STORM_CUBIC]);
    // Without Cubic Mastery there is only room for one.
    give_cubic(&mut world, 200, 100, VAMPIRIC_CUBIC, 1, chances);
    assert_eq!(cubics(&world), [VAMPIRIC_CUBIC]);
    crate::game_loop::skills::cubic::remove_cubics_given_by_others(&mut world, 100);
    assert!(cubics(&world).is_empty());
}

/// Both see the opponent's HP bar, refreshed during the fight, each with the
/// opponent's own side.
#[test]
fn the_hp_bars_follow_the_fight() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = stage_match(&mut world, 100, 200, 30, 20);
    start_fight(&mut world);
    drain(&mut rx);
    advance_ticks(&mut world, 11);
    let bars = drain(&mut rx)
        .into_iter()
        .find(|p| is_ex(p, server_packets::opcodes::EX_OLYMPIAD_USER_INFO))
        .expect("the opponent's bars");
    assert_eq!(bars[3], 2);
    assert_eq!(i32::from_le_bytes(bars[4..8].try_into().unwrap()), 200);
}

// ---------------------------------------------------------------------------
// The Grand Olympiad Manager (31688)
// ---------------------------------------------------------------------------

fn manager_world() -> (
    World,
    db::CmdRx,
    UnboundedReceiver<LoginLinkCommand>,
    UnboundedReceiver<bytes::Bytes>,
) {
    let (mut world, db_rx, link) = quest_test_world();
    add_test_npc(&mut world, 700, 31688, "OlympiadManager", 70, 0, 0, 0);
    open_games(&mut world);
    let rx = make_noble(&mut world, 1, 100);
    (world, db_rx, link, rx)
}

fn bypass(world: &mut World, command: &str) {
    bypass_from_open_page(world, 1, &format!("npc_700_{command}"));
}

fn page(rx: &mut UnboundedReceiver<bytes::Bytes>) -> String {
    drain(rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .unwrap_or_default()
}

#[test]
fn only_a_noble_is_greeted_with_the_page_to_take_part() {
    let (mut world, _db, _l, mut rx) = manager_world();
    for (is_noble, file) in [
        (true, "data/html/olympiad/noble_main.htm"),
        (false, "data/html/default/31688.htm"),
    ] {
        let player = world.objects.get_component_mut::<Player>(&100).unwrap();
        player.is_noble = is_noble;
        crate::game_loop::combat::target::show_chat_window(&mut world, 1, 700, 0);
        assert_eq!(page(&mut rx), dist_page(file, 700));
    }
}

/// The page of the monument has the button to claim the title, and the button works.
#[test]
fn a_chosen_hero_claims_the_title_from_the_first_page_of_the_monument() {
    let (mut world, _db, _l, mut rx) = manager_world();
    add_test_npc(&mut world, 701, 31690, "OlympiadManager", 70, 0, 0, 0);
    crate::game_loop::combat::target::show_chat_window(&mut world, 1, 701, 0);
    assert_eq!(
        page(&mut rx),
        dist_page("data/html/default/31690.htm", 701),
        "an ordinary noble"
    );

    world.olympiad.heroes.push((100, DUELIST));
    world
        .objects
        .add_components(&100, crate::model::components::player::LastFolkNpc(701));
    crate::game_loop::combat::target::show_chat_window(&mut world, 1, 701, 0);
    let first_page = page(&mut rx);
    assert_eq!(
        first_page,
        dist_page("data/html/olympiad/hero_main.htm", 701)
    );
    let button = "Script MonumentOfHeroes HeroClaim";
    assert!(first_page.contains(button));
    bypass_from_open_page(&mut world, 1, button);
    assert!(page(&mut rx).contains("HeroReceive"));
    bypass_from_open_page(&mut world, 1, "Script MonumentOfHeroes HeroReceive");
    assert!(world.olympiad.is_hero(100));
}

#[test]
fn the_manager_serves_the_noble_pages() {
    let (mut world, _db, _l, mut rx) = manager_world();
    bypass(&mut world, "OlympiadDesc 0");
    assert_eq!(
        page(&mut rx),
        dist_page("data/html/olympiad/noble_main.htm", 700)
    );
    bypass(&mut world, "OlympiadDesc 1a");
    assert_eq!(
        page(&mut rx),
        dist_page("data/html/olympiad/noble_desc1a.htm", 700)
    );
    bypass(&mut world, "OlympiadNoble 4");
    drain(&mut rx);
    bypass(&mut world, "OlympiadNoble 3");
    let points = page(&mut rx);
    assert!(
        points.contains("18") && !points.contains("%points%"),
        "the noble's points"
    );
}

#[test]
fn the_manager_refuses_a_subclass_and_a_non_noble() {
    let (mut world, _db, _l, mut rx) = manager_world();
    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .class_id = 2;
    bypass(&mut world, "OlympiadNoble 4");
    assert_eq!(
        page(&mut rx),
        dist_page("data/html/olympiad/noble_desc5.htm", 700)
    );
    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .class_id = DUELIST;
    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .is_noble = false;
    bypass(&mut world, "OlympiadNoble 4");
    assert_eq!(
        page(&mut rx),
        dist_page("data/html/olympiad/noble_desc6.htm", 700)
    );
    assert!(!world.olympiad.is_registered(100));
}

#[test]
fn the_manager_registers_and_unregisters() {
    let (mut world, _db, _l, _rx) = manager_world();
    bypass(&mut world, "OlympiadNoble 5");
    assert_eq!(world.olympiad.class_registers[&DUELIST], vec![100]);
    bypass(&mut world, "OlympiadNoble 1");
    assert!(!world.olympiad.is_registered(100));
    bypass(&mut world, "OlympiadNoble 4");
    assert_eq!(world.olympiad.non_class_registers, vec![100]);
}

#[test]
fn the_manager_tells_a_noble_without_points() {
    let (mut world, _db, _l, mut rx) = manager_world();
    world
        .olympiad
        .nobles
        .insert(100, NobleStats::fresh(DUELIST, "P100".into(), 0));
    bypass(&mut world, "OlympiadNoble 4");
    assert_eq!(
        page(&mut rx),
        dist_page("data/html/olympiad/noble_nopoints1.htm", 700)
    );
    assert!(!world.olympiad.is_registered(100));
}

#[test]
fn the_manager_pays_the_banked_points_in_gate_passes() {
    use crate::model::components::player::PlayerVariables;
    let (mut world, _db, _l, mut rx) = manager_world();
    with_gate_passes(&mut world);
    bypass(&mut world, "OlympiadNoble 6");
    assert_eq!(
        page(&mut rx),
        dist_page("data/html/olympiad/noble_nopoints.htm", 700)
    );
    world
        .objects
        .get_component_mut::<PlayerVariables>(&100)
        .unwrap()
        .set_int(crate::game_loop::olympiad::UNCLAIMED_POINTS_VAR, 7);
    bypass(&mut world, "OlympiadNoble 6");
    assert_eq!(
        page(&mut rx),
        dist_page("data/html/olympiad/noble_settle.htm", 700)
    );
    bypass(&mut world, "OlympiadNoble 10");
    assert_eq!(inv_count(&world, GATE_PASS), 7000, "1000 passes a point");
    bypass(&mut world, "OlympiadNoble 10");
    assert_eq!(inv_count(&world, GATE_PASS), 7000, "paid once");
}

#[test]
fn the_manager_lists_the_matches_and_the_ranking() {
    let (mut world, _db, _l, mut rx) = manager_world();
    insert_noble(&mut world, 300, 88, 90, 9, 1);
    crate::game_loop::olympiad::request_season_end(&mut world);
    drain(&mut rx);
    bypass(&mut world, "Olympiad 2_88");
    let html = page(&mut rx);
    assert!(html.contains("N300") && !html.contains("%rank1%") && !html.contains("%place15%"));
    bypass(&mut world, "Olympiad 1");
    let html = page(&mut rx);
    assert!(!html.contains("%title1%") && html.contains("&$906;"));
}

#[test]
fn the_manager_sends_the_hero_list() {
    let (mut world, _db, _l, mut rx) = manager_world();
    world.olympiad.heroes.push((555, 88));
    world.olympiad.hero_counts.insert(555, 3);
    world.olympiad.hero_info.insert(
        555,
        model::olympiad::HeroInfo {
            name: "Aragorn".into(),
            clan_id: 0,
            message: String::new(),
        },
    );
    bypass(&mut world, "Olympiad 4");
    let pkt = drain(&mut rx)
        .into_iter()
        .find(|p| is_ex(p, server_packets::opcodes::EX_HERO_LIST))
        .expect("ExHeroList was sent");
    assert_eq!(i32::from_le_bytes(pkt[3..7].try_into().unwrap()), 1);
}

// ---------------------------------------------------------------------------
// Heroes: the crown on boot, the diary and the fight history
// ---------------------------------------------------------------------------

fn hero_row(
    char_id: i32,
    class_id: i32,
    count: i32,
    claimed: bool,
    played: bool,
) -> crate::db::HeroRow {
    crate::db::HeroRow {
        char_id,
        class_id,
        count,
        name: format!("H{char_id}"),
        clan_id: 0,
        message: "<b>Fear</b> me".into(),
        claimed,
        played,
    }
}

fn fight_row(
    one: i32,
    two: i32,
    winner: i32,
    start: i64,
) -> models::entity::olympiad_fights::Model {
    models::entity::olympiad_fights::Model {
        char_one_id: one,
        char_two_id: two,
        char_one_class: 88,
        char_two_class: 89,
        winner,
        start,
        time: 95_000,
        classed: 1,
    }
}

/// A world with the real html pages and a player on client 1.
fn hero_world() -> (World, db::CmdRx, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _tx, db_rx, _l) = test_world();
    world.data.root = crate::data::DIST_GAME.to_string();
    let rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    for (name, id) in [("Hero", 555), ("Rival", 300)] {
        world.char_ids_by_name.insert(name.to_lowercase(), id);
    }
    (world, db_rx, rx)
}

fn hero_page(
    world: &mut World,
    rx: &mut UnboundedReceiver<bytes::Bytes>,
    command: &str,
) -> Option<String> {
    drain(rx);
    handle_request_bypass_to_server(world, 1, &bypass_body(command));
    drain(rx).iter().find_map(|p| decode_npc_html(p))
}

/// `Hero.init`: the `played` rows are the crown, every row keeps its count.
#[test]
fn the_boot_load_crowns_the_played_heroes_and_keeps_every_count() {
    let (mut world, _db, _rx) = hero_world();
    crate::game_loop::olympiad::apply_heroes_loaded(
        &mut world,
        vec![
            hero_row(555, 88, 2, true, true),
            hero_row(556, 89, 4, true, false),
        ],
        vec![],
        vec![],
    );
    assert_eq!(world.olympiad.heroes, vec![(555, 88)]);
    assert!(world.olympiad.is_hero(555) && !world.olympiad.is_hero(556));
    assert_eq!(
        world.olympiad.hero_counts[&556], 4,
        "a past hero's count is kept for a re-crown"
    );
    assert!(
        world.olympiad.hero_diary.contains_key(&555)
            && !world.olympiad.hero_diary.contains_key(&556)
    );
}

/// `Hero.showHeroFights`: the fights from before this month, oldest first,
/// with the totals; one against a deleted character is left out.
#[test]
fn the_match_link_shows_the_hero_fight_history() {
    let (mut world, _db, mut rx) = hero_world();
    let day = crate::game_loop::time::MILLIS_PER_DAY;
    crate::game_loop::olympiad::apply_heroes_loaded(
        &mut world,
        vec![hero_row(555, 88, 1, true, true)],
        vec![],
        vec![
            fight_row(555, 300, 1, 10 * day),
            fight_row(300, 555, 1, 11 * day),
            fight_row(555, 300, 0, 12 * day),
            fight_row(555, 999, 1, 13 * day), // no such character
            fight_row(555, 300, 1, commons::util::now_millis()), // this month
        ],
    );
    let html = hero_page(&mut world, &mut rx, "_match?class=88&page=1").expect("the history page");
    assert!(html.contains("Hero"), "{html}");
    assert!(html.contains("1 Wins 1 Ties 1 Losses"), "{html}");
    // The offline name table keeps names lower-cased.
    assert_eq!(html.matches("vs rival (").count(), 3, "{html}");
    let first = html.find("1970-01-11 00:00").unwrap();
    let second = html.find("1970-01-12 00:00").unwrap();
    assert!(first < second, "oldest first");
    assert!(html.contains(">victory<") && html.contains(">loss<") && html.contains(">draw<"));
    assert!(html.contains("(01:35)"), "the fight lasted 95 s");
    assert!(
        !html.contains("%buttprev%") && !html.contains("bypass _match"),
        "one page"
    );
    assert!(
        hero_page(&mut world, &mut rx, "_match?class=89&page=1").is_none(),
        "no hero of that class"
    );
}

/// Html tags are removed from the hero's words.
#[test]
fn the_diary_link_shows_the_deeds_newest_first() {
    let (mut world, _db, mut rx) = hero_world();
    let hour = 3_600_000;
    crate::game_loop::olympiad::apply_heroes_loaded(
        &mut world,
        vec![hero_row(555, 88, 1, true, true)],
        vec![(555, hour, 2, 0), (555, 5 * hour, 3, 999)],
        vec![],
    );
    let html = hero_page(&mut world, &mut rx, "_diary?class=88&page=1").expect("the diary page");
    assert!(
        html.contains("Fear me") && !html.contains("<b>Fear"),
        "{html}"
    );
    let newest = html.find("1970-01-01 05:xx").unwrap();
    let oldest = html.find("1970-01-01 01:xx").unwrap();
    assert!(newest < oldest, "newest first");
    assert!(html.contains("Gained Hero status"));
}

/// `Hero.resetData` at the round end: a new hero has no diary or history
/// until they claim; the claim reads them back (`loadDiary`, `loadFights`)
/// and clears the hero's words.
#[test]
fn a_new_hero_gets_the_pages_on_claiming() {
    use crate::db::DbCommand;
    let (mut world, mut db_rx, mut rx) = hero_world();
    insert_noble(&mut world, 555, 88, 50, 15, 5);
    crate::game_loop::olympiad::request_season_end(&mut world);
    assert_eq!(world.olympiad.heroes, vec![(555, 88)]);
    assert!(
        hero_page(&mut world, &mut rx, "_diary?class=88&page=1").is_none(),
        "unclaimed: no page"
    );
    assert!(hero_page(&mut world, &mut rx, "_match?class=88&page=1").is_none());

    let _hero_rx = ingame_player(&mut world, 5, 555, 0, 0, 0);
    drain_db(&mut db_rx);
    world.olympiad.hero_info.get_mut(&555).unwrap().message = "old words".into();
    crate::game_loop::olympiad::claim_hero(&mut world, 555);
    let sent = drain_db(&mut db_rx);
    let diary_at = sent.iter().position(|c| {
        matches!(
            c,
            DbCommand::SaveHeroDiary {
                char_id: 555,
                action: 2,
                ..
            }
        )
    });
    let load_at = sent
        .iter()
        .position(|c| matches!(c, DbCommand::LoadHeroRecords { char_id: 555 }));
    assert!(
        diary_at.unwrap() < load_at.unwrap(),
        "the reload comes after the new entry"
    );
    assert_eq!(world.olympiad.hero_info[&555].message, "");

    crate::game_loop::olympiad::apply_hero_records_loaded(
        &mut world,
        555,
        vec![(555, 1, 2, 0)],
        vec![],
    );
    let html = hero_page(&mut world, &mut rx, "_diary?class=88&page=1").expect("claimed: the page");
    assert!(html.contains("Gained Hero status"));
    assert!(hero_page(&mut world, &mut rx, "_match?class=88&page=1").is_some());

    crate::game_loop::olympiad::save_hero_messages(&world);
    assert!(drain_db(&mut db_rx).iter().any(|c| matches!(
        c,
        DbCommand::SaveHeroMessages { messages } if messages == &vec![(555, String::new())]
    )));
}

/// An online former hero loses their hero items, the
/// offline ones go in the database, and past heroes keep their rows.
#[test]
fn the_round_end_takes_the_former_heroes_items() {
    use crate::db::DbCommand;
    use crate::model::inventory::Inventory;
    let (mut world, mut db_rx, _rx) = hero_world();
    add_quest_items(&mut world, &[(6611, "Infinity Blade", false)]);
    {
        let World { objects, data, .. } = &mut world;
        objects
            .get_component_mut::<Inventory>(&100)
            .unwrap()
            .add_item(&data.item_data, 0x1000_0002, 6611, 1);
    }
    world.olympiad.heroes = vec![(100, 88)];
    crate::game_loop::olympiad::request_season_end(&mut world);
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&100)
            .unwrap()
            .count_of(6611),
        0
    );
    assert!(
        drain_db(&mut db_rx)
            .iter()
            .any(|c| matches!(c, DbCommand::DeleteHeroItems))
    );
}

/// The nobles in the party of the killer get the raid boss in their diary.
#[test]
fn a_raid_kill_goes_in_the_nobles_diaries() {
    use crate::db::DbCommand;
    let (mut world, mut db_rx, _rx) = hero_world();
    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .is_noble = true;
    world.olympiad.hero_diary.insert(100, Vec::new());
    drain_db(&mut db_rx);
    crate::game_loop::olympiad::record_raid_kill(&mut world, 25001, 100);
    assert!(drain_db(&mut db_rx).iter().any(|c| matches!(
        c,
        DbCommand::SaveHeroDiary {
            char_id: 100,
            action: 1,
            param: 25001,
            ..
        }
    )));
    assert_eq!(world.olympiad.hero_diary[&100].len(), 1);

    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .is_noble = false;
    crate::game_loop::olympiad::record_raid_kill(&mut world, 25001, 100);
    assert!(drain_db(&mut db_rx).is_empty(), "not a noble: nothing");
}

// ---------------------------------------------------------------------------
// Observer mode
// ---------------------------------------------------------------------------

/// A spectator goes to the stadium's centre as a hidden observer and comes
/// back to where they stood.
#[test]
fn olympiad_observer_round_trip() {
    use crate::model::components::player::OlympiadObserver;
    let (mut world, _tx, _db, _l) = test_world();
    world.olympiad.in_comp_period = true;
    let mut rx = ingame_player(&mut world, 3, 300, 1000, 1000, 0);
    drain(&mut rx);

    crate::game_loop::olympiad::enter_observer(&mut world, 3, 300, 4);
    assert!(crate::game_loop::olympiad::is_observing(&world, 300));
    assert_eq!(
        world
            .objects
            .get_component::<OlympiadObserver>(&300)
            .unwrap()
            .return_pos,
        (1000, 1000, 0)
    );
    assert_eq!(
        position(&world, 300),
        (-87512, -224987),
        "stadium 5's centre"
    );
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| is_ex(p, server_packets::opcodes::EX_OLYMPIAD_MODE) && p.get(3) == Some(&3))
    );

    crate::game_loop::olympiad::leave_observer(&mut world, 3, 300);
    assert!(!crate::game_loop::olympiad::is_observing(&world, 300));
    let offset = world.cfg.character.teleport_offset();
    let (x, y) = position(&world, 300);
    assert!((x - 1000).abs() <= offset && (y - 1000).abs() <= offset);
}

/// `OlympiadStadiumZone`: a fighter stays and is told it is a combat zone,
/// anyone else who walks in is sent to town; the stadium is no-restart, no
/// landing and no Summon Friend.
#[test]
fn the_stadium_keeps_only_fighters_and_observers() {
    use crate::data::zone_data::ZoneKind;
    use crate::model::components::space::ZoneFlags;
    let (mut world, _tx, _db, _l) = test_world();
    world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
    world.data.map_region = crate::data::MapRegionData::load_from(crate::data::DIST_GAME);
    let stadium = crate::game_loop::olympiad::matches::STADIUMS[0];
    let (x, y, z) = stadium.spectators;
    assert!(world.data.zone_data.in_no_landing_zone(x, y, z));
    assert!(world.data.zone_data.in_no_summon_friend_zone(x, y, z));

    let mut rx = stage_match(&mut world, 100, 200, 30, 20);
    advance_ticks(&mut world, 302);
    let (first_x, first_y, _) = stadium.first_fighter;
    assert_eq!(position(&world, 100), (first_x, first_y));
    crate::game_loop::death::handle_appearing(&mut world, 100);
    let flags = *world.objects.get_component::<ZoneFlags>(&100).unwrap();
    assert!(flags.contains(ZoneKind::Pvp) && flags.contains(ZoneKind::NoRestart));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_HAVE_ENTERED_A_COMBAT_ZONE
    ));

    let _rx_c = ingame_player(&mut world, 3, 300, 0, 0, 0);
    crate::game_loop::death::teleport_player(&mut world, 300, x, y, z);
    crate::game_loop::death::handle_appearing(&mut world, 3);
    let (ox, oy) = position(&world, 300);
    assert!(
        (ox - x).abs() > 5000 || (oy - y).abs() > 5000,
        "an outsider is sent to town, got ({ox}, {oy})"
    );
}

/// `OlympiadArenaChange` moves an observer between stadiums and does nothing
/// for anyone else.
#[test]
fn the_arena_change_link_only_moves_an_observer() {
    let (mut world, _tx, _db, _l) = test_world();
    world.olympiad.in_comp_period = true;
    let _rx = ingame_player(&mut world, 3, 300, 1000, 1000, 0);
    handle_request_bypass_to_server(&mut world, 3, &bypass_body("OlympiadArenaChange 4"));
    assert!(
        !crate::game_loop::olympiad::is_observing(&world, 300),
        "not an observer"
    );
    assert_eq!(position(&world, 300), (1000, 1000));

    crate::game_loop::olympiad::enter_observer(&mut world, 3, 300, 0);
    handle_request_bypass_to_server(&mut world, 3, &bypass_body("OlympiadArenaChange 4"));
    assert_eq!(
        position(&world, 300),
        (-87512, -224987),
        "moved to stadium 5"
    );
}

/// A spectator leaves the party, cannot act on the match, and a GM who was
/// invulnerable before is so again afterwards.
#[test]
fn a_spectator_only_watches() {
    use crate::model::components::player::AdminFlags;
    let (mut world, _tx, _db, _l) = test_world();
    world.olympiad.in_comp_period = true;
    let mut rx = ingame_player(&mut world, 3, 300, 1000, 1000, 0);
    let _rx_b = ingame_player(&mut world, 4, 400, -87628, -225021, -3331);
    crate::game_loop::helpers::update_admin_flags(&mut world, 300, |f| f.invul = true);
    crate::game_loop::olympiad::enter_observer(&mut world, 3, 300, 4);
    drain(&mut rx);

    send(&mut world, 3, cop::REQUEST_ITEM_LIST, &[]);
    assert!(!drain(&mut rx).iter().any(|p| p[0] == opcodes::ITEM_LIST));
    let mut click = 400i32.to_le_bytes().to_vec();
    click.extend([0; 13]);
    send(&mut world, 3, cop::ACTION, &click);
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::OBSERVERS_CANNOT_PARTICIPATE
    ));

    crate::game_loop::olympiad::leave_observer(&mut world, 3, 300);
    let flags = *world.objects.get_component::<AdminFlags>(&300).unwrap();
    assert!(flags.invul && !flags.hidden);
    send(&mut world, 3, cop::REQUEST_ITEM_LIST, &[]);
    assert!(drain(&mut rx).iter().any(|p| p[0] == opcodes::ITEM_LIST));
}

#[test]
fn a_waiting_noble_cannot_observe() {
    let (mut world, _tx, _db, _l) = test_world();
    world.olympiad.in_comp_period = true;
    let mut rx = ingame_player(&mut world, 3, 300, 0, 0, 0);
    world.olympiad.non_class_registers.push(300);
    crate::game_loop::olympiad::enter_observer(&mut world, 3, 300, 0);
    assert!(!crate::game_loop::olympiad::is_observing(&world, 300));
    assert!(got_sm(
        &drain(&mut rx),
        sm_ids::YOU_MAY_NOT_OBSERVE_A_GRAND_OLYMPIAD_GAMES_MATCH_WHILE_YOU_ARE_ON_THE_WAITING_LIST
    ));
}

#[test]
fn match_start_strips_active_buffs() {
    use crate::model::components::skills::Buffs;
    use crate::model::skill::active_buff::ActiveBuff;
    let (mut world, _tx, _db, _l) = test_world();
    let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    let buff = ActiveBuff {
        skill_id: 1204, // Wind Walk
        abnormal_type: "SPEED_UP_SHORT".into(),
        abnormal_level: 1,
        ..test_buff()
    };
    world.objects.add_components(&100, Buffs(vec![buff]));

    crate::game_loop::olympiad::strip_buffs(&mut world, 100);

    assert!(
        world
            .objects
            .get_component::<Buffs>(&100)
            .unwrap()
            .0
            .iter()
            .all(|b| b.passive),
        "no active buffs survive entering the arena"
    );
}

#[test]
fn heroes_persist_and_apply_on_login() {
    use crate::db::{DbCommand, HeroRow};
    let (mut world, _tx, mut db_rx, _l) = test_world();
    world
        .data
        .categories
        .insert_for_test("FOURTH_CLASS_GROUP", &[88]);

    // Boot-load an existing hero crowned twice before.
    crate::game_loop::olympiad::apply_heroes_loaded(
        &mut world,
        vec![HeroRow {
            char_id: 100,
            class_id: 88,
            count: 2,
            name: "Aragorn".into(),
            clan_id: 0,
            message: String::new(),
            // Collected at the monument in an earlier session — only a *claimed*
            // crown carries hero status across a login.
            claimed: true,
            played: true,
        }],
        vec![],
        vec![],
    );
    assert!(world.olympiad.is_hero(100), "loaded into the crown");

    // On login the crowned character regains hero status.
    let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    crate::game_loop::olympiad::on_enter_world(&mut world, 100);
    assert!(
        world.objects.get_component::<Player>(&100).unwrap().is_hero,
        "hero status re-applied on login"
    );

    // A fresh round re-crowns them; the count increments and is persisted.
    insert_noble(&mut world, 100, 88, 50, 15, 5);
    crate::game_loop::olympiad::request_season_end(&mut world);
    let heroes = drain_db(&mut db_rx)
        .into_iter()
        .find_map(|c| match c {
            DbCommand::SaveHeroes { heroes } => Some(heroes),
            _ => None,
        })
        .expect("SaveHeroes emitted");
    assert_eq!(heroes.len(), 1);
    assert_eq!(heroes[0].char_id, 100);
    assert_eq!(heroes[0].count, 3, "third crowning");
    assert!(
        !heroes[0].claimed,
        "a re-crown must be collected again at the monument"
    );
    assert!(
        world.olympiad.is_unclaimed_hero(100) && !world.olympiad.is_hero(100),
        "the live crown is unclaimed too"
    );
}

// ---------------------------------------------------------------------------
// Monument of Heroes (31690) — hero reward claims
// ---------------------------------------------------------------------------

fn monument_world() -> (
    World,
    db::CmdRx,
    UnboundedReceiver<LoginLinkCommand>,
    UnboundedReceiver<bytes::Bytes>,
) {
    let (mut world, db_rx, link) = quest_test_world();
    add_test_npc(&mut world, 701, 31690, "Folk", 70, 0, 0, 0);
    world
        .data
        .categories
        .insert_for_test("THIRD_CLASS_GROUP", &[2]);
    let rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    set_level_class(&mut world, 100, 55, 2);
    (world, db_rx, link, rx)
}

#[test]
fn monument_hero_claims_rewards() {
    let (mut world, _db, _l, mut rx) = monument_world();
    world.olympiad.heroes.push((100, 2)); // crowned hero
    // The rewards need a crown that the hero has already claimed.
    world.olympiad.claimed_heroes.insert(100);

    // Items without a template cannot be given.
    add_quest_items(
        &mut world,
        &[
            (6611, "Infinity Sword", false),
            (6842, "Hero Circlet", false),
        ],
    );

    // Pick an Infinity weapon from the list.
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes 6611");
    assert_eq!(
        inv_count(&world, 6611),
        1,
        "hero received the Infinity Blade"
    );
    // A weapon id not on the list hands over nothing.
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes 9999");
    assert_eq!(inv_count(&world, 9999), 0, "a non-list id gives nothing");

    // The circlet, once.
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes HeroCirclet");
    assert_eq!(inv_count(&world, 6842), 1, "hero received the circlet");
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes HeroCirclet");
    assert_eq!(inv_count(&world, 6842), 1, "the circlet is not duplicated");
    drain(&mut rx);
}

#[test]
fn monument_non_hero_is_refused() {
    let (mut world, _db, _l, mut rx) = monument_world();
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes HeroCirclet");
    assert_eq!(inv_count(&world, 6842), 0, "a non-hero gets no circlet");
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("a page was served");
    let want = dist_page(
        "data/scripts/ai/others/MonumentOfHeroes/not_a_hero.htm",
        701,
    );
    assert_eq!(html, want);
}

#[test]
fn monument_gives_only_one_weapon() {
    let (mut world, _db, _l, _rx) = monument_world();
    world.olympiad.heroes.push((100, 2));
    world.olympiad.claimed_heroes.insert(100);
    add_quest_items(
        &mut world,
        &[
            (6611, "Infinity Blade", false),
            (6612, "Infinity Cleaver", false),
        ],
    );
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes 6611");
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes 6612");
    assert_eq!((inv_count(&world, 6611), inv_count(&world, 6612)), (1, 0));
}

/// Claiming the crown needs level 76.
#[test]
fn monument_hero_claim_needs_level_76() {
    let (mut world, _db, _l, mut rx) = monument_world();
    world.olympiad.heroes.push((100, 2));
    drain(&mut rx);
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes HeroClaim");
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .unwrap_or_default();
    assert_eq!(
        html,
        dist_page(
            "data/scripts/ai/others/MonumentOfHeroes/no_hero_status.htm",
            701
        )
    );

    set_level_class(&mut world, 100, 76, 2);
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes HeroClaim");
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .unwrap_or_default();
    assert_eq!(
        html,
        dist_page(
            "data/scripts/ai/others/MonumentOfHeroes/receive_hero.htm",
            701
        )
    );
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes HeroReceive");
    assert!(world.olympiad.is_hero(100), "the crown is claimed");
}

/// `receive_hero.htm` stays open after the claim and keeps its button valid,
/// and every claim pays the clan: a second `HeroReceive` must pay nothing.
#[test]
fn monument_hero_receive_cannot_be_repeated() {
    let (mut world, _db, _l, mut rx) = monument_world();
    world.olympiad.heroes.push((100, 2));
    set_level_class(&mut world, 100, 76, 2);
    let clan_id = hero_clan(&mut world, 100, 5);
    world
        .objects
        .add_components(&100, crate::model::components::player::LastFolkNpc(701));
    bypass_from_open_page(&mut world, 1, "npc_701_Quest MonumentOfHeroes HeroClaim");
    drain(&mut rx);

    let receive = bypass_body("Script MonumentOfHeroes HeroReceive");
    handle_request_bypass_to_server(&mut world, 1, &receive);
    assert!(world.olympiad.is_hero(100), "the crown is claimed");
    let reputation = world.clans[&clan_id].reputation_score;
    assert_eq!(reputation, world.cfg.feature.hero_points);

    handle_request_bypass_to_server(&mut world, 1, &receive);
    assert_eq!(
        world.clans[&clan_id].reputation_score, reputation,
        "no second payment"
    );
}

#[test]
fn hero_diary_window_renders_with_the_deed_list() {
    let (mut world, _tx, _rx, _l) = test_world();
    world.data.root = crate::data::DIST_GAME.to_string();
    // A crowned hero (class 88) with a "Gained Hero status" diary entry.
    world.olympiad.heroes.push((100, 88));
    world.olympiad.hero_info.insert(
        100,
        model::olympiad::HeroInfo {
            name: "Aragorn".into(),
            message: "For Gondor".into(),
            clan_id: 0,
        },
    );
    world.olympiad.hero_diary.insert(
        100,
        vec![model::olympiad::DiaryEntry {
            time: 1_700_000_000_000,
            action: 2,
            param: 0,
        }],
    );

    let mut rx = ingame_player(&mut world, 1, 500, 0, 0, 0);
    drain(&mut rx);
    add_test_npc(&mut world, 600, 31690, "Folk", 70, 0, 0, 0);

    crate::game_loop::olympiad::show_hero_diary(&mut world, 1, "?class=88&page=1");

    let pkts = drain(&mut rx);
    // An NpcHtmlMessage went out carrying the hero's name (UTF-16LE 'A').
    assert!(
        pkts.iter().any(|p| p.windows(2).any(|w| w == [0x41, 0x00])),
        "the diary window was sent with the hero name"
    );
}

/// A new hero has no hero status until they claim it at the Monument of Heroes, or a GM
/// uses `//givehero`. The claim also gives `HeroPoints` to the clan.
#[test]
fn a_crowned_hero_has_no_status_until_they_claim_it() {
    use crate::db::DbCommand;
    let (mut world, _tx, mut db_rx, _l) = test_world();
    world
        .data
        .categories
        .insert_for_test("FOURTH_CLASS_GROUP", &[88]);
    let mut rx = ingame_player(&mut world, 1, 100, 0, 0, 0);

    // Crown them, as the round end does.
    insert_noble(&mut world, 100, 88, 50, 15, 5);
    crate::game_loop::olympiad::request_season_end(&mut world);
    assert!(world.olympiad.is_unclaimed_hero(100), "crowned, unclaimed");
    assert!(!world.olympiad.is_hero(100), "not a hero yet");

    // Logging in grants nothing while the crown is unclaimed.
    crate::game_loop::olympiad::on_enter_world(&mut world, 100);
    assert!(
        !world.objects.get_component::<Player>(&100).unwrap().is_hero,
        "an unclaimed crown carries no hero status"
    );

    // A clan of level 5+ is paid the hero reputation on the claim.
    let clan_id = hero_clan(&mut world, 100, 5);
    let before = world.clans[&clan_id].reputation_score;
    drain(&mut rx);
    drain_db(&mut db_rx);

    crate::game_loop::olympiad::claim_hero(&mut world, 100);

    assert!(world.olympiad.is_hero(100), "claimed");
    assert!(
        world.objects.get_component::<Player>(&100).unwrap().is_hero,
        "hero status granted"
    );
    assert_eq!(
        world.clans[&clan_id].reputation_score,
        before + world.cfg.feature.hero_points,
        "the clan is paid HeroPoints"
    );
    let cmds = drain_db(&mut db_rx);
    assert!(
        cmds.iter()
            .any(|c| matches!(c, DbCommand::ClaimHero { char_id: 100 })),
        "the claim is persisted"
    );
    assert!(
        cmds.iter()
            .any(|c| matches!(c, DbCommand::SaveHeroDiary { char_id: 100, .. })),
        "the diary records the deed"
    );
    let out = drain(&mut rx);
    assert!(
        out.iter().any(|p| p[0] == opcodes::SOCIAL_ACTION),
        "the hero animation is broadcast"
    );
}

/// A level-`level` clan holding `member`, returning its id.
fn hero_clan(world: &mut World, member: i32, level: i32) -> i32 {
    let clan_id = 0x4200_0001;
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: "Heroes".into(),
            leader_id: member,
            level,
            reputation_score: 0,
            castle_id: 0,
            members: vec![model::clan::ClanMember {
                level: 80,
                class_id: 88,
                power_grade: 1,
                ..clan_member_p(member)
            }],
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
        },
    );
    if let Some(p) = world.objects.get_component_mut::<Player>(&member) {
        p.clan_id = clan_id;
    }
    clan_id
}
