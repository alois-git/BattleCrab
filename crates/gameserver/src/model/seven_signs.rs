//! The Seven Signs: every week the Lords of Dawn and the Revolutionaries of Dusk compete
//! for three seals. This is the state, and `game_loop/seven_signs` runs it.

use std::collections::BTreeMap;

/// A side of the competition. The number is what the packets send.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Cabal {
    #[default]
    None = 0,
    Dusk = 1,
    Dawn = 2,
}

impl Cabal {
    pub fn from_id(id: i32) -> Self {
        match id {
            1 => Self::Dusk,
            2 => Self::Dawn,
            _ => Self::None,
        }
    }

    /// Reads the `seven_signs.cabal` column. An empty text means no side.
    pub fn from_short_name(name: &str) -> Self {
        if name.eq_ignore_ascii_case("dawn") {
            Self::Dawn
        } else if name.eq_ignore_ascii_case("dusk") {
            Self::Dusk
        } else {
            Self::None
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Self::Dawn => "dawn",
            Self::Dusk => "dusk",
            Self::None => "",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Dawn => "Lords of Dawn",
            Self::Dusk => "Revolutionaries of Dusk",
            Self::None => "No Cabal",
        }
    }
}

/// One of the three seals. The packets and the database count from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seal {
    Avarice = 1,
    Gnosis = 2,
    Strife = 3,
}

impl Seal {
    pub const ALL: [Seal; 3] = [Seal::Avarice, Seal::Gnosis, Seal::Strife];

    pub fn from_id(id: i32) -> Option<Self> {
        match id {
            1 => Some(Self::Avarice),
            2 => Some(Self::Gnosis),
            3 => Some(Self::Strife),
            _ => None,
        }
    }

    pub fn index(self) -> usize {
        self as usize - 1
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Avarice => "Seal of Avarice",
            Self::Gnosis => "Seal of Gnosis",
            Self::Strife => "Seal of Strife",
        }
    }
}

/// The four periods of a cycle of two weeks, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Period {
    /// 15 minutes before the competition.
    #[default]
    Recruiting = 0,
    /// The week players sign up and turn in seal stones.
    Competition = 1,
    /// 15 minutes while the results are tallied.
    Results = 2,
    /// The week the winners hold the seals.
    SealValidation = 3,
}

impl Period {
    pub fn from_id(id: i32) -> Self {
        match id {
            1 => Self::Competition,
            2 => Self::Results,
            3 => Self::SealValidation,
            _ => Self::Recruiting,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Recruiting => "Quest Event Initialization",
            Self::Competition => "Competition (Quest Event)",
            Self::Results => "Quest Event Results",
            Self::SealValidation => "Seal Validation",
        }
    }

    /// The two short periods last 15 minutes; the others run to Monday 18:00.
    pub fn is_minor(self) -> bool {
        matches!(self, Self::Recruiting | Self::Results)
    }
}

/// What one player has done in this cycle (table `seven_signs`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SignsPlayer {
    pub cabal: Cabal,
    /// The seal they voted for, 0 before signing up.
    pub seal: i32,
    /// Stones handed in for each side and not paid out yet, also those of earlier cycles.
    pub dawn_stones: StoneCounts,
    pub dusk_stones: StoneCounts,
    pub contribution_score: i64,
    /// The cycle in which the player joins Dawn for free and cannot join Dusk, because their
    /// clan or an allied one owned a castle when the competition began.
    pub free_dawn_cycle: i32,
}

impl SignsPlayer {
    pub fn stones_for(&self, side: Cabal) -> StoneCounts {
        match side {
            Cabal::Dawn => self.dawn_stones,
            Cabal::Dusk => self.dusk_stones,
            Cabal::None => StoneCounts::default(),
        }
    }

    fn set_stones_for(&mut self, side: Cabal, stones: StoneCounts) {
        match side {
            Cabal::Dawn => self.dawn_stones = stones,
            Cabal::Dusk => self.dusk_stones = stones,
            Cabal::None => {}
        }
    }
}

