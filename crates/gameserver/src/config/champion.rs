//! `Custom/ChampionMonsters.ini`: stronger versions of ordinary monsters.
//!
//! When a monster spawns, it can become a champion. A champion has an aura and a title,
//! takes less damage, hits harder and gives better rewards.

use commons::config::PropertiesParser;

pub const CHAMPION_MONSTERS_CONFIG_FILE: &str = "config/Custom/ChampionMonsters.ini";

/// The `(item id, count)` pairs of `ChampionRewardItems`.
pub type ItemHolder = (i32, i64);

#[derive(Debug, Clone)]
pub struct ChampionConfig {
    pub enable: bool,
    /// `ChampionPassive`: champions attack nobody on their own.
    pub passive: bool,
    /// `ChampionFrequency` — percent chance, rolled once per spawn. `0`
    /// disables the roll even when `enable` is on.
    pub frequency: i32,
    /// `ChampionTitle`: put in front of the monster's title.
    pub title: String,
    /// `ChampionAura`: champions have a red circle around them.
    pub aura: bool,
    /// `ChampionMinLevel` / `ChampionMaxLevel` — inclusive level window the
    /// monster's own level must fall in to be eligible.
    pub min_level: i32,
    pub max_level: i32,
    /// Damage to a champion is divided by this. Its maximum HP does not change. 0 turns the
    /// division off.
    pub hp: i32,
    /// `ChampionHpRegen` — multiplies the finalized HP regen.
    pub hp_regen: f64,
    pub rewards_exp_sp: f64,
    /// `ChampionRewardsChance` / `ChampionRewardsAmount` — multiply the
    /// non-adena drop chance / amount.
    pub rewards_chance: f64,
    pub rewards_amount: f64,
    /// The same for adena. The chance only applies when adena has its own rate in
    /// `DropChanceMultiplierByItemId`.
    pub adenas_rewards_chance: f64,
    pub adenas_rewards_amount: f64,
    /// `ChampionAtk` — multiplies finalized P.Atk and M.Atk.
    pub atk: f64,
    /// `ChampionSpdAtk` — multiplies finalized P.Atk speed and M.Atk speed.
    pub spd_atk: f64,
    /// The chance in percent that a champion below or above the killer's level gives no
    /// reward item, see [`suppresses_reward_items`](Self::suppresses_reward_items).
    pub reward_lower_level_item_chance: i32,
    pub reward_higher_level_item_chance: i32,
    /// `ChampionRewardItems` — `id,count;id,count` pairs appended to a
    /// champion's drop list.
    pub reward_items: Vec<ItemHolder>,
}

impl Default for ChampionConfig {
    /// The feature is off, and the other values are those of a missing file.
    fn default() -> Self {
        Self {
            enable: false,
            passive: false,
            frequency: 0,
            title: "Champion".to_string(),
            aura: true,
            min_level: 20,
            max_level: 60,
            hp: 7,
            hp_regen: 1.0,
            rewards_exp_sp: 8.0,
            rewards_chance: 8.0,
            rewards_amount: 1.0,
            adenas_rewards_chance: 1.0,
            adenas_rewards_amount: 1.0,
            atk: 1.0,
            spd_atk: 1.0,
            reward_lower_level_item_chance: 0,
            reward_higher_level_item_chance: 0,
            reward_items: vec![(4356, 10)],
        }
    }
}

