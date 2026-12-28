//! The Festival of Darkness (CT_0 `SevenSignsFestival`): five arenas per
//! side, one per level range, where parties of one side fight for blood
//! offerings that become the side's festival score.

use std::collections::{BTreeMap, HashMap};

use crate::model::seven_signs::Cabal;

/// The five level ranges (Java `FESTIVAL_COUNT`).
pub const FESTIVAL_COUNT: usize = 5;
/// The points a level range gives the side whose party leads it (Java
/// `FESTIVAL_LEVEL_SCORES`).
pub const LEVEL_SCORES: [i32; FESTIVAL_COUNT] = [60, 70, 100, 120, 150];
/// Blood offering (Java `FESTIVAL_OFFERING_ID`) and what each one scores.
pub const OFFERING_ID: i32 = 5901;
pub const OFFERING_VALUE: i64 = 5;

/// One of the ten halls: a side and a level range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RoomKey {
    pub side: Cabal,
    pub festival_id: usize,
}

impl RoomKey {
    pub fn all() -> impl Iterator<Item = RoomKey> {
        [Cabal::Dusk, Cabal::Dawn].into_iter().flat_map(|side| {
            (0..FESTIVAL_COUNT).map(move |festival_id| RoomKey { side, festival_id })
        })
    }
}

/// One side's best party of one level range in one Seven Signs cycle (a
/// `seven_signs_festival` row). `members` are names joined by commas.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FestivalRecord {
    pub festival_id: usize,
    pub cabal: Cabal,
    pub cycle: i32,
    pub date_ms: i64,
    pub score: i64,
    pub members: String,
}

/// A record's place in its cycle's table: Dusk 0..5, Dawn 5..10.
pub fn record_index(cabal: Cabal, festival_id: usize) -> usize {
    if cabal == Cabal::Dawn {
        festival_id + FESTIVAL_COUNT
    } else {
        festival_id
    }
}

/// The parties signed up, or that last fought, per level range. A level
/// range can hold `None`: CT_0 keeps the key when a party is struck off, and
/// a kept key still counts as a sign-up.
pub type Participants = BTreeMap<usize, Option<Vec<i32>>>;

/// The steps of a festival run (CT_0 `FestivalManager.run`, whose waits
/// become scheduled steps).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FestivalStep {
    /// The start of a cycle.
    Run,
    /// The sign-up time is over.
    SignUpOver,
    /// Nobody signed up; a cycle has been waited out.
    NobodyWaitOver,
    FirstSpawn,
    FirstSwarm,
    SecondSpawn,
    SecondSwarm,
    ChestSpawn,
    End,
}

/// A monster spot of an arena, and the monster on it.
#[derive(Clone, Debug)]
pub struct ArenaMonster {
    pub npc_id: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub heading: i32,
    pub respawn_ms: u64,
    /// Blood offerings per kill: 2 for the increased challenge, 5 for a chest.
    pub offering_bonus: i64,
    pub oid: Option<i32>,
}

/// One running arena (CT_0 `DarknessFestival`).
#[derive(Clone, Debug)]
pub struct Arena {
    pub cabal: Cabal,
    pub festival_id: usize,
    pub challenge_increased: bool,
    /// Where the party lands, the centre the monsters swarm to.
    pub start: (i32, i32, i32),
    pub witch_oid: Option<i32>,
    pub monsters: Vec<ArenaMonster>,
    pub participants: Option<Vec<i32>>,
    /// Where each participant stood before the arena.
    pub original_locations: HashMap<i32, (i32, i32, i32)>,
    /// Bumped when the arena is emptied, so pending respawns lapse.
    pub generation: u32,
}

#[derive(Debug, Default)]
pub struct FestivalState {
    /// Records by Seven Signs cycle, then by [`record_index`].
    pub records: BTreeMap<i32, BTreeMap<usize, FestivalRecord>>,
    /// The cycle whose records are current (Java `_signsCycle`).
    pub signs_cycle: i32,
    pub dawn_participants: Participants,
    pub dusk_participants: Participants,
    pub dawn_previous: Participants,
    pub dusk_previous: Participants,
    pub dawn_final_scores: BTreeMap<usize, i64>,
    pub dusk_final_scores: BTreeMap<usize, i64>,
    /// Whether a festival manager was ever started (Java `_managerInstance`).
    pub manager_started: bool,
    /// Bumped when the manager is started or cancelled, so a stale `Run`
    /// lapses.
    pub manager_generation: u32,
    /// When the next run is due (Java's fixed-rate schedule).
    pub next_run_ms: i64,
    /// Whether the run in progress still schedules the next one.
    pub manager_cancelled: bool,
    pub next_cycle_start_ms: i64,
    pub next_festival_start_ms: i64,
    /// Sign-ups are closed (Java `_festivalInitialized`).
    pub initialized: bool,
    /// Monsters are out (Java `_festivalInProgress`).
    pub in_progress: bool,
    /// Arenas by `10 + id` (Dusk) and `20 + id` (Dawn). CT_0 never empties
    /// this map, so an arena of an earlier run stays in it.
    pub arenas: BTreeMap<i32, Arena>,
    /// Which arena and spot each living festival monster belongs to.
    pub monster_spots: HashMap<i32, (i32, usize)>,
}

impl FestivalState {
    pub fn participants(&self, cabal: Cabal) -> &Participants {
        if cabal == Cabal::Dawn {
            &self.dawn_participants
        } else {
            &self.dusk_participants
        }
    }

    pub fn participants_mut(&mut self, cabal: Cabal) -> &mut Participants {
        if cabal == Cabal::Dawn {
            &mut self.dawn_participants
        } else {
            &mut self.dusk_participants
        }
    }

    pub fn previous(&self, cabal: Cabal) -> &Participants {
        if cabal == Cabal::Dawn {
            &self.dawn_previous
        } else {
            &self.dusk_previous
        }
    }

    pub fn previous_mut(&mut self, cabal: Cabal) -> &mut Participants {
        if cabal == Cabal::Dawn {
            &mut self.dawn_previous
        } else {
            &mut self.dusk_previous
        }
    }

    /// Java `getHighestScoreData`: this cycle's record, or a blank one.
    pub fn highest_record(&self, cabal: Cabal, festival_id: usize) -> FestivalRecord {
        self.records
            .get(&self.signs_cycle)
            .and_then(|cycle| cycle.get(&record_index(cabal, festival_id)))
            .cloned()
            .unwrap_or_default()
    }

    /// Java `getOverallHighestScoreData`: the best record of a level range
    /// over every cycle; the first found wins a tie.
    pub fn overall_highest_record(&self, festival_id: usize) -> Option<&FestivalRecord> {
        let mut best: Option<&FestivalRecord> = None;
        for record in self.records.values().flat_map(|cycle| cycle.values()) {
            if record.festival_id == festival_id && record.score > best.map_or(0, |b| b.score) {
                best = Some(record);
            }
        }
        best
    }
}

/// The level range's name on the guides' pages.
pub fn festival_name(festival_id: usize) -> &'static str {
    match festival_id {
        0 => "Level 31 or lower",
        1 => "Level 42 or lower",
        2 => "Level 53 or lower",
        3 => "Level 64 or lower",
        _ => "No Level Limit",
    }
}