#[derive(Debug, Default)]
pub struct SevenSignsState {
    /// Set once the `seven_signs_status` row is in; nothing reads the state
    /// before then.
    pub loaded: bool,
    pub current_cycle: i32,
    pub period: Period,
    pub previous_winner: Cabal,
    pub dawn_stone_score: i64,
    pub dusk_stone_score: i64,
    pub dawn_festival_score: i32,
    pub dusk_festival_score: i32,
    /// Indexed by [`Seal::index`].
    pub seal_owners: [Cabal; 3],
    /// How many members of each side voted for each seal this cycle.
    pub dawn_seal_votes: [i32; 3],
    pub dusk_seal_votes: [i32; 3],
    /// The Festival of Darkness: how often it was held in this competition, and the entry
    /// fees that each level range has collected for the winners.
    pub festival_cycle: i32,
    pub festival_accumulated_bonus: [i32; 5],
    /// When the state was last saved, in Unix milliseconds.
    pub last_save_ms: i64,
    /// When the next period starts, in Unix milliseconds.
    pub next_period_change_ms: i64,
    /// The players who take part, by character id.
    pub players: BTreeMap<i32, SignsPlayer>,
}

/// The weight of a side's stone score in its total: stones are scaled so
/// that both sides together hold 500 points, like a full festival.
pub const STONE_SCORE_SCALE: f32 = 500.0;

impl SevenSignsState {
    pub fn seal_owner(&self, seal: Seal) -> Cabal {
        self.seal_owners[seal.index()]
    }

    pub fn player_cabal(&self, char_id: i32) -> Cabal {
        self.players.get(&char_id).map_or(Cabal::None, |p| p.cabal)
    }

    pub fn is_competition(&self) -> bool {
        self.period == Period::Competition
    }

    pub fn is_seal_validation(&self) -> bool {
        self.period == Period::SealValidation
    }

    pub fn is_results(&self) -> bool {
        self.period == Period::Results
    }

    pub fn stone_score(&self, cabal: Cabal) -> i64 {
        match cabal {
            Cabal::Dawn => self.dawn_stone_score,
            Cabal::Dusk => self.dusk_stone_score,
            Cabal::None => 0,
        }
    }

    pub fn festival_score(&self, cabal: Cabal) -> i32 {
        match cabal {
            Cabal::Dawn => self.dawn_festival_score,
            Cabal::Dusk => self.dusk_festival_score,
            Cabal::None => 0,
        }
    }

    /// The stone score of a side, scaled so that both sides together reach
    /// [`STONE_SCORE_SCALE`].
    pub fn scaled_stone_score(&self, cabal: Cabal) -> i32 {
        let total = (self.dawn_stone_score + self.dusk_stone_score) as f64;
        let divisor = if total as f32 == 0.0 { 1.0 } else { total };
        java_round((self.stone_score(cabal) as f64 / divisor) as f32 * STONE_SCORE_SCALE)
    }

    /// The scaled stone score plus the festival score.
    pub fn total_score(&self, cabal: Cabal) -> i32 {
        if cabal == Cabal::None {
            return 0;
        }
        self.scaled_stone_score(cabal) + self.festival_score(cabal)
    }

    /// The side with the higher score, or none if they are equal.
    pub fn leading_cabal(&self) -> Cabal {
        let dusk = self.total_score(Cabal::Dusk);
        let dawn = self.total_score(Cabal::Dawn);
        if dusk == dawn {
            Cabal::None
        } else if dusk > dawn {
            Cabal::Dusk
        } else {
            Cabal::Dawn
        }
    }

    /// How many members of this side voted for the seal.
    pub fn seal_votes(&self, seal: Seal, cabal: Cabal) -> i32 {
        match cabal {
            Cabal::Dawn => self.dawn_seal_votes[seal.index()],
            Cabal::Dusk => self.dusk_seal_votes[seal.index()],
            Cabal::None => 0,
        }
    }

    pub fn member_count(&self, cabal: Cabal) -> i32 {
        self.players.values().filter(|p| p.cabal == cabal).count() as i32
    }

    /// How many members of this side voted for the seal, in percent.
    pub fn seal_vote_percent(&self, seal: Seal, cabal: Cabal) -> i32 {
        let members = self.member_count(cabal).max(1);
        java_round(self.seal_votes(seal, cabal) as f32 / members as f32 * 100.0)
    }

    /// Who owns the seal in the next cycle. The winning side takes it from another owner if
    /// 35 % of its members voted for it. Otherwise the current owner keeps it if 10 % of
    /// its own members voted for it.
    pub fn new_seal_owner(&self, seal: Seal) -> Cabal {
        const CLAIM_PERCENT: i32 = 35;
        const RETAIN_PERCENT: i32 = 10;
        let dawn = self.seal_vote_percent(seal, Cabal::Dawn);
        let dusk = self.seal_vote_percent(seal, Cabal::Dusk);
        let winner = self.leading_cabal();
        let percent_of = |cabal| if cabal == Cabal::Dawn { dawn } else { dusk };
        let owner = self.seal_owner(seal);
        if winner != Cabal::None && winner != owner && percent_of(winner) >= CLAIM_PERCENT {
            return winner;
        }
        if owner != Cabal::None && percent_of(owner) >= RETAIN_PERCENT {
            return owner;
        }
        Cabal::None
    }
}

