//! Ports of CT_0 Interlude's two skill-enchant loaders:
//!
//! * `data/xml/EnchantSkillGroupsData` — `data/EnchantSkillGroups.xml`, the
//!   per-group cost/chance ladder (`<group id><enchant level adena exp sp
//!   chance76..chance80/>`). Skills join a group through their
//!   `enchantGroup1`/`enchantGroup2` attributes (one per route).
//! * `data/xml/EnchantSkillTreeData` — `data/EnchantSkillTreeData.xml`, one
//!   `<skill id level baseLevel minSkillLevel sp exp rate76..rate80>` row per
//!   enchant step, which is what CT_0's `RequestExEnchantSkill*` handlers and
//!   `Folk.showEnchantSkillList` actually read.
//!
//! Interlude enchanting costs **SP and XP** and its success chance depends on
//! the character's level (76..80); Classic's `EnchantSkillGroups.xml` (the
//! book-and-SP table [`super::enchant_skill_groups`] parses) has a different
//! shape and is absent from CT_0, so that loader now finds nothing. The live
//! enchant flow (`game_loop/skills/enchant.rs`) still speaks Classic's packets
//! and table; switching it onto this data belongs with the Interlude
//! `RequestExEnchantSkill` packets and is recorded in `docs/PURE_INTERLUDE.md`.

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};
use quick_xml::events::Event;
use std::collections::BTreeMap;
use tracing::info;

pub const ENCHANT_SKILL_GROUPS_FILE: &str = "data/EnchantSkillGroups.xml";
pub const ENCHANT_SKILL_TREE_FILE: &str = "data/EnchantSkillTreeData.xml";

/// Java `EnchantSkillGroup.EnchantSkillHolder`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EnchantSkillGroupStep {
    pub level: i32,
    pub adena: i32,
    pub exp: i32,
    pub sp: i32,
    /// `chance76`..`chance80` (absent → 0).
    pub rate: [u8; 5],
}

/// Java `EnchantSkillLearn` — one enchant step of one skill.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EnchantSkillLearn {
    pub id: i32,
    /// The enchanted level this row teaches (`101..` route 1, `141..` route 2).
    pub level: i32,
    pub name: String,
    pub base_level: i32,
    /// The level the character must currently know (`minSkillLevel`): the base
    /// skill's max level for the route's first step, the previous step after.
    pub min_skill_level: i32,
    pub sp: i32,
    pub exp: i32,
    /// `rate76`..`rate80`.
    pub rate: [u8; 5],
}

