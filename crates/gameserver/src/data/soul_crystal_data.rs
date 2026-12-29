//! Which monsters can raise the level of a Soul Crystal, and with what chance
//! (`data/LevelUpCrystalData.xml`). Quest 350 (Enhance Your Weapon) uses it. It also has
//! the level of each crystal and the crystal that follows it.
//!
//! The red, green and blue crystals have the levels 0 to 18 here, but Interlude only
//! reaches about 13.

use std::collections::HashMap;

use crate::data::xml;
use crate::data::xml::attr_str;
use quick_xml::events::Event;
use tracing::{info, warn};

const CRYSTAL_FILE: &str = "data/LevelUpCrystalData.xml";

/// Who in the party gets the higher crystal. A player without a party is always the one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum AbsorbType {
    /// Only whoever struck the killing blow.
    #[default]
    LastHit,
    /// Every party member holding a crystal.
    FullParty,
    /// One member of the party, chosen at random. It can be one without a crystal.
    PartyOneRandom,
    /// A cascading 33%-per-member roll over the party.
    PartyRandom,
}

impl AbsorbType {
    fn parse(s: &str) -> Self {
        match s {
            "FULL_PARTY" => Self::FullParty,
            "PARTY_ONE_RANDOM" => Self::PartyOneRandom,
            "PARTY_RANDOM" => Self::PartyRandom,
            _ => Self::LastHit,
        }
    }
}

/// One monster's leveling rule for a given crystal level.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct LevelingInfo {
    pub absorb_type: AbsorbType,
    /// Whether the crystal must be used on the monster (skill 2096) before it dies, when it
    /// has less than half of its HP.
    pub skill_needed: bool,
    /// The chance in percent.
    pub chance: i32,
    /// Rolled once per kill for the whole party, before any crystal's own `chance`.
    pub kill_chance_per_mille: Option<i32>,
}

/// A Soul Crystal item: its stage and the item it becomes when it levels.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct SoulCrystal {
    pub level: i32,
    pub leveled_item_id: i32,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct SoulCrystalData {
    /// By item id: the stage of the crystal and the item of the next stage.
    crystals: HashMap<i32, SoulCrystal>,
    /// By NPC id and level of the crystal: how the crystal grows.
    npc_info: HashMap<i32, HashMap<i32, LevelingInfo>>,
}

impl SoulCrystalData {
    pub fn load_from(file_path: &str) -> Self {
        let mut data = Self::default();
        let path = format!("{file_path}{CRYSTAL_FILE}");
        match std::fs::read_to_string(&path) {
            Ok(content) => data.parse(&content),
            Err(e) => warn!("SoulCrystalData: cannot read {path}: {e}"),
        }
        info!(
            "SoulCrystalData: Loaded {} crystals, {} npc leveling entries.",
            data.crystals.len(),
            data.npc_info.len()
        );
        data
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self::default()
    }

    #[doc(hidden)]
    pub fn insert_crystal_for_test(&mut self, item_id: i32, level: i32, leveled_item_id: i32) {
        self.crystals.insert(
            item_id,
            SoulCrystal {
                level,
                leveled_item_id,
            },
        );
    }

    #[doc(hidden)]
    pub fn insert_npc_level_for_test(&mut self, npc_id: i32, level: i32, info: LevelingInfo) {
        self.npc_info.entry(npc_id).or_default().insert(level, info);
    }

    /// The crystal record for an item id, if it is a Soul Crystal.
    pub fn crystal(&self, item_id: i32) -> Option<&SoulCrystal> {
        self.crystals.get(&item_id)
    }

    /// The per-level leveling map for a monster, if it can raise crystals.
    pub fn npc_levels(&self, npc_id: i32) -> Option<&HashMap<i32, LevelingInfo>> {
        self.npc_info.get(&npc_id)
    }

    /// The leveling rule for a specific crystal level at this monster.
    pub fn leveling_info(&self, npc_id: i32, crystal_level: i32) -> Option<&LevelingInfo> {
        self.npc_info.get(&npc_id)?.get(&crystal_level)
    }

