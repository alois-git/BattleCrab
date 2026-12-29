//! `Olympiad.ini` — CT_0 `OlympiadConfig`: the season clock, the point
//! economy and the match rules.

use commons::config::PropertiesParser;

pub const OLYMPIAD_CONFIG_FILE: &str = "config/Olympiad.ini";

/// The pauses `OlympiadWaitTime` may take; any other value means 120.
const ALLOWED_WAIT_TIMES_SECS: [i64; 5] = [120, 60, 30, 15, 5];
const FALLBACK_WAIT_TIME_SECS: i64 = 120;

/// `OlympiadPeriod`: the unit a custom round length is counted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OlympiadPeriod {
    Day,
    Week,
    Month,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OlympiadConfig {
    /// `OlympiadEnabled`.
    pub enabled: bool,
    /// `OlympiadStartTime` (hour) and `OlympiadMin`: when the daily
    /// competition window opens.
    pub start_hour: i64,
    pub start_minute: i64,
    /// `OlympiadCPeriod` — how long the window stays open.
    pub comp_period_ms: i64,
    /// `OlympiadBattle` — a single match's time limit.
    pub battle_ms: i64,
    /// `OlympiadWPeriod` — the weekly point refresh interval.
    pub weekly_period_ms: i64,
    /// `OlympiadStartPoints` — what a new noble starts with.
    pub start_points: i32,
    /// `OlympiadWeeklyPoints` — added to every noble each week.
    pub weekly_points: i32,
    /// `OlympiadClassedParticipants` / `OlympiadNonClassedParticipants` — how
    /// many must wait before matches are made.
    pub classed_participants: usize,
    pub nonclassed_participants: usize,
    /// `OlympiadRegistrationDisplayNumber` — above 0, the waiting list page
    /// says "fewer/more than N" instead of the counts.
    pub registration_display_number: i32,
    /// `OlympiadBattleRewItem` and its counts for a classed / non-classed win.
    pub battle_reward_item: i32,
    pub classed_reward_count: i64,
    pub nonclassed_reward_count: i64,
    /// `OlympiadCompRewItem` — the gate pass the round's points are traded for.
    pub comp_reward_item: i32,
    /// `OlympiadGPPerPoint` — gate passes per point.
    pub gate_passes_per_point: i64,
    /// `OlympiadHeroPoints` — points a hero adds to their pass count.
    pub hero_points: i32,
    /// `OlympiadMaxPoints` — the most a single match can move.
    pub max_points: i32,
    /// `OlympiadShowMonthlyWinners` — the ranking page shows last round.
    pub show_monthly_winners: bool,
    /// `OlympiadAnnounceGames` — match starts are announced to everyone.
    pub announce_games: bool,
    /// `OlympiadRestrictedItems` — items barred from the arena.
    pub restricted_items: Vec<i32>,
    /// `OlympiadDisableBlessedSpiritShots`.
    pub disable_blessed_spiritshots: bool,
    /// `OlympiadEnchantLimit` — -1 is no limit.
    pub enchant_limit: i32,
    /// `OlympiadWaitTime` (seconds) — the pause before fighters are ported
    /// in; one of 120, 60, 30, 15 or 5.
    pub wait_time_secs: i64,
    /// `OlympiadUseCustomPeriodSettings` and the custom round:
    /// `OlympiadPeriod` × `OlympiadPeriodMultiplier`, competing on
    /// `OlympiadCompetitionDays` (Java `Calendar` numbering, Sunday = 1).
    pub use_custom_period_settings: bool,
    pub period: OlympiadPeriod,
    pub period_multiplier: i32,
    pub competition_days: Vec<i32>,
}

impl Default for OlympiadConfig {
    /// The dist's own values, so a test world matches production.
    fn default() -> Self {
        Self {
            enabled: true,
            start_hour: 18,
            start_minute: 0,
            comp_period_ms: 21_600_000,
            battle_ms: 360_000,
            weekly_period_ms: 604_800_000,
            start_points: 18,
            weekly_points: 3,
            classed_participants: 5,
            nonclassed_participants: 9,
            registration_display_number: 0,
            battle_reward_item: 6651,
            classed_reward_count: 50,
            nonclassed_reward_count: 30,
            comp_reward_item: 6651,
            gate_passes_per_point: 1000,
            hero_points: 300,
            max_points: 10,
            show_monthly_winners: true,
            announce_games: true,
            restricted_items: Vec::new(),
            disable_blessed_spiritshots: true,
            enchant_limit: -1,
            wait_time_secs: 30,
            use_custom_period_settings: false,
            period: OlympiadPeriod::Month,
            period_multiplier: 1,
            competition_days: vec![1, 2, 3, 4, 5, 6, 7],
        }
    }
}

