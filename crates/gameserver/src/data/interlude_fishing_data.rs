//! Ports of CT_0 Interlude's three fishing loaders — `data/xml/FishData`
//! (`data/stats/fishing/fishes.xml`), `FishingRodsData` (`fishingRods.xml`)
//! and `FishingMonstersData` (`fishingMonsters.xml`).
//!
//! These feed Interlude's pumping/reeling minigame
//! (`game_loop::activities::fishing`, CT_0 `mechanics/fishing/Fishing.java`):
//! a fish with HP and a combat timer, fought with the Pumping and Reeling
//! skills.

use crate::data::xml;
use crate::data::xml::{attr_f64, attr_i32, attr_str};
use quick_xml::events::Event;
use std::collections::HashMap;
use tracing::info;

pub const FISHES_FILE: &str = "data/stats/fishing/fishes.xml";
pub const FISHING_RODS_FILE: &str = "data/stats/fishing/fishingRods.xml";
pub const FISHING_MONSTERS_FILE: &str = "data/stats/fishing/fishingMonsters.xml";

/// Java `Fish` — one `<fish>` row.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Fish {
    pub fish_id: i32,
    pub item_id: i32,
    pub item_name: String,
    /// `fishGroup` as written (`swift`, `ugly`, `wide`, `easy_*`, `hard_*`,
    /// `fish_box`, `hs_fish`); Java maps it to a group id in `getGroupId`.
    pub fish_group: String,
    pub fish_level: i32,
    pub fish_bite_rate: f64,
    pub fish_guts: f64,
    pub fish_hp: i32,
    pub fish_max_length: i32,
    pub fish_length_rate: f64,
    pub hp_regen: f64,
    pub start_combat_time: i32,
    pub combat_duration: i32,
    pub guts_check_time: i32,
    pub guts_check_probability: f64,
    pub cheating_prob: f64,
    /// Java `getGroupId(fishGroup)`, the number the fish lookup and
    /// `ExFishingStart` use.
    pub fish_group_id: i32,
    /// Java `getGradeId(fishGrade)`: `fish_easy` 0, `fish_normal` 1,
    /// `fish_hard` 2 — the three maps `FishData` files a fish into.
    pub fish_grade: i32,
}

/// Java `FishingRod`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FishingRod {
    pub id: i32,
    pub item_id: i32,
    pub level: i32,
    pub name: String,
    pub damage: f64,
}

/// Java `FishingMonster` — the mob a reel-in can pull up instead of a fish.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct FishingMonster {
    pub user_min_level: i32,
    pub user_max_level: i32,
    pub npc_id: i32,
    pub probability: i32,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct InterludeFishingData {
    /// `[_fishEasy, _fishNormal, _fishHard]`, each keyed by `fishId` (a later
    /// row with the same id replaces an earlier one, as `Map.put` does).
    pub fish_by_grade: [HashMap<i32, Fish>; 3],
    /// `_fishingRods`, keyed by `fishingRodItemId`.
    pub rods: HashMap<i32, FishingRod>,
    /// `_fishingMonstersData`, keyed by `fishingMonsterId`.
    pub monsters: HashMap<i32, FishingMonster>,
}

/// Java `Fish.getGroupId`. `hs_fish` is 10 (CT_0 marks the number
/// "FIXME: Verify the ID"); anything unknown is 0, like `wide`.
fn group_id(group: &str) -> i32 {
    match group {
        "swift" => 1,
        "ugly" => 2,
        "fish_box" => 3,
        "easy_wide" => 4,
        "easy_swift" => 5,
        "easy_ugly" => 6,
        "hard_wide" => 7,
        "hard_swift" => 8,
        "hard_ugly" => 9,
        "hs_fish" => 10,
        _ => 0,
    }
}

/// Java `Fish.getGradeId`.
fn grade_id(grade: &str) -> Option<i32> {
    match grade {
        "fish_easy" => Some(0),
        "fish_normal" => Some(1),
        "fish_hard" => Some(2),
        _ => None,
    }
}