    /// All monsters that can make a crystal grow.
    pub fn leveling_npc_ids(&self) -> impl Iterator<Item = i32> + '_ {
        self.npc_info.keys().copied()
    }

    fn parse(&mut self, content: &str) {
        // Which section we are inside (`<item>` means different things in each).
        let mut in_npc_section = false;
        // The npc id of the `<item>` currently open in the npc section.
        let mut cur_npc: Option<i32> = None;
        for event in xml::events(content) {
            match event {
                Event::Start(e) | Event::Empty(e) => {
                    let attr = |key: &str| attr_str(&e, key);
                    let num = |key: &str| attr(key).and_then(|v| v.parse::<i32>().ok());
                    match e.name().as_ref() {
                        "npc" => in_npc_section = true,
                        "crystal" => in_npc_section = false,
                        "item" if !in_npc_section => {
                            if let (Some(item_id), Some(level), Some(leveled)) =
                                (num("itemId"), num("level"), num("leveledItemId"))
                            {
                                self.crystals.insert(
                                    item_id,
                                    SoulCrystal {
                                        level,
                                        leveled_item_id: leveled,
                                    },
                                );
                            }
                        }
                        "item" if in_npc_section => {
                            cur_npc = num("npcId");
                            if let Some(id) = cur_npc {
                                self.npc_info.entry(id).or_default();
                            }
                        }
                        "detail" => {
                            let Some(npc_id) = cur_npc else { continue };
                            let info = LevelingInfo {
                                absorb_type: attr("absorbType")
                                    .map(|s| AbsorbType::parse(&s))
                                    .unwrap_or_default(),
                                skill_needed: attr("skill").map(|s| s == "true").unwrap_or(false),
                                chance: num("chance").unwrap_or(5),
                                kill_chance_per_mille: num("killChancePerMille"),
                            };
                            let map = self.npc_info.entry(npc_id).or_default();
                            // `maxLevel="N"` means the levels from 0 to N, and
                            // `levelList="a,b,c"` only these levels.
                            if let Some(max_level) = num("maxLevel") {
                                for lvl in 0..=max_level {
                                    map.insert(lvl, info);
                                }
                            } else if let Some(list) = attr("levelList") {
                                for tok in list.split(',') {
                                    if let Ok(lvl) = tok.trim().parse::<i32>() {
                                        map.insert(lvl, info);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Event::End(e) if e.name().as_ref() == "item" && in_npc_section => {
                    cur_npc = None;
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_crystals_and_npc_sections() {
        let xml = r#"<?xml version="1.0"?>
        <list>
          <crystal>
            <item itemId="4629" level="0" leveledItemId="4630" />
            <item itemId="4630" level="1" leveledItemId="4631" />
          </crystal>
          <npc>
            <item npcId="20583">
              <detail chance="100" skill="true" maxLevel="1" />
            </item>
            <item npcId="29022">
              <detail chance="30" absorbType="FULL_PARTY" levelList="10,11,12" />
            </item>
          </npc>
        </list>"#;
        let mut data = SoulCrystalData::default();
        data.parse(xml);

        // Crystal chain.
        assert_eq!(data.crystal(4629).unwrap().level, 0);
        assert_eq!(data.crystal(4629).unwrap().leveled_item_id, 4630);
        assert_eq!(data.crystal(4630).unwrap().level, 1);
        assert!(data.crystal(9999).is_none());

        // `maxLevel="1"` means the levels 0 and 1. The skill is needed, and only the last
        // hit counts, which is the default.
        let l0 = data.leveling_info(20583, 0).unwrap();
        assert!(l0.skill_needed);
        assert_eq!(l0.chance, 100);
        assert_eq!(l0.absorb_type, AbsorbType::LastHit);
        assert!(data.leveling_info(20583, 1).is_some());
        assert!(data.leveling_info(20583, 2).is_none());

        // `levelList` + explicit absorbType, and `skill` defaults to false.
        let z = data.leveling_info(29022, 11).unwrap();
        assert!(!z.skill_needed);
        assert_eq!(z.absorb_type, AbsorbType::FullParty);
        assert!(data.leveling_info(29022, 10).is_some());
        assert!(data.leveling_info(29022, 13).is_none());
    }

    #[test]
    fn loads_the_real_dist_file() {
        let root = crate::data::DIST_GAME;
        let data = SoulCrystalData::load_from(root);
        // The red, green and blue crystals of stage 0, and one monster that makes them
        // grow.
        assert_eq!(data.crystal(4629).unwrap().level, 0); // Red 0
        assert_eq!(data.crystal(4640).unwrap().level, 0); // Green 0
        assert_eq!(data.crystal(4651).unwrap().level, 0); // Blue 0
        assert!(
            data.leveling_npc_ids().count() > 100,
            "the dist registers 100+ leveling mobs"
        );
    }
}
