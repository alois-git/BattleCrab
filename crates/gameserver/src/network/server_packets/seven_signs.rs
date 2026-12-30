//! The window with the record of the Seven Signs.

use commons::network::PacketWriter;

use super::opcodes;
use super::sm_ids;
use crate::model::festival::{FestivalState, LEVEL_SCORES};
use crate::model::seven_signs::{Cabal, Period, Seal, SevenSignsState, java_round};

/// The vote share the winning side needs to claim a seal, and an owner needs
/// to keep one.
const CLAIM_PERCENT: i32 = 35;
const RETAIN_PERCENT: i32 = 10;

/// One page of the record of the Seven Signs (0xF5): 1 the overview and the player's own
/// part, 2 the best scores of the festival, 3 the votes for the seals, 4 who will probably
/// own the seals.
pub fn ssq_status(
    state: &SevenSignsState,
    festival: &FestivalState,
    char_id: i32,
    page: u8,
    ends_today: bool,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SSQ_STATUS);
    w.write_u8(page);
    w.write_u8(state.period as u8);
    match page {
        1 => write_overview(&mut w, state, char_id, ends_today),
        2 => write_festival_scores(&mut w, festival),
        3 => write_seal_votes(&mut w, state),
        4 => write_seal_predictions(&mut w, state),
        _ => {}
    }
    w.into_bytes()
}

fn write_overview(w: &mut PacketWriter, state: &SevenSignsState, char_id: i32, ends_today: bool) {
    w.write_i32(state.current_cycle);
    w.write_i32(i32::from(match state.period {
        Period::Recruiting => sm_ids::THIS_IS_THE_INITIAL_PERIOD,
        Period::Competition => sm_ids::THIS_IS_A_QUEST_EVENT_PERIOD,
        Period::Results => sm_ids::THIS_IS_A_PERIOD_OF_CALCULATING_STATISTICS_IN_THE_SERVER,
        Period::SealValidation => sm_ids::THIS_IS_THE_SEAL_VALIDATION_PERIOD,
    }));
    w.write_i32(i32::from(if state.period.is_minor() {
        0
    } else if ends_today {
        sm_ids::UNTIL_TODAY_AT_6_00_P_M
    } else {
        sm_ids::UNTIL_NEXT_MONDAY_AT_6_00_P_M
    }));
    let player = state.players.get(&char_id);
    w.write_u8(state.player_cabal(char_id) as u8);
    w.write_u8(player.map_or(0, |p| p.seal) as u8);
    w.write_i32(player.map_or(0, |p| p.contribution_score) as i32);
    w.write_i32(state.ancient_adena_for(char_id, state.player_cabal(char_id)) as i32);

    // The scores for stones are shown as a share of all stones. They are 0 until the first
    // one is handed in.
    let any_stones = (state.dawn_stone_score + state.dusk_stone_score) as f64 != 0.0;
    let stone_share = |cabal| {
        if any_stones {
            state.scaled_stone_score(cabal)
        } else {
            0
        }
    };
    let dusk_total = state.total_score(Cabal::Dusk);
    let dawn_total = state.total_score(Cabal::Dawn);
    let overall = dusk_total + dawn_total;
    let percent_of = |score: i32| {
        if overall == 0 {
            0
        } else {
            java_round(score as f32 / overall as f32 * 100.0)
        }
    };
    for (cabal, total) in [(Cabal::Dusk, dusk_total), (Cabal::Dawn, dawn_total)] {
        w.write_i32(stone_share(cabal));
        w.write_i32(state.festival_score(cabal));
        w.write_i32(total);
        w.write_u8(percent_of(total) as u8);
    }
}

/// The best score of both sides for each level range, and the party that made it. Without a
/// score there is one empty name.
fn write_festival_scores(w: &mut PacketWriter, festival: &FestivalState) {
    w.write_i16(1);
    w.write_u8(LEVEL_SCORES.len() as u8);
    for (festival_id, level_score) in LEVEL_SCORES.iter().enumerate() {
        w.write_u8(festival_id as u8 + 1);
        w.write_i32(*level_score);
        for side in [Cabal::Dusk, Cabal::Dawn] {
            let record = festival.highest_record(side, festival_id);
            w.write_i32(record.score as i32);
            let members: Vec<&str> = record.members.split(',').collect();
            w.write_u8(members.len() as u8);
            for member in members {
                w.write_string(member);
            }
        }
    }
}

fn write_seal_votes(w: &mut PacketWriter, state: &SevenSignsState) {
    w.write_u8(RETAIN_PERCENT as u8);
    w.write_u8(CLAIM_PERCENT as u8);
    w.write_u8(Seal::ALL.len() as u8);
    let dusk_members = state.member_count(Cabal::Dusk);
    let dawn_members = state.member_count(Cabal::Dawn);
    for seal in Seal::ALL {
        w.write_u8(seal as u8);
        w.write_u8(state.seal_owner(seal) as u8);
        for (cabal, members) in [(Cabal::Dusk, dusk_members), (Cabal::Dawn, dawn_members)] {
            let percent = if members == 0 {
                0
            } else {
                java_round(state.seal_votes(seal, cabal) as f32 / members as f32 * 100.0)
            };
            w.write_u8(percent as u8);
        }
    }
}

fn write_seal_predictions(w: &mut PacketWriter, state: &SevenSignsState) {
    let winner = state.leading_cabal();
    w.write_u8(winner as u8);
    w.write_u8(Seal::ALL.len() as u8);
    for seal in Seal::ALL {
        let owner = state.seal_owner(seal);
        let predicted = state.new_seal_owner(seal);
        w.write_u8(seal as u8);
        w.write_u8(predicted as u8);
        w.write_i16(prediction_reason(owner, winner, predicted));
    }
}

/// The message on page 4 that explains why a seal goes to this side.
fn prediction_reason(owner: Cabal, winner: Cabal, predicted: Cabal) -> i16 {
    const TIE: i16 =
        sm_ids::THE_COMPETITION_HAS_ENDED_IN_A_TIE_THEREFORE_NOBODY_HAS_BEEN_AWARDED_THE_SEAL;
    const CLAIMED: i16 =
        sm_ids::ALTHOUGH_THE_SEAL_WAS_NOT_OWNED_SINCE_35_PERCENT_OR_MORE_PEOPLE_HAVE_VOTED;
    const NOT_CLAIMED: i16 =
        sm_ids::SINCE_THE_SEAL_WAS_NOT_OWNED_DURING_THE_PREVIOUS_PERIOD_AND_SINCE_LESS_THAN_35_PERCENT_OF_PEOPLE_HAVE_VOTED;
    const RETAINED: i16 = sm_ids::SINCE_THE_SEAL_WAS_OWNED_DURING_THE_PREVIOUS_PERIOD_AND_10_PERCENT_OR_MORE_PEOPLE_HAVE_VOTED;
    const LOST: i16 = sm_ids::ALTHOUGH_THE_SEAL_WAS_OWNED_DURING_THE_PREVIOUS_PERIOD_BECAUSE_LESS_THAN_10_PERCENT_OF_PEOPLE_HAVE_VOTED;
    match (owner, winner) {
        (Cabal::None, Cabal::None) => TIE,
        (Cabal::None, _) => {
            if predicted == Cabal::None {
                NOT_CLAIMED
            } else {
                CLAIMED
            }
        }
        // An owner on a tie that falls under 10% gets the tie message.
        (_, Cabal::None) => {
            if predicted == Cabal::None {
                TIE
            } else {
                RETAINED
            }
        }
        _ if predicted == Cabal::None => LOST,
        _ if predicted == owner => RETAINED,
        _ => CLAIMED,
    }
}
