//! The Seven Signs core: the weekly schedule, the period changes, the seals,
//! the Seal of Strife skills, the record window and the saves.

use super::*;
use crate::db::DbCommand;
use crate::game_loop::seven_signs;
use crate::model::components::skills::SealOfStrifeSkill;
use crate::model::seven_signs::{Cabal, Period, Seal, SignsPlayer, StoneCounts};
use crate::network::server_packets::{opcodes, sm_ids};

/// Monday 2026-12-21 00:00 UTC.
const MONDAY_MS: i64 = 1_797_811_200_000;
const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 24 * HOUR_MS;
const DAWN_PLAYER: i32 = 100;
const DUSK_PLAYER: i32 = 101;
const VICTOR_OF_WAR: i32 = 5074;
const VANQUISHED_OF_WAR: i32 = 5075;
const RECORD_OF_SEVEN_SIGNS: i32 = 5707;

fn signed(cabal: Cabal, seal: Seal) -> SignsPlayer {
    SignsPlayer {
        cabal,
        seal: seal as i32,
        ..SignsPlayer::default()
    }
}

/// Two online players, one per side, with the Seven Signs loaded.
fn two_sides() -> (
    World,
    db::CmdRx,
    UnboundedReceiver<bytes::Bytes>,
    UnboundedReceiver<bytes::Bytes>,
) {
    let (mut world, db_rx, _link) = quest_test_world();
    world.data.skill_data = crate::data::SkillData::load_from_with(crate::data::DIST_GAME, true);
    let dawn_rx = ingame_player(&mut world, 1, DAWN_PLAYER, 0, 0, 0);
    let dusk_rx = ingame_player(&mut world, 2, DUSK_PLAYER, 100, 0, 0);
    world.seven_signs.loaded = true;
    world.seven_signs.current_cycle = 1;
    world.forced_now_millis = Some(MONDAY_MS + 18 * HOUR_MS);
    world.seven_signs.next_period_change_ms = MONDAY_MS + 18 * HOUR_MS;
    (world, db_rx, dawn_rx, dusk_rx)
}

fn messages(out: &[Vec<u8>]) -> Vec<i16> {
    out.iter().filter_map(|p| sysmsg_id(p)).collect()
}

fn strife_skill(world: &World, player: i32) -> Option<i32> {
    world
        .objects
        .get_component::<SealOfStrifeSkill>(&player)
        .map(|s| s.0)
}

#[test]
fn a_long_period_ends_on_the_next_monday_evening() {
    let competition = Period::Competition;
    let monday_evening = MONDAY_MS + 18 * HOUR_MS;
    assert_eq!(
        seven_signs::next_period_change_ms(competition, MONDAY_MS + 17 * HOUR_MS),
        monday_evening,
        "on Monday before 18:00 it is today"
    );
    assert_eq!(
        seven_signs::next_period_change_ms(competition, monday_evening + 15 * 60_000),
        monday_evening + 7 * DAY_MS,
        "after 18:00 it is next week"
    );
    assert_eq!(
        seven_signs::next_period_change_ms(competition, MONDAY_MS - DAY_MS + 12 * HOUR_MS),
        monday_evening,
        "on Sunday it is tomorrow"
    );
    assert_eq!(
        seven_signs::next_period_change_ms(competition, MONDAY_MS + 3 * DAY_MS + 30_000),
        monday_evening + 7 * DAY_MS + 30_000,
        "the seconds carry over"
    );
}

#[test]
fn a_short_period_lasts_fifteen_minutes() {
    let from = MONDAY_MS + 18 * HOUR_MS;
    assert_eq!(
        seven_signs::next_period_change_ms(Period::Results, from),
        from + 15 * 60_000
    );
}

#[test]
fn a_period_change_missed_while_offline_runs_at_boot() {
    let (mut world, _db, _a, _b) = two_sides();
    world.seven_signs.period = Period::Competition;
    world.seven_signs.last_save_ms = MONDAY_MS - DAY_MS;
    world.forced_now_millis = Some(MONDAY_MS + 19 * HOUR_MS);
    seven_signs::schedule_at_boot(&mut world);
    advance_ticks(&mut world, 1);
    assert_eq!(world.seven_signs.period, Period::Results);
}

