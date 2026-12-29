//! Grand Olympiad — the state model and noble registry (CT_0
//! `mechanics/olympiad/{Olympiad, OlympiadManager, OlympiadGame}`).

use std::collections::{HashMap, HashSet};

/// Which match queue a noble registers for (Java `CompetitionType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompetitionType {
    /// A 1v1 against the same class group (`_classBasedRegisters`).
    Classed,
    /// A 1v1 against anyone, class-irrelevant (`_nonClassBasedRegisters`).
    NonClassed,
}

/// A running 1v1 match (CT_0 `OlympiadGame` in one of the 22 stadiums).
#[derive(Debug, Clone)]
pub struct OlympiadMatch {
    /// The stadium index (CT_0 `_stadiumID`, 0-based).
    pub arena: usize,
    pub kind: CompetitionType,
    pub player_a: i32,
    pub player_b: i32,
    pub name_a: String,
    pub name_b: String,
    /// The fighters' base classes, for the fight log.
    pub class_a: i32,
    pub class_b: i32,
    /// `_gamestarted`: both fighters were ported into the stadium.
    pub in_arena: bool,
    /// `isOlympiadStart`: the fight is on and the two may attack each other.
    pub started: bool,
    /// `_playerOneDisconnected` / `_playerTwoDisconnected`: logged out after
    /// being ported in.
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
    /// Where each fighter stood before the port in, to send them back.
    pub return_a: (i32, i32, i32),
    pub return_b: (i32, i32, i32),
}

impl OlympiadMatch {
    pub fn has(&self, object_id: i32) -> bool {
        self.player_a == object_id || self.player_b == object_id
    }

    /// Whether this fighter was ported into the stadium and has not left the
    /// game since.
    pub fn is_fighting_in_arena(&self, object_id: i32) -> bool {
        self.in_arena
            && ((self.player_a == object_id && !self.disconnected_a)
                || (self.player_b == object_id && !self.disconnected_b))
    }

    /// CT_0 `getTitle`: "one / two", the match list's player column.
    pub fn title(&self) -> String {
        format!("{} / {}", self.name_a, self.name_b)
    }
}

/// A noble's persistent Olympiad record (Java `Olympiad.NOBLES` `StatSet`).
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
    /// A noble's very first record: `AltOlyStartPoints`, no matches yet
    /// (Java `registerNoble`'s fresh `StatSet`).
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

/// The Olympiad's live state (Java `Olympiad` singleton fields + the
/// `OlympiadManager` registration queues), held on `World`.
#[derive(Debug, Default)]
pub struct OlympiadState {
    /// The number of the season (Java `_currentCycle`).
    pub current_cycle: i32,
    /// Whether the daily competition window is open (Java `_inCompPeriod`).
    pub in_comp_period: bool,
    /// The game tick at which the current competition window closes; the
    /// "registration closed" gate compares against it.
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
    /// The matches currently running, one per busy stadium (Java the
    /// `OlympiadGameManager._tasks` with an attached game).
    pub matches: Vec<OlympiadMatch>,
    /// When the nobles waiting for each kind of match were last told that
    /// their games may be delayed.
    pub last_classed_delay_notice_tick: u64,
    pub last_non_classed_delay_notice_tick: u64,
    /// Everyone currently in a running match (Java `isInCompetition`): they
    /// can't register or unregister while fighting.
    pub in_competition: HashSet<i32>,
    /// The **previous** cycle's noble snapshot (`olympiad_nobles_eom`), which is
    /// what the Olympiad Manager's class leaderboard shows —
    /// `AltOlyShowMonthlyWinners = True` on this dist, so the board is the last
    /// completed cycle, not the live one. Refreshed at each round end.
    pub eom_nobles: Vec<crate::db::OlympiadEomRow>,
    /// The heroes crowned for the current cycle — `(char_id, hero_class_id)`
    /// (Java the `heroes` table). Recomputed at each olympiad end.
    pub heroes: Vec<(i32, i32)>,
    /// Which of them have collected the status at the Monument of Heroes
    /// (`heroes.claimed`). A crown alone does **not** make a hero: Java's
    /// `Hero.isHero` — the predicate `EnterWorld` reads to call `setHero` —
    /// requires the claim, so a crowned-but-unclaimed character logs in as an
    /// ordinary noble until they visit the monument.
    pub claimed_heroes: HashSet<i32>,
    /// How many times each character has ever been a hero (Java `heroes.count`),
    /// kept so a re-crown increments the tally.
    pub hero_counts: HashMap<i32, i32>,
    /// A crowned hero's display data (name + clan id) for the `ExHeroList`
    /// window — resolved even for offline heroes (Java `Hero._heroes` `StatSet`s).
    pub hero_info: HashMap<i32, HeroInfo>,
    /// Each hero's diary entries by char id (Java `Hero.HERO_DIARY`), oldest
    /// first — the notable-deeds log shown in the hero-diary window. Like
    /// Java, only the heroes crowned at boot and those who claimed since
    /// have an entry (an empty one counts); the round end clears it
    /// (`Hero.resetData`), and a hero without one has no diary page.
    pub hero_diary: HashMap<i32, Vec<DiaryEntry>>,
    /// Each hero's olympiad fights from before the current month (Java
    /// `Hero.HERO_FIGHTS`), oldest first, loaded and cleared with
    /// [`Self::hero_diary`].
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

/// The `ExHeroList` display fields for one hero (Java's per-hero `StatSet`).
#[derive(Debug, Clone, Default)]
pub struct HeroInfo {
    pub name: String,
    pub clan_id: i32,
    /// The hero's words (`heroes.message`), shown atop the diary window.
    pub message: String,
}

/// One hero-diary entry (Java a `heroes_diary` row): a timestamped notable deed.
#[derive(Debug, Clone, Copy)]
pub struct DiaryEntry {
    pub time: i64,
    /// Action code (Java `ACTION_*`): 1 = raid killed, 2 = gained hero,
    /// 3 = castle taken.
    pub action: i8,
    /// Action parameter (raid NPC id, or castle id), by action.
    pub param: i32,
}

impl OlympiadState {
    /// Whether `object_id` holds hero status — crowned **and** claimed (Java
    /// `Hero.isHero`).
    pub fn is_hero(&self, object_id: i32) -> bool {
        self.is_crowned(object_id) && self.claimed_heroes.contains(&object_id)
    }

    /// Whether `object_id` was crowned this cycle but has not collected the
    /// status yet (Java `Hero.isUnclaimedHero`).
    pub fn is_unclaimed_hero(&self, object_id: i32) -> bool {
        self.is_crowned(object_id) && !self.claimed_heroes.contains(&object_id)
    }

    /// Membership of the current crown, claimed or not (Java
    /// `HEROES.containsKey`).
    pub fn is_crowned(&self, object_id: i32) -> bool {
        self.heroes.iter().any(|(id, _)| *id == object_id)
    }
}

impl OlympiadState {
    /// Whether `object_id` is currently fighting a match (Java
    /// `OlympiadManager.isInCompetition`).
    pub fn is_in_competition(&self, object_id: i32) -> bool {
        self.in_competition.contains(&object_id)
    }

    /// Whether `object_id` sits in either registration queue (Java
    /// `OlympiadManager.isRegistered`).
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
        if let Some(i) = self.non_class_registers.iter().position(|&o| o == object_id) {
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
