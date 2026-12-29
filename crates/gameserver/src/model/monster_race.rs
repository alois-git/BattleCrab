//! The state of the monster race: the bets, the odds and the speed of each racer.

use std::collections::HashMap;

/// The number of racers.
pub const LANES: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RaceState {
    AcceptingBets,
    Waiting,
    StartingRace,
    #[default]
    RaceEnd,
}

/// The result of a race, saved in `mdt_history`.
#[derive(Debug, Clone, Copy, Default)]
pub struct HistoryInfo {
    pub race_id: i32,
    /// Winning / runner-up lane (1..=8).
    pub first: i32,
    pub second: i32,
    /// The winning lane's odds at race time.
    pub odd_rate: f64,
}

/// The running race. It stays empty unless `AllowRace` is on.
#[derive(Debug, Default)]
pub struct MonsterRaceState {
    /// The first race is 1.
    pub race_number: i32,
    /// Counts from 0 to 1200, once per second.
    pub countdown: i32,
    pub state: RaceState,
    /// The adena bet on each lane (1 to 8) in this race.
    pub bets: HashMap<i32, i64>,
    /// The odds of each lane, set when the bets close.
    pub odds: Vec<f64>,
    pub history: Vec<HistoryInfo>,
    /// The object id of the racer in each lane, 0 for none. The racers exist only in
    /// packets, not in the world.
    pub monsters: [i32; LANES],
    pub monster_templates: [i32; LANES],
    /// How fast each racer runs in each of the 20 parts of the track.
    pub speeds: [[i32; 20]; LANES],
    /// The lane and total speed of the winner and the second. Both are known as soon as the
    /// speeds are rolled.
    pub first: (i32, i32),
    pub second: (i32, i32),
}