#[test]
fn a_period_change_still_ahead_waits() {
    let (mut world, _db, _a, _b) = two_sides();
    world.seven_signs.period = Period::Competition;
    world.seven_signs.last_save_ms = MONDAY_MS + 19 * HOUR_MS;
    world.forced_now_millis = Some(MONDAY_MS + 20 * HOUR_MS);
    seven_signs::schedule_at_boot(&mut world);
    advance_ticks(&mut world, 10);
    assert_eq!(world.seven_signs.period, Period::Competition);
    assert_eq!(
        world.seven_signs.next_period_change_ms,
        MONDAY_MS + 7 * DAY_MS + 18 * HOUR_MS
    );
}

#[test]
fn the_winning_side_claims_a_seal_with_35_percent_of_its_votes() {
    let (mut world, _db, _a, _b) = two_sides();
    let state = &mut world.seven_signs;
    state.dawn_stone_score = 300;
    state.dusk_stone_score = 100;
    state.players.insert(1, signed(Cabal::Dawn, Seal::Avarice));
    state.players.insert(2, signed(Cabal::Dawn, Seal::Gnosis));
    state.players.insert(3, signed(Cabal::Dawn, Seal::Gnosis));
    state.dawn_seal_votes = [1, 2, 0];
    assert_eq!(state.leading_cabal(), Cabal::Dawn);
    assert_eq!(
        state.new_seal_owner(Seal::Avarice),
        Cabal::None,
        "1 of 3 is 33%"
    );
    assert_eq!(
        state.new_seal_owner(Seal::Gnosis),
        Cabal::Dawn,
        "2 of 3 is 67%"
    );
    assert_eq!(state.new_seal_owner(Seal::Strife), Cabal::None);
}

#[test]
fn an_owner_keeps_its_seal_with_10_percent_unless_the_winner_claims_it() {
    let (mut world, _db, _a, _b) = two_sides();
    let state = &mut world.seven_signs;
    state.seal_owners[Seal::Strife.index()] = Cabal::Dawn;
    state.dusk_stone_score = 100;
    state.players.insert(1, signed(Cabal::Dawn, Seal::Strife));
    state.players.insert(2, signed(Cabal::Dusk, Seal::Avarice));
    state.dawn_seal_votes = [0, 0, 1];
    state.dusk_seal_votes = [1, 0, 0];
    assert_eq!(state.leading_cabal(), Cabal::Dusk);
    assert_eq!(
        state.new_seal_owner(Seal::Strife),
        Cabal::Dawn,
        "Dusk has 0%, Dawn keeps it"
    );
    state.dusk_seal_votes = [0, 0, 1];
    assert_eq!(
        state.new_seal_owner(Seal::Strife),
        Cabal::Dusk,
        "Dusk has 100% and takes it"
    );
}

