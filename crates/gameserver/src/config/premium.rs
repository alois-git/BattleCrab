//! `Custom/PremiumSystem.ini`: better rewards for premium accounts, and the PC café points.

use commons::config::PropertiesParser;

pub const PREMIUM_SYSTEM_CONFIG_FILE: &str = "config/Custom/PremiumSystem.ini";

#[derive(Debug, Clone)]
pub struct PremiumConfig {
    /// If false, nobody counts as premium.
    pub enabled: bool,
    /// `PremiumRateXp` / `PremiumRateSp` — multipliers applied to a premium
    /// killer's exp/sp reward.
    pub rate_xp: f64,
    pub rate_sp: f64,
    pub rate_drop_chance: f64,
    pub rate_drop_amount: f64,
    /// `PremiumRateSpoilChance` / `PremiumRateSpoilAmount` (1 / 2).
    pub rate_spoil_chance: f64,
    pub rate_spoil_amount: f64,
    pub rate_quest_xp: f64,
    pub rate_quest_sp: f64,
    /// Rates for single items. They replace the general rates above.
    pub rate_drop_chance_by_id: std::collections::HashMap<i32, f64>,
    pub rate_drop_amount_by_id: std::collections::HashMap<i32, f64>,

    pub pc_cafe_enabled: bool,
    pub pc_cafe_only_premium: bool,
    /// Whether players get a fixed number of points from time to time. Otherwise they get
    /// points for the experience they earn.
    pub pc_cafe_retail_like: bool,
    /// The time between two rewards, in milliseconds.
    pub pc_cafe_reward_time: i32,
    /// `MaxPcCafePoints` (200 000; a negative value is clamped to 0).
    pub pc_cafe_max_points: i32,
    /// The chance in percent to get double points. A value outside 0 to 100 counts as 1.
    pub pc_cafe_enable_double_points: bool,
    pub pc_cafe_double_points_chance: i32,
    /// `AcquisitionPointsRetailLikePoints`: how many points one reward gives.
    pub acquisition_pc_cafe_retail_like_points: i32,
    /// `AcquisitionPointsRate` (1.0; negative falls back to 1) — the
    /// exp-proportional multiplier in `exp * 0.0001 * rate`.
    pub pc_cafe_point_rate: f64,
    /// `AcquisitionPointsRandom`: gives a random amount between half and all of the points.
    pub pc_cafe_random_point: bool,
    /// `RewardLowExpKills` (True) / `RewardLowExpKillsChance` (50, clamped to
    /// 0..=100): a kill whose exp rounds the award down to 0 still pays 1
    /// point, this often.
    pub pc_cafe_reward_low_exp_kills: bool,
    pub pc_cafe_low_exp_kills_chance: i32,
}

impl Default for PremiumConfig {
    /// Off by default. The other values are those the system would use.
    fn default() -> Self {
        Self {
            enabled: false,
            rate_xp: 2.0,
            rate_sp: 2.0,
            rate_drop_chance: 2.0,
            rate_drop_amount: 1.0,
            rate_spoil_chance: 2.0,
            rate_spoil_amount: 1.0,
            rate_quest_xp: 1.0,
            rate_quest_sp: 1.0,
            rate_drop_chance_by_id: std::collections::HashMap::new(),
            rate_drop_amount_by_id: std::collections::HashMap::new(),
            pc_cafe_enabled: false,
            pc_cafe_only_premium: false,
            pc_cafe_retail_like: true,
            pc_cafe_reward_time: 300_000,
            pc_cafe_max_points: 200_000,
            pc_cafe_enable_double_points: false,
            pc_cafe_double_points_chance: 1,
            acquisition_pc_cafe_retail_like_points: 10,
            pc_cafe_point_rate: 1.0,
            pc_cafe_random_point: false,
            pc_cafe_reward_low_exp_kills: true,
            pc_cafe_low_exp_kills_chance: 50,
        }
    }
}

impl PremiumConfig {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(
            root,
            PREMIUM_SYSTEM_CONFIG_FILE,
        ))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        Self {
            enabled: p.get_bool("EnablePremiumSystem", d.enabled),
            rate_xp: p.get_float("PremiumRateXp", d.rate_xp as f32) as f64,
            rate_sp: p.get_float("PremiumRateSp", d.rate_sp as f32) as f64,
            rate_drop_chance: p.get_float("PremiumRateDropChance", 1.0) as f64,
            rate_drop_amount: p.get_float("PremiumRateDropAmount", 2.0) as f64,
            rate_spoil_chance: p.get_float("PremiumRateSpoilChance", 1.0) as f64,
            rate_spoil_amount: p.get_float("PremiumRateSpoilAmount", 2.0) as f64,
            rate_quest_xp: p.get_float("PremiumRateQuestXp", d.rate_quest_xp as f32) as f64,
            rate_quest_sp: p.get_float("PremiumRateQuestSp", d.rate_quest_sp as f32) as f64,
            rate_drop_chance_by_id: super::rates::parse_id_multiplier_list(&p.get_string(
                "PremiumRateDropChanceByItemId",
                "57,2;6656,1;6657,1;6658,1;6659,1;6660,1;6661,1;6662,1;8191,1",
            )),
            rate_drop_amount_by_id: super::rates::parse_id_multiplier_list(&p.get_string(
                "PremiumRateDropAmountByItemId",
                "57,2;6656,1;6657,1;6658,1;6659,1;6660,1;6661,1;6662,1;8191,1",
            )),
            pc_cafe_enabled: p.get_bool("PcCafeEnabled", d.pc_cafe_enabled),
            pc_cafe_only_premium: p.get_bool("PcCafeOnlyPremium", true),
            pc_cafe_retail_like: p.get_bool("PcCafeRetailLike", d.pc_cafe_retail_like),
            pc_cafe_reward_time: p.get_int("PcCafeRewardTime", d.pc_cafe_reward_time),
            pc_cafe_max_points: p.get_int("MaxPcCafePoints", d.pc_cafe_max_points).max(0),
            pc_cafe_enable_double_points: p.get_bool("DoublingAcquisitionPoints", true),
            // A value outside the range counts as 1.
            pc_cafe_double_points_chance: match p.get_int(
                "DoublingAcquisitionPointsChance",
                d.pc_cafe_double_points_chance,
            ) {
                v @ 0..=100 => v,
                _ => 1,
            },
            acquisition_pc_cafe_retail_like_points: p.get_int(
                "AcquisitionPointsRetailLikePoints",
                d.acquisition_pc_cafe_retail_like_points,
            ),
            pc_cafe_point_rate: {
                let v = p.get_float("AcquisitionPointsRate", d.pc_cafe_point_rate as f32) as f64;
                if v < 0.0 { 1.0 } else { v }
            },
            pc_cafe_random_point: p.get_bool("AcquisitionPointsRandom", d.pc_cafe_random_point),
            pc_cafe_reward_low_exp_kills: p
                .get_bool("RewardLowExpKills", d.pc_cafe_reward_low_exp_kills),
            // This one *is* clamped to the bounds rather than reset.
            pc_cafe_low_exp_kills_chance: p
                .get_int("RewardLowExpKillsChance", d.pc_cafe_low_exp_kills_chance)
                .clamp(0, 100),
        }
    }
}