impl OlympiadConfig {
    pub fn load_from(root: &str) -> Self {
        let d = Self::default();
        let p = PropertiesParser::load_rel(root, OLYMPIAD_CONFIG_FILE);
        let int_list = |raw: String| -> Vec<i32> {
            raw.split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect()
        };
        let wait_time_secs = i64::from(p.get_int("OlympiadWaitTime", d.wait_time_secs as i32));
        Self {
            enabled: p.get_bool("OlympiadEnabled", d.enabled),
            start_hour: i64::from(p.get_int("OlympiadStartTime", d.start_hour as i32)),
            start_minute: i64::from(p.get_int("OlympiadMin", d.start_minute as i32)),
            comp_period_ms: p.get_long("OlympiadCPeriod", d.comp_period_ms),
            battle_ms: p.get_long("OlympiadBattle", d.battle_ms),
            weekly_period_ms: p.get_long("OlympiadWPeriod", d.weekly_period_ms),
            start_points: p.get_int("OlympiadStartPoints", d.start_points),
            weekly_points: p.get_int("OlympiadWeeklyPoints", d.weekly_points),
            classed_participants: p
                .get_int("OlympiadClassedParticipants", d.classed_participants as i32)
                .max(0) as usize,
            nonclassed_participants: p
                .get_int(
                    "OlympiadNonClassedParticipants",
                    d.nonclassed_participants as i32,
                )
                .max(0) as usize,
            registration_display_number: p.get_int(
                "OlympiadRegistrationDisplayNumber",
                d.registration_display_number,
            ),
            battle_reward_item: p.get_int("OlympiadBattleRewItem", d.battle_reward_item),
            classed_reward_count: i64::from(
                p.get_int("OlympiadClassedRewItemCount", d.classed_reward_count as i32),
            ),
            nonclassed_reward_count: i64::from(p.get_int(
                "OlympiadNonClassedRewItemCount",
                d.nonclassed_reward_count as i32,
            )),
            comp_reward_item: p.get_int("OlympiadCompRewItem", d.comp_reward_item),
            gate_passes_per_point: i64::from(
                p.get_int("OlympiadGPPerPoint", d.gate_passes_per_point as i32),
            ),
            hero_points: p.get_int("OlympiadHeroPoints", d.hero_points),
            max_points: p.get_int("OlympiadMaxPoints", d.max_points),
            show_monthly_winners: p.get_bool("OlympiadShowMonthlyWinners", d.show_monthly_winners),
            announce_games: p.get_bool("OlympiadAnnounceGames", d.announce_games),
            restricted_items: int_list(p.get_string("OlympiadRestrictedItems", "")),
            disable_blessed_spiritshots: p.get_bool(
                "OlympiadDisableBlessedSpiritShots",
                d.disable_blessed_spiritshots,
            ),
            enchant_limit: p.get_int("OlympiadEnchantLimit", d.enchant_limit),
            wait_time_secs: if ALLOWED_WAIT_TIMES_SECS.contains(&wait_time_secs) {
                wait_time_secs
            } else {
                FALLBACK_WAIT_TIME_SECS
            },
            use_custom_period_settings: p.get_bool(
                "OlympiadUseCustomPeriodSettings",
                d.use_custom_period_settings,
            ),
            period: match p.get_string("OlympiadPeriod", "MONTH").trim() {
                "DAY" => OlympiadPeriod::Day,
                "WEEK" => OlympiadPeriod::Week,
                _ => OlympiadPeriod::Month,
            },
            period_multiplier: p.get_int("OlympiadPeriodMultiplier", d.period_multiplier),
            competition_days: int_list(p.get_string("OlympiadCompetitionDays", "1,2,3,4,5,6,7")),
        }
    }

    /// The unit a season is counted in: a month, unless the custom period
    /// settings are on.
    pub fn season_unit(&self) -> OlympiadPeriod {
        if self.use_custom_period_settings {
            self.period
        } else {
            OlympiadPeriod::Month
        }
    }

    /// How many units (see [`Self::season_unit`]) a season lasts.
    pub fn season_length(&self) -> i64 {
        if self.use_custom_period_settings {
            i64::from(self.period_multiplier.max(1))
        } else {
            1
        }
    }

    /// The competition window's opening time, as milliseconds past midnight.
    pub fn comp_start_ms_of_day(&self) -> i64 {
        (self.start_hour * 60 + self.start_minute) * 60 * 1000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The defaults claim to be the shipped values; hold them to it.
    #[test]
    fn default_config_matches_the_shipped_ini() {
        let loaded = OlympiadConfig::load_from(crate::data::DIST_GAME);
        assert_eq!(loaded, OlympiadConfig::default());
    }
}