impl ChampionConfig {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(
            root,
            CHAMPION_MONSTERS_CONFIG_FILE,
        ))
    }

    fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        Self {
            enable: p.get_bool("ChampionEnable", d.enable),
            passive: p.get_bool("ChampionPassive", d.passive),
            frequency: p.get_int("ChampionFrequency", 5),
            title: p.get_string("ChampionTitle", &d.title),
            aura: p.get_bool("ChampionAura", d.aura),
            min_level: p.get_int("ChampionMinLevel", d.min_level),
            max_level: p.get_int("ChampionMaxLevel", 70),
            hp: p.get_int("ChampionHp", 8),
            hp_regen: p.get_float("ChampionHpRegen", d.hp_regen as f32) as f64,
            rewards_exp_sp: p.get_float("ChampionRewardsExpSp", d.rewards_exp_sp as f32) as f64,
            rewards_chance: p.get_float("ChampionRewardsChance", d.rewards_chance as f32) as f64,
            rewards_amount: p.get_float("ChampionRewardsAmount", d.rewards_amount as f32) as f64,
            adenas_rewards_chance: p.get_float(
                "ChampionAdenasRewardsChance",
                d.adenas_rewards_chance as f32,
            ) as f64,
            adenas_rewards_amount: p.get_float(
                "ChampionAdenasRewardsAmount",
                d.adenas_rewards_amount as f32,
            ) as f64,
            atk: p.get_float("ChampionAtk", d.atk as f32) as f64,
            spd_atk: p.get_float("ChampionSpdAtk", d.spd_atk as f32) as f64,
            reward_lower_level_item_chance: p.get_int(
                "ChampionRewardLowerLvlItemChance",
                d.reward_lower_level_item_chance,
            ),
            reward_higher_level_item_chance: p.get_int("ChampionRewardHigherLvlItemChance", 100),
            reward_items: parse_reward_items(&p.get_string("ChampionRewardItems", "6393,1")),
        }
    }

    /// Changes one setting by its name in the ini file.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        fn read<T: std::str::FromStr>(value: &str, into: &mut T) -> Result<(), String> {
            *into = value
                .parse()
                .map_err(|_| format!("'{value}' is not a valid value."))?;
            Ok(())
        }
        match name {
            "ChampionEnable" => read(value, &mut self.enable),
            "ChampionFrequency" => read(value, &mut self.frequency),
            "ChampionMinLevel" => read(value, &mut self.min_level),
            "ChampionMaxLevel" => read(value, &mut self.max_level),
            "ChampionHp" => read(value, &mut self.hp),
            "ChampionHpRegen" => read(value, &mut self.hp_regen),
            "ChampionAtk" => read(value, &mut self.atk),
            "ChampionSpdAtk" => read(value, &mut self.spd_atk),
            "ChampionRewardItems" => {
                self.reward_items = parse_reward_items(value);
                Ok(())
            }
            _ => Err(format!("There is no setting {name}.")),
        }
    }

    /// Whether the champion gives no extra reward item. `roll` is a random number from 0 to
    /// 99.
    ///
    /// Despite what the ini file says, the two settings are chances to get nothing. With 0
    /// for lower levels, a champion below the killer's level always gives the item. With
    /// 100 for higher levels, one above it never does. At equal levels it always does.
    pub fn suppresses_reward_items(&self, victim_level: i32, killer_level: i32, roll: i32) -> bool {
        if victim_level < killer_level {
            return roll < self.reward_lower_level_item_chance;
        }
        if victim_level > killer_level {
            return roll < self.reward_higher_level_item_chance;
        }
        false
    }
}

/// Reads `id,count;id,count`. Malformed parts are skipped.
fn parse_reward_items(raw: &str) -> Vec<ItemHolder> {
    raw.split(';')
        .filter(|s| !s.trim().is_empty())
        .filter_map(|s| {
            let mut parts = s.split(',');
            let id = parts.next()?.trim().parse::<i32>().ok()?;
            let count = parts.next()?.trim().parse::<i64>().ok()?;
            Some((id, count))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dist(rel: &str) -> String {
        format!("{}/../../dist/game/{rel}", env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn loads_the_dist_file() {
        let p = PropertiesParser::load(dist(CHAMPION_MONSTERS_CONFIG_FILE));
        let c = ChampionConfig::from_parser(&p);
        assert!(!c.enable, "ChampionEnable = False");
        assert!(!c.passive, "ChampionPassive = False");
        assert_eq!(c.frequency, 5);
        assert_eq!(c.title, "Champion");
        assert!(c.aura);
        assert_eq!((c.min_level, c.max_level), (20, 70));
        assert_eq!(c.hp, 8);
        assert_eq!(c.hp_regen, 1.0);
        assert_eq!(c.rewards_exp_sp, 8.0);
        assert_eq!(c.rewards_chance, 8.0);
        assert_eq!(c.rewards_amount, 1.0);
        assert_eq!(c.adenas_rewards_chance, 1.0);
        assert_eq!(c.adenas_rewards_amount, 1.0);
        assert_eq!(c.atk, 1.0);
        assert_eq!(c.spd_atk, 1.0);
        assert_eq!(c.reward_items, vec![(6393, 1)]);
        assert_eq!(c.reward_lower_level_item_chance, 0);
        assert_eq!(c.reward_higher_level_item_chance, 100);
    }

    #[test]
    fn parses_multiple_reward_items() {
        // The format the ini's own comment documents.
        assert_eq!(
            parse_reward_items("6393,1;57,5000"),
            vec![(6393, 1), (57, 5000)]
        );
    }

    #[test]
    fn skips_empty_and_malformed_reward_segments() {
        // A trailing `;` is the common hand-edit; it must not cost the whole list.
        assert_eq!(parse_reward_items("6393,1;"), vec![(6393, 1)]);
        assert_eq!(parse_reward_items("nonsense;57,10"), vec![(57, 10)]);
    }

    #[test]
    fn reward_item_suppression_keeps_javas_inverted_polarity() {
        // The delivered values are 0 for lower levels and 100 for higher ones.
        let c = ChampionConfig {
            reward_lower_level_item_chance: 0,
            reward_higher_level_item_chance: 100,
            ..Default::default()
        };
        // Champion below the killer: `roll < 0` is never true → always pays.
        assert!(!c.suppresses_reward_items(30, 40, 0));
        assert!(!c.suppresses_reward_items(30, 40, 99));
        // Champion above the killer: `roll < 100` is always true → never pays,
        // despite the ini calling 100 a "% Chance to obtain".
        assert!(c.suppresses_reward_items(40, 30, 0));
        assert!(c.suppresses_reward_items(40, 30, 99));
        // At equal levels the reward is always given.
        assert!(!c.suppresses_reward_items(35, 35, 0));
    }
}