#[test]
fn a_cycle_runs_through_its_four_periods() {
    let (mut world, mut db_rx, mut dawn_rx, mut dusk_rx) = two_sides();
    {
        let state = &mut world.seven_signs;
        state
            .players
            .insert(DAWN_PLAYER, signed(Cabal::Dawn, Seal::Strife));
        state
            .players
            .insert(DUSK_PLAYER, signed(Cabal::Dusk, Seal::Strife));
        state.dawn_seal_votes = [0, 0, 1];
        state.dusk_seal_votes = [0, 0, 1];
        state.dawn_stone_score = 50;
        state
            .players
            .get_mut(&DAWN_PLAYER)
            .unwrap()
            .contribution_score = 50;
        state.players.get_mut(&DAWN_PLAYER).unwrap().dawn_stones.red = 5;
    }

    let sky = |packets: &[Vec<u8>]| {
        packets
            .iter()
            .find(|p| p[0] == opcodes::SIGNS_SKY)
            .map(|p| i16::from_le_bytes([p[1], p[2]]))
    };
    let music = |packets: &[Vec<u8>]| packets.iter().find_map(|p| play_sound_name(p));
    let is_new_round = |world: &World| {
        let dawn = &world.seven_signs.players[&DAWN_PLAYER];
        (dawn.cabal, dawn.seal, dawn.contribution_score) == (Cabal::None, 0, 0)
            && world.seven_signs.dawn_stone_score == 0
    };

    world.seven_signs.period = Period::Competition;
    drain(&mut dawn_rx);
    drain(&mut dusk_rx);

    seven_signs::handle_period_change(&mut world);
    assert_eq!(world.seven_signs.period, Period::Results);
    assert_eq!(world.seven_signs.previous_winner, Cabal::Dawn);
    assert_eq!(world.seven_signs.seal_owner(Seal::Strife), Cabal::Dawn);
    assert_eq!(world.seven_signs.seal_owner(Seal::Avarice), Cabal::None);
    let packets = drain(&mut dusk_rx);
    assert_eq!(music(&packets).as_deref(), Some("SSQ_Neutral_01"));
    let sent = messages(&packets);
    assert!(sent.contains(&sm_ids::SEVEN_SIGNS_THE_LORDS_OF_DAWN_HAVE_OBTAINED_THE_SEAL_OF_STRIFE));
    assert!(sent.contains(&sm_ids::SEVEN_SIGNS_THE_LORDS_OF_DAWN_HAVE_WON));

    seven_signs::handle_period_change(&mut world);
    assert_eq!(world.seven_signs.period, Period::SealValidation);
    assert_eq!(strife_skill(&world, DAWN_PLAYER), Some(VICTOR_OF_WAR));
    assert_eq!(strife_skill(&world, DUSK_PLAYER), Some(VANQUISHED_OF_WAR));
    let packets = drain(&mut dusk_rx);
    assert_eq!(sky(&packets), Some(258), "the sky of Dawn");
    assert_eq!(music(&packets).as_deref(), Some("SSQ_Dawn_01"));

    seven_signs::handle_period_change(&mut world);
    assert_eq!(world.seven_signs.period, Period::Recruiting);
    assert_eq!(strife_skill(&world, DAWN_PLAYER), None);
    assert_eq!(sky(&drain(&mut dusk_rx)), Some(256), "the ordinary sky");
    assert!(!is_new_round(&world), "the old round stays readable");

    seven_signs::handle_period_change(&mut world);
    assert_eq!(world.seven_signs.period, Period::Competition);
    assert!(messages(&drain(&mut dawn_rx)).contains(
        &sm_ids::SEVEN_SIGNS_THE_QUEST_EVENT_PERIOD_HAS_BEGUN_VISIT_A_PRIEST_OF_DAWN_OR_PRIESTESS_OF_DUSK_TO_PARTICIPATE_IN_THE_EVENT
    ));
    assert_eq!(world.seven_signs.current_cycle, 2);
    assert!(is_new_round(&world));
    assert_eq!(
        world.seven_signs.players[&DAWN_PLAYER].dawn_stones.red, 5,
        "stones not yet exchanged stay"
    );
    assert_eq!(
        world.seven_signs.seal_owner(Seal::Strife),
        Cabal::Dawn,
        "seals carry over"
    );

    let saved = drain_db(&mut db_rx);
    assert!(saved.iter().any(
        |c| matches!(c, DbCommand::SaveSevenSignsStatus { status } if status.current_cycle == 2)
    ));
    assert!(
        saved.iter().any(
            |c| matches!(c, DbCommand::SaveSevenSignsPlayers { players } if players.len() == 2)
        )
    );
}

#[test]
fn the_period_after_a_change_is_scheduled_from_the_last_change() {
    let (mut world, _db, _a, _b) = two_sides();
    world.seven_signs.period = Period::Recruiting;
    seven_signs::handle_period_change(&mut world);
    assert_eq!(
        world.seven_signs.next_period_change_ms,
        MONDAY_MS + 7 * DAY_MS + 18 * HOUR_MS
    );
    world.seven_signs.period = Period::Competition;
    seven_signs::handle_period_change(&mut world);
    assert_eq!(
        world.seven_signs.next_period_change_ms,
        MONDAY_MS + 7 * DAY_MS + 18 * HOUR_MS + 15 * 60_000
    );
}