impl EnchantSkillLearn {
    /// Java `EnchantSkillLearn.getRate(player)`: levels 76–79 read their own
    /// column, anything else (80 and above, and — unreachable, the list is
    /// empty below 76 — lower levels) reads `rate80`.
    pub fn rate_for(&self, player_level: i32) -> u8 {
        match player_level {
            76..=79 => self.rate[(player_level - 76) as usize],
            _ => self.rate[4],
        }
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnchantSkillTreeData {
    /// `_enchantSkillGroups`: group id → its steps in document order.
    pub groups: BTreeMap<i32, Vec<EnchantSkillGroupStep>>,
    /// `_enchantSkillTrees` (the `EnchantSkillTreeData` list), document order.
    pub tree: Vec<EnchantSkillLearn>,
}

fn rates(e: &quick_xml::events::BytesStart, prefix: &str) -> [u8; 5] {
    let mut out = [0u8; 5];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = attr_i32(e, &format!("{prefix}{}", 76 + i)).unwrap_or(0) as u8;
    }
    out
}

impl EnchantSkillTreeData {
    pub fn load_from(file_path: &str) -> Self {
        let mut data = Self::default();
        let read = |f: &str| std::fs::read_to_string(format!("{file_path}{f}")).unwrap_or_default();

        let mut group: Option<i32> = None;
        for event in xml::events(&read(ENCHANT_SKILL_GROUPS_FILE)) {
            match event {
                Event::Start(e) if e.name().as_ref() == "group" => {
                    group = attr_i32(&e, "id");
                    if let Some(id) = group {
                        data.groups.entry(id).or_default();
                    }
                }
                Event::End(e) if e.name().as_ref() == "group" => group = None,
                Event::Empty(e) | Event::Start(e) if e.name().as_ref() == "enchant" => {
                    if let Some(id) = group {
                        data.groups
                            .entry(id)
                            .or_default()
                            .push(EnchantSkillGroupStep {
                                level: attr_i32(&e, "level").unwrap_or(0),
                                adena: attr_i32(&e, "adena").unwrap_or(0),
                                exp: attr_i32(&e, "exp").unwrap_or(0),
                                sp: attr_i32(&e, "sp").unwrap_or(0),
                                rate: rates(&e, "chance"),
                            });
                    }
                }
                _ => {}
            }
        }

        for event in xml::events(&read(ENCHANT_SKILL_TREE_FILE)) {
            if let Event::Empty(e) | Event::Start(e) = event
                && e.name().as_ref() == "skill"
            {
                data.tree.push(EnchantSkillLearn {
                    id: attr_i32(&e, "id").unwrap_or(0),
                    level: attr_i32(&e, "level").unwrap_or(0),
                    name: attr_str(&e, "name").unwrap_or_default(),
                    base_level: attr_i32(&e, "baseLevel").unwrap_or(0),
                    min_skill_level: attr_i32(&e, "minSkillLevel").unwrap_or(0),
                    sp: attr_i32(&e, "sp").unwrap_or(0),
                    exp: attr_i32(&e, "exp").unwrap_or(0),
                    rate: rates(&e, "rate"),
                });
            }
        }

        info!(
            "EnchantSkillGroupsData: Loaded {} groups and {} routes.",
            data.groups.len(),
            data.groups.values().map(Vec::len).sum::<usize>()
        );
        info!(
            "EnchantSkillTreeData: Loaded {} enchant skills.",
            data.tree.len()
        );
        data
    }

    pub fn empty() -> Self {
        Self::default()
    }

    /// Java `EnchantSkillTreeData.getAvailableEnchantSkills(player)`: below
    /// level 76 nothing; otherwise every row whose `minSkillLevel` is the level
    /// the character holds of that skill. `known_level(id)` answers the
    /// effective level Java compares (`subLevel > 0 ? subLevel : level`).
    pub fn available(
        &self,
        player_level: i32,
        known_level: impl Fn(i32) -> Option<i32>,
    ) -> Vec<&EnchantSkillLearn> {
        if player_level < 76 {
            return Vec::new();
        }
        self.tree
            .iter()
            .filter(|l| known_level(l.id) == Some(l.min_skill_level))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CT_0 ships 2 groups of 30 steps each (60 `<enchant>` rows — Java logs
    /// "2 groups and 60 routes") and 14551 `EnchantSkillTreeData` rows.
    #[test]
    fn ct0_enchant_skill_tables_load() {
        let d = EnchantSkillTreeData::load_from(crate::data::DIST_GAME);
        assert_eq!(d.groups.len(), 2);
        assert_eq!(d.groups.values().map(Vec::len).sum::<usize>(), 60);
        assert_eq!(d.tree.len(), 14551);

        // Group 1, step 1: 3 060 000 exp / 306 000 sp, 82..97 %.
        let g1 = &d.groups[&1][0];
        assert_eq!((g1.level, g1.exp, g1.sp), (1, 3_060_000, 306_000));
        assert_eq!(g1.rate, [82, 92, 97, 97, 97]);

        // Triple Slash +1 (skill 1, level 101) needs base level 37.
        let ts = d.tree.iter().find(|l| l.id == 1 && l.level == 101).unwrap();
        assert_eq!((ts.base_level, ts.min_skill_level), (37, 37));
        assert_eq!(ts.rate_for(76), 82);
        assert_eq!(ts.rate_for(80), 97);
        assert_eq!(ts.rate_for(85), 97, "80+ reads rate80");

        // Offered only from 76, and only as the next step of the held level.
        assert!(d.available(75, |_| Some(37)).is_empty());
        let next = d.available(76, |id| (id == 1).then_some(37));
        assert!(next.iter().any(|l| l.id == 1 && l.level == 101));
        assert!(
            next.iter().any(|l| l.id == 1 && l.level == 141),
            "route 2 too"
        );
        assert!(next.iter().all(|l| l.id == 1));
    }
}