impl InterludeFishingData {
    pub fn load_from(file_path: &str) -> Self {
        let mut data = Self::default();
        let read = |f: &str| std::fs::read_to_string(format!("{file_path}{f}")).unwrap_or_default();

        for event in xml::events(&read(FISHES_FILE)) {
            if let Event::Empty(e) | Event::Start(e) = event
                && e.name().as_ref() == "fish"
            {
                let s = |k: &str| attr_str(&e, k).unwrap_or_default();
                let i = |k: &str| attr_i32(&e, k).unwrap_or(0);
                let f = |k: &str| attr_f64(&e, k).unwrap_or(0.0);
                // `getGradeId` answers -1 for an unknown grade, which the
                // switch then files nowhere.
                let Some(fish_grade) = grade_id(&s("fishGrade")) else {
                    continue;
                };
                let fish = Fish {
                    fish_id: i("fishId"),
                    item_id: i("itemId"),
                    item_name: s("itemName"),
                    fish_group_id: group_id(&s("fishGroup")),
                    fish_group: s("fishGroup"),
                    fish_level: i("fishLevel"),
                    fish_bite_rate: f("fishBiteRate"),
                    fish_guts: f("fishGuts"),
                    fish_hp: i("fishHp"),
                    fish_max_length: i("fishMaxLength"),
                    fish_length_rate: f("fishLengthRate"),
                    hp_regen: f("hpRegen"),
                    start_combat_time: i("startCombatTime"),
                    combat_duration: i("combatDuration"),
                    guts_check_time: i("gutsCheckTime"),
                    guts_check_probability: f("gutsCheckProbability"),
                    cheating_prob: f("cheatingProb"),
                    fish_grade,
                };
                data.fish_by_grade[fish_grade as usize].insert(fish.fish_id, fish);
            }
        }

        for event in xml::events(&read(FISHING_RODS_FILE)) {
            if let Event::Empty(e) | Event::Start(e) = event
                && e.name().as_ref() == "fishingRod"
            {
                let rod = FishingRod {
                    id: attr_i32(&e, "fishingRodId").unwrap_or(0),
                    item_id: attr_i32(&e, "fishingRodItemId").unwrap_or(0),
                    level: attr_i32(&e, "fishingRodLevel").unwrap_or(0),
                    name: attr_str(&e, "fishingRodName").unwrap_or_default(),
                    damage: attr_f64(&e, "fishingRodDamage").unwrap_or(0.0),
                };
                data.rods.insert(rod.item_id, rod);
            }
        }

        for event in xml::events(&read(FISHING_MONSTERS_FILE)) {
            if let Event::Empty(e) | Event::Start(e) = event
                && e.name().as_ref() == "fishingMonster"
            {
                let m = FishingMonster {
                    user_min_level: attr_i32(&e, "userMinLevel").unwrap_or(0),
                    user_max_level: attr_i32(&e, "userMaxLevel").unwrap_or(0),
                    npc_id: attr_i32(&e, "fishingMonsterId").unwrap_or(0),
                    probability: attr_i32(&e, "probability").unwrap_or(0),
                };
                data.monsters.insert(m.npc_id, m);
            }
        }

        info!("FishData: Loaded {} fishes.", data.fish_count());
        info!("FishingRodsData: Loaded {} fishing rods.", data.rods.len());
        info!(
            "FishingMonstersData: Loaded {} fishing monsters.",
            data.monsters.len()
        );
        data
    }

    /// Java's log line: `_fishEasy.size() + _fishNormal.size() + _fishHard.size()`.
    pub fn fish_count(&self) -> usize {
        self.fish_by_grade.iter().map(HashMap::len).sum()
    }

    pub fn empty() -> Self {
        Self::default()
    }

    /// Java `FishData.getFish(level, group, grade)`: every fish of that grade
    /// with exactly that level and group, in fish id order (Java walks a
    /// `HashMap`, whose order is no more meaningful). Empty for a grade
    /// outside 0..=2.
    pub fn fish_for(&self, level: i32, group: i32, grade: i32) -> Vec<&Fish> {
        let Some(by_id) = usize::try_from(grade).ok().and_then(|g| self.fish_by_grade.get(g)) else {
            return Vec::new();
        };
        let mut found: Vec<&Fish> = by_id
            .values()
            .filter(|f| f.fish_level == level && f.fish_group_id == group)
            .collect();
        found.sort_by_key(|f| f.fish_id);
        found
    }

    /// Java `FishingRodsData.getFishingRod(itemId)`.
    pub fn rod(&self, item_id: i32) -> Option<&FishingRod> {
        self.rods.get(&item_id)
    }

    /// Java `FishingMonstersData.getFishingMonster(level)`: the first monster
    /// whose player level range holds `level` (the ranges do not overlap).
    pub fn monster_for_level(&self, level: i32) -> Option<&FishingMonster> {
        self.monsters
            .values()
            .find(|m| level >= m.user_min_level && level <= m.user_max_level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts are what CT_0's three loaders report on its own datapack:
    /// 278 `<fish>` rows with distinct ids per grade, 6 rods, 8 monsters.
    #[test]
    fn ct0_fishing_tables_load() {
        let d = InterludeFishingData::load_from(crate::data::DIST_GAME);
        assert_eq!(d.fish_count(), 278);
        assert_eq!(d.rods.len(), 6);
        assert_eq!(d.monsters.len(), 8);

        // fishes.xml row 1: Small Nimble Green Fish, a normal-grade swift fish.
        let nimble = &d.fish_by_grade[1][&1];
        assert_eq!(nimble.item_id, 6411);
        assert_eq!(nimble.fish_group, "swift");
        assert_eq!(nimble.fish_hp, 100);
        assert_eq!(nimble.combat_duration, 24);
        assert_eq!(nimble.fish_group_id, 1);

        // Level 1 normal-grade swift fish: just the one.
        let ids: Vec<i32> = d.fish_for(1, 1, 1).iter().map(|f| f.item_id).collect();
        assert_eq!(ids, vec![6411]);
        assert_eq!(d.monster_for_level(5).map(|m| m.npc_id), None);
        assert_eq!(d.monster_for_level(30).map(|m| m.npc_id), Some(18321));

        // fishingRods.xml: Baby Duck Rod (6529), level 20, damage 20.
        let rod = &d.rods[&6529];
        assert_eq!((rod.level, rod.damage), (20, 20.0));

        // fishingMonsters.xml: 18319 for players 6..15 at 5%.
        let m = d.monsters[&18319];
        assert_eq!(
            (m.user_min_level, m.user_max_level, m.probability),
            (6, 15, 5)
        );
    }
}
