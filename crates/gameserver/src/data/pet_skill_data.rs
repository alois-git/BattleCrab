//! Port of CT_0 `data/xml/PetSkillData` — `data/PetSkillData.xml`, the
//! `(summon npc id → skill id, skill level)` table that
//! `RequestActionUse.useSkill(player, skillId, …)` resolves a **servitor's**
//! skill level through (`PetSkillData.getAvailableLevel(summon, skillId)`).
//! Pets resolve through `PetData` instead.

use crate::data::xml;
use crate::data::xml::attr_str;
use quick_xml::events::Event;
use std::collections::HashMap;
use tracing::info;

pub const PET_SKILL_DATA_FILE: &str = "data/PetSkillData.xml";

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct PetSkillData {
    /// npc id → `(skill id, skill level)` rows, in file order. Level 0 means
    /// "scale with the summon's level" (see [`Self::available_level`]).
    trees: HashMap<i32, Vec<(i32, i32)>>,
}

impl PetSkillData {
    pub fn load_from(file_path: &str) -> Self {
        let mut trees: HashMap<i32, Vec<(i32, i32)>> = HashMap::new();
        let mut count = 0;
        if let Ok(content) = std::fs::read_to_string(format!("{file_path}{PET_SKILL_DATA_FILE}")) {
            for event in xml::events(&content) {
                let e = match event {
                    Event::Start(e) | Event::Empty(e) => e,
                    _ => continue,
                };
                if e.name().as_ref() != "skill" {
                    continue;
                }
                let get = |key: &str| attr_str(&e, key).and_then(|v| v.trim().parse::<i32>().ok());
                let (Some(npc_id), Some(skill_id), Some(level)) =
                    (get("npcId"), get("skillId"), get("skillLevel"))
                else {
                    continue;
                };
                trees.entry(npc_id).or_default().push((skill_id, level));
                count += 1;
            }
        }
        info!(
            "PetSkillData: Loaded {count} skills for {} summons.",
            trees.len()
        );
        Self { trees }
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self::default()
    }

    /// CT_0 `PetSkillData.getAvailableLevel(summon, skillId)`: 0 when the
    /// summon has no such row. A level-0 row scales with the summon's level
    /// (`level / 10` below 70, `7 + (level - 70) / 5` from 70, at least 1,
    /// capped at the skill's max level); otherwise the highest listed level.
    pub fn available_level(
        &self,
        npc_id: i32,
        summon_level: i32,
        skill_id: i32,
        max_skill_level: i32,
    ) -> i32 {
        let Some(tree) = self.trees.get(&npc_id) else {
            return 0;
        };
        let mut level = 0;
        for &(id, lvl) in tree {
            if id != skill_id {
                continue;
            }
            if lvl == 0 {
                level = if summon_level < 70 {
                    (summon_level / 10).max(1)
                } else {
                    7 + (summon_level - 70) / 5
                };
                if level > max_skill_level {
                    level = max_skill_level;
                }
                break;
            } else if summon_level >= 1 && lvl > level {
                level = lvl;
            }
        }
        level
    }

    #[cfg(test)]
    pub fn insert_for_test(&mut self, npc_id: i32, skill_id: i32, level: i32) {
        self.trees.entry(npc_id).or_default().push((skill_id, level));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dist/game/");

    #[test]
    fn loads_the_real_dist_file() {
        let data = PetSkillData::load_from(DIST);
        // Siege Golem 14737: Siege Hammer 4079 at a fixed level 1.
        assert_eq!(data.available_level(14737, 55, 4079, 1), 1);
        // Corrupted Man 14038: Steal Blood 4260 at level 0 → scales.
        assert_eq!(data.available_level(14038, 45, 4260, 10), 4);
        assert_eq!(data.available_level(14038, 78, 4260, 10), 8);
        assert_eq!(data.available_level(14038, 5, 4260, 10), 1);
        // Not this summon's skill.
        assert_eq!(data.available_level(14737, 55, 4260, 10), 0);
    }
}