pub const ANCIENT_ADENA: i32 = 5575;

/// The seal stones, and how many points each one is worth.
pub const BLUE_SEAL_STONE: i32 = 6360;
pub const GREEN_SEAL_STONE: i32 = 6361;
pub const RED_SEAL_STONE: i32 = 6362;
pub const BLUE_STONE_ANCIENT_ADENA: i64 = 3;
pub const GREEN_STONE_ANCIENT_ADENA: i64 = 5;
pub const RED_STONE_ANCIENT_ADENA: i64 = 10;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StoneCounts {
    pub blue: i32,
    pub green: i32,
    pub red: i32,
}

impl StoneCounts {
    pub fn ancient_adena(self) -> i64 {
        i64::from(self.blue) * BLUE_STONE_ANCIENT_ADENA
            + i64::from(self.green) * GREEN_STONE_ANCIENT_ADENA
            + i64::from(self.red) * RED_STONE_ANCIENT_ADENA
    }

    /// What the stones add to the score of a side. A red stone counts as ten others.
    pub fn contribution_points(self) -> i64 {
        i64::from(self.blue) + i64::from(self.green) + i64::from(self.red) * 10
    }
}

impl SevenSignsState {
    /// Signs a player up for a side and a seal, and counts the vote. Stones they handed in for
    /// this side when it lost count again. Returns `true` if the player is new.
    pub fn sign_up(&mut self, char_id: i32, cabal: Cabal, seal: Seal) -> bool {
        let is_new = !self.players.contains_key(&char_id);
        let player = self.players.entry(char_id).or_default();
        player.cabal = cabal;
        player.seal = seal as i32;
        if cabal != self.previous_winner {
            let points = player.stones_for(cabal).contribution_points();
            player.contribution_score += points;
            match cabal {
                Cabal::Dawn => self.dawn_stone_score += points,
                Cabal::Dusk => self.dusk_stone_score += points,
                Cabal::None => {}
            }
        }
        if cabal == Cabal::Dawn {
            self.dawn_seal_votes[seal.index()] += 1;
        } else {
            self.dusk_seal_votes[seal.index()] += 1;
        }
        is_new
    }

    /// Adds the stones a player turned in to the score of the side. Returns their points, or
    /// `None` when nothing was added: no stones, or a total too large for the packets.
    pub fn add_stone_contribution(&mut self, char_id: i32, stones: StoneCounts) -> Option<i64> {
        let points = stones.contribution_points();
        let player = self.players.get_mut(&char_id)?;
        let score = player.contribution_score + points;
        let handed_in = player.stones_for(player.cabal);
        let ancient_adena = handed_in.ancient_adena() + stones.ancient_adena();
        if points < 1 || score.max(ancient_adena) > i64::from(i32::MAX) {
            return None;
        }
        player.set_stones_for(
            player.cabal,
            StoneCounts {
                blue: handed_in.blue + stones.blue,
                green: handed_in.green + stones.green,
                red: handed_in.red + stones.red,
            },
        );
        player.contribution_score = score;
        match player.cabal {
            Cabal::Dawn => self.dawn_stone_score += points,
            Cabal::Dusk => self.dusk_stone_score += points,
            Cabal::None => {}
        }
        Some(points)
    }

    /// The Ancient Adena that the stones a player handed in for a side are worth.
    pub fn ancient_adena_for(&self, char_id: i32, side: Cabal) -> i64 {
        self.players
            .get(&char_id)
            .map_or(0, |player| player.stones_for(side).ancient_adena())
    }

    /// Clears the stones a player handed in for a side. Returns the Ancient Adena for them.
    pub fn take_ancient_adena_reward(&mut self, char_id: i32, side: Cabal) -> i64 {
        let reward = self.ancient_adena_for(char_id, side);
        if let Some(player) = self.players.get_mut(&char_id) {
            player.set_stones_for(side, StoneCounts::default());
        }
        reward
    }

    pub fn joins_dawn_for_free(&self, char_id: i32) -> bool {
        self.players
            .get(&char_id)
            .is_some_and(|player| player.free_dawn_cycle == self.current_cycle)
    }
}

/// Rounds halves up, also for negative numbers.
pub fn java_round(value: f32) -> i32 {
    (value + 0.5).floor() as i32
}
