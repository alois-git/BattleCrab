//! The state of the weekly lottery. The rounds, the draw and the tickets are in
//! `game_loop/activities/lottery.rs`.

use std::collections::HashMap;

/// A row of the `lottery` table.
#[derive(Debug, Clone, Copy, Default)]
pub struct LotteryRow {
    /// The number of the round.
    pub idnr: i32,
    /// The jackpot at the draw.
    pub prize: i64,
    /// What goes into the next round: the jackpot without the prizes that were paid.
    pub newprize: i64,
    /// When the round is drawn, in Unix milliseconds.
    pub enddate: i64,
    /// Whether the numbers have been drawn.
    pub finished: bool,
}

/// The result of a finished round, kept so an old ticket can be checked without the
/// database.
#[derive(Debug, Clone, Copy, Default)]
pub struct DrawnRound {
    /// Winning-number bitmask words (`enchant`/`type2`).
    pub number1: i32,
    pub number2: i32,
    /// Per-tier payout stored at draw time.
    pub prize1: i64,
    pub prize2: i64,
    pub prize3: i64,
}

/// The running lottery. It stays empty until
/// [`crate::game_loop::activities::lottery::on_loaded`] fills it, which needs
/// `AllowLottery`.
#[derive(Debug, Default)]
pub struct LotteryState {
    /// The first round is 1.
    pub number: i32,
    pub prize: i64,
    pub selling: bool,
    pub started: bool,
    /// When the round is drawn, in Unix milliseconds.
    pub enddate: i64,
    /// The drawn numbers as bits, kept while the tickets are loaded. Numbers 1 to 16 are in
    /// `draw_enchant` and 17 to 20 in `draw_type2`.
    pub draw_enchant: i32,
    pub draw_type2: i32,
    /// Finished rounds by round number.
    pub drawn: HashMap<i32, DrawnRound>,
}
