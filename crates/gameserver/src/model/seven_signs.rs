//! The Seven Signs state (CT_0 `mechanics/sevensigns/SevenSigns.java`): the
//! weekly competition between the Lords of Dawn and the Revolutionaries of
//! Dusk, the three seals they fight over, and every signed-up player's
//! contribution. Driven by `game_loop/seven_signs`.

use std::collections::BTreeMap;

/// A side of the competition (Java `CABAL_*`, also the wire value).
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

    /// The `seven_signs.cabal` column (Java `getCabalShortName`, with `""`
    /// for none as `resetPlayerData` writes it).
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

    /// Java `getCabalName`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Dawn => "Lords of Dawn",
            Self::Dusk => "Revolutionaries of Dusk",
            Self::None => "No Cabal",
        }
    }
}

/// One of the three seals (Java `SEAL_*`); the wire and column value is
/// `index + 1`.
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

    /// Java `getSealName(seal, false)`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Avarice => "Seal of Avarice",
            Self::Gnosis => "Seal of Gnosis",
            Self::Strife => "Seal of Strife",
        }
    }
}

/// The four periods of a two-week cycle (Java `PERIOD_*`), in order.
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

    /// Java `getCurrentPeriodName`.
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

/// One player's row (Java's `StatSet` in `_signsPlayerData`, the
/// `seven_signs` table).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SignsPlayer {
    pub cabal: Cabal,
    /// The seal they voted for, 0 before signing up.
    pub seal: i32,
    pub red_stones: i32,
    pub green_stones: i32,
    pub blue_stones: i32,
    pub ancient_adena_amount: i64,
    pub contribution_score: i64,
}

impl SignsPlayer {
    /// Java `getPlayerStoneContrib`.
    pub fn stones_turned_in(&self) -> i32 {
        self.red_stones + self.green_stones + self.blue_stones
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
    /// Festival columns of the status row, kept as loaded until the Festival
    /// of Darkness is ported.
    pub festival_cycle: i32,
    pub festival_accumulated_bonus: [i32; 5],
    /// When the status row was last written (Java `_lastSave`), epoch ms.
    pub last_save_ms: i64,
    /// Epoch ms of the next period change (Java `_nextPeriodChange`).
    pub next_period_change_ms: i64,
    /// Signed-up players by character id (Java `_signsPlayerData`).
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

    /// The stone score scaled to [`STONE_SCORE_SCALE`] (the proportion
    /// `getCurrentScore` and `SSQStatus` compute).
    pub fn scaled_stone_score(&self, cabal: Cabal) -> i32 {
        let total = (self.dawn_stone_score + self.dusk_stone_score) as f64;
        let divisor = if total as f32 == 0.0 { 1.0 } else { total };
        java_round((self.stone_score(cabal) as f64 / divisor) as f32 * STONE_SCORE_SCALE)
    }

    /// Java `getCurrentScore`: the scaled stone score plus the festival score.
    pub fn total_score(&self, cabal: Cabal) -> i32 {
        if cabal == Cabal::None {
            return 0;
        }
        self.scaled_stone_score(cabal) + self.festival_score(cabal)
    }

    /// Java `getCabalHighestScore`: the side ahead, or none on a tie.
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

    /// Java `getSealProportion`: the votes `cabal` cast for `seal`.
    pub fn seal_votes(&self, seal: Seal, cabal: Cabal) -> i32 {
        match cabal {
            Cabal::Dawn => self.dawn_seal_votes[seal.index()],
            Cabal::Dusk => self.dusk_seal_votes[seal.index()],
            Cabal::None => 0,
        }
    }

    /// Java `getTotalMembers`.
    pub fn member_count(&self, cabal: Cabal) -> i32 {
        self.players.values().filter(|p| p.cabal == cabal).count() as i32
    }

    /// The share of `cabal`'s members who voted for `seal`, in percent, with
    /// an empty side counted as one member (Java `calcNewSealOwners`).
    pub fn seal_vote_percent(&self, seal: Seal, cabal: Cabal) -> i32 {
        let members = self.member_count(cabal).max(1);
        java_round(self.seal_votes(seal, cabal) as f32 / members as f32 * 100.0)
    }

    /// Java `calcNewSealOwners`' rule for one seal: a seal changes hands to
    /// the winning side when 35% of its members voted for it, and the current
    /// owner keeps it with 10%.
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

/// The three seal stones: item id, contribution points and the Ancient Adena
/// each is worth (Java `SEAL_STONE_*` and `*_CONTRIB_POINTS`, which agree).
pub const BLUE_SEAL_STONE: i32 = 6360;
pub const GREEN_SEAL_STONE: i32 = 6361;
pub const RED_SEAL_STONE: i32 = 6362;
pub const BLUE_STONE_POINTS: i64 = 3;
pub const GREEN_STONE_POINTS: i64 = 5;
pub const RED_STONE_POINTS: i64 = 10;

/// Java `calcContributionScore` and `calcAncientAdenaReward`: a stone is worth
/// as many points as Ancient Adena.
pub fn stone_value(blue: i64, green: i64, red: i64) -> i64 {
    blue * BLUE_STONE_POINTS + green * GREEN_STONE_POINTS + red * RED_STONE_POINTS
}

impl SevenSignsState {
    /// Java `setPlayerInfo`: sign a player up for `cabal` and `seal`, keeping
    /// any stones and Ancient Adena left from earlier cycles, and count the
    /// vote. Returns true when the player had no row yet.
    pub fn sign_up(&mut self, char_id: i32, cabal: Cabal, seal: Seal) -> bool {
        let is_new = !self.players.contains_key(&char_id);
        let player = self.players.entry(char_id).or_default();
        player.cabal = cabal;
        player.seal = seal as i32;
        // Java counts the vote for Dusk whenever the side is not "dawn".
        if cabal == Cabal::Dawn {
            self.dawn_seal_votes[seal.index()] += 1;
        } else {
            self.dusk_seal_votes[seal.index()] += 1;
        }
        is_new
    }

    /// Java `addPlayerStoneContrib`: record turned-in stones and add their
    /// points to the player's side. Returns the points they were worth, or
    /// `None` when they would take the player past `max_contribution`.
    pub fn add_stone_contribution(
        &mut self,
        char_id: i32,
        blue: i32,
        green: i32,
        red: i32,
        max_contribution: i64,
    ) -> Option<i64> {
        let points = stone_value(blue.into(), green.into(), red.into());
        let player = self.players.get_mut(&char_id)?;
        if player.contribution_score + points > max_contribution {
            return None;
        }
        player.blue_stones += blue;
        player.green_stones += green;
        player.red_stones += red;
        player.ancient_adena_amount += points;
        player.contribution_score += points;
        match player.cabal {
            Cabal::Dawn => self.dawn_stone_score += points,
            Cabal::Dusk => self.dusk_stone_score += points,
            Cabal::None => {}
        }
        Some(points)
    }

    /// Java `getAncientAdenaReward(objectId, true)`: hand out the Ancient Adena
    /// the player's turned-in stones earned and clear the stones.
    pub fn take_ancient_adena_reward(&mut self, char_id: i32) -> Option<i64> {
        let player = self.players.get_mut(&char_id)?;
        let reward = player.ancient_adena_amount;
        player.red_stones = 0;
        player.green_stones = 0;
        player.blue_stones = 0;
        player.ancient_adena_amount = 0;
        Some(reward)
    }
}

/// Java's `Math.round(float)`: halves round up, toward positive infinity.
pub fn java_round(value: f32) -> i32 {
    (value + 0.5).floor() as i32
}