#[test]
fn the_victor_of_war_raises_max_cp_and_leaves_with_the_period() {
    let (mut world, _db, _a, _b) = two_sides();
    let max_cp = |w: &World| {
        w.objects
            .get_component::<crate::model::components::stats::PlayerVitals>(&DAWN_PLAYER)
            .map(|v| v.max_cp)
            .unwrap()
    };
    let before = max_cp(&world);
    world
        .seven_signs
        .players
        .insert(DAWN_PLAYER, signed(Cabal::Dawn, Seal::Strife));
    world.seven_signs.seal_owners[Seal::Strife.index()] = Cabal::Dawn;
    world.seven_signs.period = Period::Results;
    seven_signs::handle_period_change(&mut world);
    assert!(max_cp(&world) > before, "{} > {before}", max_cp(&world));
    seven_signs::handle_period_change(&mut world);
    assert_eq!(max_cp(&world), before);
}

#[test]
fn with_strife_unclaimed_nobody_gets_a_skill() {
    let (mut world, _db, _a, _b) = two_sides();
    world
        .seven_signs
        .players
        .insert(DAWN_PLAYER, signed(Cabal::Dawn, Seal::Strife));
    world.seven_signs.period = Period::Results;
    seven_signs::handle_period_change(&mut world);
    assert_eq!(strife_skill(&world, DAWN_PLAYER), None);
}

#[test]
fn logging_in_during_the_seal_validation_gives_the_strife_skill_and_the_period_message() {
    let (mut world, _db, mut dawn_rx, _b) = two_sides();
    world
        .seven_signs
        .players
        .insert(DAWN_PLAYER, signed(Cabal::Dawn, Seal::Strife));
    world.seven_signs.seal_owners[Seal::Strife.index()] = Cabal::Dusk;
    world.seven_signs.period = Period::SealValidation;
    drain(&mut dawn_rx);
    seven_signs::on_enter_world(&mut world, 1, DAWN_PLAYER);
    assert_eq!(strife_skill(&world, DAWN_PLAYER), Some(VANQUISHED_OF_WAR));
    let out = drain(&mut dawn_rx);
    assert!(messages(&out).contains(
        &sm_ids::SEVEN_SIGNS_THIS_IS_THE_SEAL_VALIDATION_PERIOD_A_NEW_QUEST_EVENT_PERIOD_BEGINS_NEXT_MONDAY
    ));
    let skill_list = out
        .iter()
        .find(|p| p[0] == opcodes::SKILL_LIST)
        .expect("skill list");
    assert!(
        skill_list
            .windows(4)
            .any(|w| w == VANQUISHED_OF_WAR.to_le_bytes()),
        "the skill list shows it"
    );
}

#[test]
fn the_record_page_shows_the_player_and_both_sides() {
    let (mut world, _db, mut dawn_rx, _b) = two_sides();
    world.seven_signs.period = Period::Competition;
    world.seven_signs.current_cycle = 7;
    world.seven_signs.dawn_stone_score = 300;
    world.seven_signs.dusk_stone_score = 100;
    world.seven_signs.dawn_festival_score = 20;
    world.seven_signs.players.insert(
        DAWN_PLAYER,
        SignsPlayer {
            cabal: Cabal::Dawn,
            seal: Seal::Gnosis as i32,
            dawn_stones: StoneCounts {
                red: 2,
                green: 3,
                blue: 4,
            },
            contribution_score: 27,
            ..SignsPlayer::default()
        },
    );
    drain(&mut dawn_rx);
    on_packet(&mut world, 1, vec![cop::REQUEST_S_S_Q_STATUS, 1]);
    let out = drain(&mut dawn_rx);
    let page = out
        .iter()
        .find(|p| p[0] == opcodes::SSQ_STATUS)
        .expect("SSQStatus");
    let mut r = commons::network::PacketReader::new(&page[1..]);
    assert_eq!(
        (r.read_u8(), r.read_u8()),
        (Some(1), Some(Period::Competition as u8))
    );
    assert_eq!(r.read_i32(), Some(7));
    assert_eq!(
        r.read_i32(),
        Some(i32::from(sm_ids::THIS_IS_A_QUEST_EVENT_PERIOD))
    );
    assert_eq!(
        r.read_i32(),
        Some(i32::from(sm_ids::UNTIL_NEXT_MONDAY_AT_6_00_P_M))
    );
    assert_eq!(
        (r.read_u8(), r.read_u8()),
        (Some(Cabal::Dawn as u8), Some(2))
    );
    assert_eq!(
        (r.read_i32(), r.read_i32()),
        (Some(27), Some(47)),
        "points and Ancient Adena"
    );
    // Dusk: 125 stone points of 500, no festival, 125 total of 520 → 24%.
    assert_eq!(
        (r.read_i32(), r.read_i32(), r.read_i32()),
        (Some(125), Some(0), Some(125))
    );
    assert_eq!(r.read_u8(), Some(24));
    // Dawn: 375 + 20 festival = 395 → 76%.
    assert_eq!(
        (r.read_i32(), r.read_i32(), r.read_i32()),
        (Some(375), Some(20), Some(395))
    );
    assert_eq!(r.read_u8(), Some(76));
}

