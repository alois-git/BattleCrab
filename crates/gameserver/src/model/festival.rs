//! The Festival of Darkness: five halls per side, one per level range, where
//! parties of one side fight for blood offerings that become the side's
//! festival score.

use std::collections::{BTreeMap, HashMap};

use crate::model::seven_signs::Cabal;

/// The five level ranges.
pub const FESTIVAL_COUNT: usize = 5;
/// The points a level range gives the side whose party leads it.
pub const LEVEL_SCORES: [i32; FESTIVAL_COUNT] = [60, 70, 100, 120, 150];
pub const BLOOD_OFFERING: i32 = 5901;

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
/// `seven_signs_festival` row).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FestivalRecord {
    pub festival_id: usize,
    pub cabal: Cabal,
    pub cycle: i32,
    pub date_ms: i64,
    /// The number of blood offerings.
    pub score: i64,
    /// Names joined by commas.
    pub members: String,
    /// In the order of the names. 0 stands for a character that no longer
    /// existed when old records received their ids.
    pub member_ids: Vec<i32>,
    /// The members who have taken their share of the fees.
    pub claimed_ids: Vec<i32>,
    pub elapsed_seconds: i32,
}

/// A record's place in its cycle's table: Dusk 0..5, Dawn 5..10.
pub fn record_index(cabal: Cabal, festival_id: usize) -> usize {
    if cabal == Cabal::Dawn {
        festival_id + FESTIVAL_COUNT
    } else {
        festival_id
    }
}

/// A place where a monster of a wave stands. While its monster is alive or on
/// its way, the place is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpawnSlot {
    CornerLeader(usize),
    MiddleArcher(usize),
    Heavy(usize),
    LightSetA(usize),
    LightSetB(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MonsterKind {
    CornerLeader,
    /// The escort of a corner leader.
    Private,
    CornerArcher,
    MiddleArcher,
    Heavy,
    Light,
    /// Called by the party itself to make the festival harder.
    Supporter,
    Chest,
    /// Walks to the witch and explodes there.
    Flame,
    /// Appears when a light monster swaps places with its attacker.
    EvokedSpirit,
}

/// A living monster of a hall.
#[derive(Clone, Debug)]
pub struct FestivalMonster {
    pub room: RoomKey,
    pub kind: MonsterKind,
    pub slot: Option<SpawnSlot>,
    /// The corner of a leader, its escort and its archers.
    pub corner: Option<usize>,
    pub is_strong: bool,
    /// Somebody who is not in the hall's party touched it, so it is worth
    /// fewer offerings.
    pub is_spoiled: bool,
    pub has_called_archers: bool,
    pub next_look_ms: i64,
    pub vanishes_at_ms: Option<i64>,
    pub explodes_at_ms: Option<i64>,
}

#[derive(Clone, Copy, Debug)]
pub struct PendingSpawn {
    pub slot: SpawnSlot,
    pub due_ms: i64,
}

/// A festival under way in one hall. A spawn that is still pending goes away
/// with the run, so nothing can appear in a closed hall.
#[derive(Clone, Debug)]
pub struct FestivalRun {
    pub opened_at_ms: i64,
    pub witch: i32,
    pub pending_spawns: Vec<PendingSpawn>,
    pub next_wave_ms: i64,
    pub played_music_count: usize,
    pub corners_were_cleared: bool,
    pub chests_have_spawned: bool,
    pub farewell_was_said: bool,
    pub last_flame_ms: Option<i64>,
    pub last_challenge_ms: i64,
    pub next_focused_attack_ms: i64,
    /// When the party that asked to leave is sent out.
    pub leave_at_ms: Option<i64>,
}

#[derive(Debug, Default)]
pub struct FestivalState {
    /// Records by Seven Signs cycle, then by [`record_index`].
    pub records: BTreeMap<i32, BTreeMap<usize, FestivalRecord>>,
    /// The cycle whose records are current.
    pub signs_cycle: i32,
    /// The last minute the clock acted on, counted from 1970.
    pub last_clock_minute: Option<i64>,
    /// The party that has paid for each hall.
    pub parties: HashMap<RoomKey, u32>,
    pub runs: BTreeMap<RoomKey, FestivalRun>,
    pub monsters: HashMap<i32, FestivalMonster>,
}

impl FestivalState {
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
