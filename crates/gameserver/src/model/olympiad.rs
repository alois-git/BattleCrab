//! The state of the Grand Olympiad: the season, the registered nobles, the running matches,
//! the points and the heroes.

use std::collections::{HashMap, HashSet};

/// The kinds of match a noble can register for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionType {
    /// Against a player of the same class.
    Classed,
    /// Against a player of any class.
    NonClassed,
}

/// A running match between two players, in one of the 22 stadiums.
#[derive(Debug, Clone)]
pub struct OlympiadMatch {
    /// The number of the stadium, starting at 0.
    pub arena: usize,
    pub kind: CompetitionType,
    pub player_a: i32,
    pub player_b: i32,
    pub name_a: String,
    pub name_b: String,
    /// The fighters' base classes, for the fight log.
    pub class_a: i32,
    pub class_b: i32,
    /// Both fighters were teleported into the stadium.
    pub in_arena: bool,
    /// The fight has begun and the two may attack each other.
    pub started: bool,
    /// The fighter logged out after being teleported in.
    pub disconnected_a: bool,
    pub disconnected_b: bool,
    /// Wall-clock start of the fight, for the fight log.
    pub start_ms: i64,
    /// Game tick at which an undecided fight ends (`OlympiadBattle`).
    pub deadline_tick: u64,
    /// The damage each fighter did to the other. When the time runs out, the
    /// one who did more wins.
    pub damage_by_a: f64,
    pub damage_by_b: f64,
    /// Where the fighters stood before the match, to send them back.
    pub return_a: (i32, i32, i32),
    pub return_b: (i32, i32, i32),
}

impl OlympiadMatch {
    pub fn has(&self, object_id: i32) -> bool {
        self.player_a == object_id || self.player_b == object_id
    }

    /// Whether this fighter is in the stadium and still online.
    pub fn is_fighting_in_arena(&self, object_id: i32) -> bool {
        self.in_arena
            && ((self.player_a == object_id && !self.disconnected_a)
                || (self.player_b == object_id && !self.disconnected_b))
    }

    /// The names of both fighters, for the list of matches.
    pub fn title(&self) -> String {
        format!("{} / {}", self.name_a, self.name_b)
    }
}

/// The Olympiad record of a noble.
#[derive(Debug, Clone)]
pub struct NobleStats {
    pub class_id: i32,
    pub name: String,
    pub points: i32,
    pub comp_done: i32,
    pub comp_won: i32,
    pub comp_lost: i32,
    pub comp_drawn: i32,
}

impl NobleStats {
    /// The first record of a noble: `AltOlyStartPoints` and no matches.
    pub fn fresh(class_id: i32, name: String, start_points: i32) -> Self {
        Self {
            class_id,
            name,
            points: start_points,
            comp_done: 0,
            comp_won: 0,
            comp_lost: 0,
            comp_drawn: 0,
        }
    }
}

/// The Grand Olympiad Manager NPC, which shouts the match announcements.
pub const OLYMPIAD_MANAGER_NPC: i32 = 31688;