#[test]
fn the_predictions_page_is_refused_after_the_competition() {
    let (mut world, _db, mut dawn_rx, _b) = two_sides();
    world.seven_signs.period = Period::SealValidation;
    drain(&mut dawn_rx);
    seven_signs::handle_request_ssq_status(&mut world, 1, &[4]);
    assert!(
        !drain(&mut dawn_rx)
            .iter()
            .any(|p| p[0] == opcodes::SSQ_STATUS)
    );
    seven_signs::handle_request_ssq_status(&mut world, 1, &[3]);
    assert!(
        drain(&mut dawn_rx)
            .iter()
            .any(|p| p[0] == opcodes::SSQ_STATUS)
    );
}

#[test]
fn the_predictions_page_names_each_seal_and_why() {
    let (mut world, _db, mut dawn_rx, _b) = two_sides();
    world.seven_signs.period = Period::Competition;
    world.seven_signs.dawn_stone_score = 10;
    world
        .seven_signs
        .players
        .insert(DAWN_PLAYER, signed(Cabal::Dawn, Seal::Avarice));
    world.seven_signs.dawn_seal_votes = [1, 0, 0];
    drain(&mut dawn_rx);
    seven_signs::handle_request_ssq_status(&mut world, 1, &[4]);
    let out = drain(&mut dawn_rx);
    let page = out
        .iter()
        .find(|p| p[0] == opcodes::SSQ_STATUS)
        .expect("SSQStatus");
    let mut r = commons::network::PacketReader::new(&page[3..]);
    assert_eq!(
        (r.read_u8(), r.read_u8()),
        (Some(Cabal::Dawn as u8), Some(3))
    );
    assert_eq!(
        (r.read_u8(), r.read_u8()),
        (Some(1), Some(Cabal::Dawn as u8))
    );
    assert_eq!(
        r.read_i16(),
        Some(sm_ids::ALTHOUGH_THE_SEAL_WAS_NOT_OWNED_SINCE_35_PERCENT_OR_MORE_PEOPLE_HAVE_VOTED)
    );
    assert_eq!(
        (r.read_u8(), r.read_u8()),
        (Some(2), Some(Cabal::None as u8))
    );
    assert_eq!(
        r.read_i16(),
        Some(sm_ids::SINCE_THE_SEAL_WAS_NOT_OWNED_DURING_THE_PREVIOUS_PERIOD_AND_SINCE_LESS_THAN_35_PERCENT_OF_PEOPLE_HAVE_VOTED)
    );
}

#[test]
fn the_record_item_opens_the_first_page() {
    let (mut world, _db, mut dawn_rx, _b) = two_sides();
    world.data.item_data = dist::items_owned();
    give_item(&mut world, DAWN_PLAYER, 9000, RECORD_OF_SEVEN_SIGNS, 1);
    drain(&mut dawn_rx);
    items::handle_use_item(&mut world, 1, &use_item_body(9000));
    let out = drain(&mut dawn_rx);
    let page = out
        .iter()
        .find(|p| p[0] == opcodes::SSQ_STATUS)
        .expect("SSQStatus");
    assert_eq!(page[1], 1);
    assert_eq!(
        count_of_item(&world, DAWN_PLAYER, RECORD_OF_SEVEN_SIGNS),
        1,
        "not used up"
    );
}