#[derive(Debug, Default)]
pub struct OlympiadState {
    /// The number of the season.
    pub current_cycle: i32,
    /// Whether matches can take place at this time of day.
    pub in_comp_period: bool,
    /// The tick at which the matches end for today.
    pub comp_end_tick: u64,
    pub registration_end_announced: bool,
    pub season_start_ms: i64,
    pub weekly_bonuses_given: i32,
    /// A GM ended the season. It ends once no match is running.
    pub end_requested: bool,
    /// Every noble who has ever registered, by character object id. They stay
    /// from season to season.
    pub nobles: HashMap<i32, NobleStats>,
    /// Object ids waiting for a non-classed match, in join order.
    pub non_class_registers: Vec<i32>,
    /// Object ids waiting for a classed match, by class id, in join order.
    pub class_registers: HashMap<i32, Vec<i32>>,
    /// One match for each stadium in use.
    pub matches: Vec<OlympiadMatch>,
    /// When the nobles waiting for each kind of match were last told that
    /// their games may be delayed.
    pub last_classed_delay_notice_tick: u64,
    pub last_non_classed_delay_notice_tick: u64,
    /// Everyone in a running match. They cannot register or unregister.
    pub in_competition: HashSet<i32>,
    /// The results of the last finished season. The manager's ranking shows these, not the
    /// running season.
    pub eom_nobles: Vec<crate::db::OlympiadEomRow>,
    /// The heroes of this season, as `(char_id, hero_class_id)`.
    pub heroes: Vec<(i32, i32)>,
    /// The heroes who have claimed their status at the Monument of Heroes. Until then they
    /// are ordinary nobles.
    pub claimed_heroes: HashSet<i32>,
    /// How many times each character has been a hero.
    pub hero_counts: HashMap<i32, i32>,
    /// The names and clans of the heroes, so `ExHeroList` can also show heroes who are
    /// offline.
    pub hero_info: HashMap<i32, HeroInfo>,
    /// The diary of each hero, oldest entry first. A hero without an entry in this map has
    /// no diary page. It is cleared at the end of the season.
    pub hero_diary: HashMap<i32, Vec<DiaryEntry>>,
    /// The matches of each hero before the current month, oldest first. They are loaded and
    /// cleared together with [`Self::hero_diary`].
    pub hero_fights: HashMap<i32, Vec<HeroFight>>,
}

/// One past fight of a hero (an `olympiad_fights` row seen from the hero's
/// side), for the fight-history window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeroFight {
    pub opponent_id: i32,
    pub opponent_class: i32,
    pub start_ms: i64,
    pub duration_ms: i64,
    pub classed: bool,
    pub result: FightResult,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FightResult {
    Victory,
    Loss,
    Draw,
}

/// What `ExHeroList` shows for a hero.
#[derive(Debug, Clone, Default)]
pub struct HeroInfo {
    pub name: String,
    pub clan_id: i32,
    /// The words of the hero (`heroes.message`), shown above the diary.
    pub message: String,
}

/// Something notable a hero did, with the time.
#[derive(Debug, Clone, Copy)]
pub struct DiaryEntry {
    pub time: i64,
    /// 1 for a killed raid boss, 2 for becoming a hero, 3 for a captured castle.
    pub action: i8,
    /// Action parameter (raid NPC id, or castle id), by action.
    pub param: i32,
}

impl OlympiadState {
    /// Whether the character was chosen as a hero and has claimed it.
    pub fn is_hero(&self, object_id: i32) -> bool {
        self.is_crowned(object_id) && self.claimed_heroes.contains(&object_id)
    }

    /// Whether the character was chosen as a hero but has not claimed it yet.
    pub fn is_unclaimed_hero(&self, object_id: i32) -> bool {
        self.is_crowned(object_id) && !self.claimed_heroes.contains(&object_id)
    }

    /// Whether the character was chosen as a hero, claimed or not.
    pub fn is_crowned(&self, object_id: i32) -> bool {
        self.heroes.iter().any(|(id, _)| *id == object_id)
    }
}

impl OlympiadState {
    pub fn is_in_competition(&self, object_id: i32) -> bool {
        self.in_competition.contains(&object_id)
    }

    /// Whether the character waits for a match of either kind.
    pub fn is_registered(&self, object_id: i32) -> bool {
        self.non_class_registers.contains(&object_id)
            || self
                .class_registers
                .values()
                .any(|set| set.contains(&object_id))
    }

    /// Drop `object_id` from whichever queue holds it; returns the queue it was
    /// removed from, or `None` if it was not registered.
    pub fn remove_registration(&mut self, object_id: i32) -> Option<CompetitionType> {
        if let Some(i) = self
            .non_class_registers
            .iter()
            .position(|&o| o == object_id)
        {
            self.non_class_registers.remove(i);
            return Some(CompetitionType::NonClassed);
        }
        for list in self.class_registers.values_mut() {
            if let Some(i) = list.iter().position(|&o| o == object_id) {
                list.remove(i);
                return Some(CompetitionType::Classed);
            }
        }
        None
    }
}