#[test]
fn loading_maps_the_rows() {
    let (mut world, _db, _a, _b) = two_sides();
    world.seven_signs = Default::default();
    let status = models::entity::seven_signs_status::Model {
        id: 0,
        current_cycle: 4,
        festival_cycle: 2,
        active_period: 3,
        date: 123,
        previous_winner: 1,
        dawn_stone_score: 10,
        dawn_festival_score: 20,
        dusk_stone_score: 30,
        dusk_festival_score: 40,
        avarice_owner: 1,
        gnosis_owner: 2,
        strife_owner: 0,
        avarice_dawn_score: 5,
        gnosis_dawn_score: 6,
        strife_dawn_score: 7,
        avarice_dusk_score: 8,
        gnosis_dusk_score: 9,
        strife_dusk_score: 10,
        accumulated_bonus0: 1,
        accumulated_bonus1: 2,
        accumulated_bonus2: 3,
        accumulated_bonus3: 4,
        accumulated_bonus4: 5,
    };
    let player = models::entity::seven_signs::Model {
        char_id: DAWN_PLAYER,
        cabal: "dawn".into(),
        seal: 2,
        dawn_red_stones: 1,
        dawn_green_stones: 2,
        dawn_blue_stones: 3,
        dusk_red_stones: 4,
        dusk_green_stones: 5,
        dusk_blue_stones: 6,
        contribution_score: 31,
        free_dawn_cycle: 4,
    };
    seven_signs::apply_loaded(&mut world, Some(status), vec![player]);
    let state = &world.seven_signs;
    assert!(state.loaded);
    assert_eq!(
        (state.current_cycle, state.period),
        (4, Period::SealValidation)
    );
    assert_eq!(state.previous_winner, Cabal::Dusk);
    assert_eq!(state.seal_owners, [Cabal::Dusk, Cabal::Dawn, Cabal::None]);
    assert_eq!(state.dusk_seal_votes, [8, 9, 10]);
    assert_eq!(state.festival_accumulated_bonus, [1, 2, 3, 4, 5]);
    let player = &state.players[&DAWN_PLAYER];
    let counts = |red, green, blue| StoneCounts { red, green, blue };
    assert_eq!(player.dawn_stones, counts(1, 2, 3));
    assert_eq!(player.dusk_stones, counts(4, 5, 6));
    assert!(state.joins_dawn_for_free(DAWN_PLAYER));
    assert_eq!(state.player_cabal(DAWN_PLAYER), Cabal::Dawn);
}

#[test]
fn the_overview_says_when_the_period_ends() {
    let end_line = |period, ends_today| {
        let state = crate::model::seven_signs::SevenSignsState {
            period,
            ..Default::default()
        };
        let festival = crate::model::festival::FestivalState::default();
        let page = crate::network::server_packets::ssq_status(
            &state,
            &festival,
            DAWN_PLAYER,
            1,
            ends_today,
        );
        let bytes_before_end_line = 11;
        let mut r = commons::network::PacketReader::new(&page[bytes_before_end_line..]);
        r.read_i32().unwrap() as i16
    };
    assert_eq!(end_line(Period::Recruiting, true), 0);
    assert_eq!(end_line(Period::Results, false), 0);
    assert_eq!(
        end_line(Period::Competition, true),
        sm_ids::UNTIL_TODAY_AT_6_00_P_M
    );
    assert_eq!(
        end_line(Period::SealValidation, false),
        sm_ids::UNTIL_NEXT_MONDAY_AT_6_00_P_M
    );
}

#[test]
fn storing_a_player_saves_their_row() {
    let (mut world, mut db_rx, _a, _b) = two_sides();
    world
        .seven_signs
        .players
        .insert(DAWN_PLAYER, signed(Cabal::Dawn, Seal::Avarice));
    drain_db(&mut db_rx);
    crate::game_loop::net::store_player_now(&mut world, DAWN_PLAYER);
    let saved = drain_db(&mut db_rx);
    let row = saved
        .iter()
        .find_map(|c| match c {
            DbCommand::SaveSevenSignsPlayers { players } => players.first().cloned(),
            _ => None,
        })
        .expect("row saved");
    assert_eq!(
        (row.char_id, row.cabal.as_str(), row.seal),
        (DAWN_PLAYER, "dawn", 1)
    );
}

#[test]
fn nothing_is_saved_before_the_state_is_loaded() {
    let (mut world, mut db_rx, _a, _b) = two_sides();
    world.seven_signs.loaded = false;
    drain_db(&mut db_rx);
    seven_signs::save_status(&mut world);
    assert!(drain_db(&mut db_rx).is_empty());
}
