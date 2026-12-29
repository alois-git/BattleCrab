//! The skills that a clan can learn (`data/stats/players/skillTrees/pledgeSkillTree.xml`),
//! with their price and the rank a member needs to have them. It also has the skills that a
//! castle or clan hall gives. There is no file for the skills of clan units, so that tree
//! stays empty.

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};
use std::collections::HashMap;

use quick_xml::events::Event;
use tracing::info;

pub const PLEDGE_SKILL_TREE_FILE: &str = "data/stats/players/skillTrees/pledgeSkillTree.xml";
pub const SUB_PLEDGE_SKILL_TREE_FILE: &str = "data/stats/players/skillTrees/subPledgeSkillTree.xml";

/// One level of one clan skill.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PledgeSkillLearn {
    pub skill_id: i32,
    pub skill_level: i32,
    /// The clan level needed to learn it.
    pub get_level: i32,
    /// The rank a member needs to get the skill, as a number (see `social_class_ordinal`).
    /// With `None` every member gets it.
    pub social_class: Option<u8>,
    /// The clan reputation that the skill costs (`levelUpSp`).
    pub level_up_sp: i64,
    /// The items that the skill costs if `LifeCrystalNeeded` is on.
    pub required_items: Vec<(i32, i64)>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct PledgeSkillTreeData {
    pledge: Vec<PledgeSkillLearn>,
    sub_pledge: Vec<PledgeSkillLearn>,
}

impl PledgeSkillTreeData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let pledge = parse(
            &format!("{file_path}{PLEDGE_SKILL_TREE_FILE}"),
            "pledgeSkillTree",
        );
        let sub_pledge = parse(
            &format!("{file_path}{SUB_PLEDGE_SKILL_TREE_FILE}"),
            "subPledgeSkillTree",
        );
        info!(
            "PledgeSkillTreeData: Loaded {} pledge + {} sub-pledge skill levels.",
            pledge.len(),
            sub_pledge.len()
        );
        Self { pledge, sub_pledge }
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self {
            pledge: Vec::new(),
            sub_pledge: Vec::new(),
        }
    }

    #[doc(hidden)]
    pub fn insert_for_test(&mut self, learn: PledgeSkillLearn, squad: bool) {
        if squad {
            self.sub_pledge.push(learn);
        } else {
            self.pledge.push(learn);
        }
    }

    /// The highest level of each skill that the clan can have at its level, without those
    /// it already has. `current` holds the clan's skills and their levels. The skills of
    /// castles and clan halls are left out.
    pub fn max_pledge_skills(
        &self,
        clan_level: i32,
        current: &HashMap<i32, i32>,
        include_squad: bool,
    ) -> Vec<(i32, i32)> {
        let mut result: HashMap<i32, i32> = HashMap::new();
        let squad: &[PledgeSkillLearn] = if include_squad { &self.sub_pledge } else { &[] };
        for learn in self.pledge.iter().chain(squad.iter()) {
            if clan_level < learn.get_level
                || current.get(&learn.skill_id).copied().unwrap_or(0) >= learn.skill_level
            {
                continue;
            }
            result
                .entry(learn.skill_id)
                .and_modify(|lvl| *lvl = (*lvl).max(learn.skill_level))
                .or_insert(learn.skill_level);
        }
        result.into_iter().collect()
    }

    /// The next level of each skill that the clan can learn at its level. The skills of
    /// castles and clan halls are left out.
    pub fn available_pledge_skills(
        &self,
        clan_level: i32,
        current: &HashMap<i32, i32>,
    ) -> Vec<PledgeSkillLearn> {
        self.pledge
            .iter()
            .filter(|l| clan_level >= l.get_level)
            .filter(|l| current.get(&l.skill_id).copied().unwrap_or(0) + 1 == l.skill_level)
            .cloned()
            .collect()
    }

    /// One level of a clan skill, for its price and conditions.
    pub fn pledge_skill(&self, skill_id: i32, skill_level: i32) -> Option<&PledgeSkillLearn> {
        self.pledge
            .iter()
            .find(|l| l.skill_id == skill_id && l.skill_level == skill_level)
    }

    /// The rank a member needs to get this clan skill: `pledgeClass + 1` must be at least
    /// this number. `None` means that every member gets it, which is also the answer for an
    /// unknown skill.
    pub fn social_class_of(&self, skill_id: i32, skill_level: i32) -> Option<u8> {
        self.pledge
            .iter()
            .chain(self.sub_pledge.iter())
            .find(|l| l.skill_id == skill_id && l.skill_level == skill_level)
            .and_then(|l| l.social_class)
    }
}

/// The ranks in a clan, from the lowest to the highest.
fn social_class_ordinal(name: &str) -> Option<u8> {
    Some(match name.trim() {
        "VAGABOND" => 0,
        "VASSAL" => 1,
        "APPRENTICE" => 2,
        "HEIR" => 3,
        "KNIGHT" => 4,
        "ELDER" => 5,
        "BARON" => 6,
        "VISCOUNT" => 7,
        "COUNT" => 8,
        "MARQUIS" => 9,
        "DUKE" => 10,
        "GRAND_DUKE" => 11,
        "DISTINGUISHED_KING" => 12,
        "EMPEROR" => 13,
        _ => return None,
    })
}

fn new_learn(e: &quick_xml::events::BytesStart) -> PledgeSkillLearn {
    PledgeSkillLearn {
        skill_id: attr_i32(e, "skillId").unwrap_or(-1),
        skill_level: attr_i32(e, "skillLevel").unwrap_or(0),
        get_level: attr_i32(e, "getLevel").unwrap_or(99),
        social_class: None,
        level_up_sp: attr_str(e, "levelUpSp")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0),
        required_items: Vec::new(),
    }
}

/// Parse one pledge/sub-pledge tree file, keeping only `<skillTree>` blocks
/// whose `type` matches `tree_type`. `<socialClass>` is a child element, so a
/// skill spanning a Start…End pair is buffered in `cur` until its `</skill>`.
fn parse(path: &str, tree_type: &str) -> Vec<PledgeSkillLearn> {
    let Ok(content) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut in_tree = false;
    let mut cur: Option<PledgeSkillLearn> = None;
    let mut in_social = false;
    for event in xml::events(&content) {
        match event {
            Event::Start(e) => match e.name().as_ref() {
                "skillTree" => in_tree = attr_str(&e, "type").as_deref() == Some(tree_type),
                "skill" if in_tree => cur = Some(new_learn(&e)),
                "socialClass" if cur.is_some() => in_social = true,
                _ => {}
            },
            Event::Empty(e) if cur.is_some() && e.name().as_ref() == "item" => {
                if let (Some(c), Some(id)) = (cur.as_mut(), attr_i32(&e, "id")) {
                    let count = attr_str(&e, "count")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(1);
                    c.required_items.push((id, count));
                }
            }
            Event::Empty(e) if in_tree && e.name().as_ref() == "skill" => {
                let learn = new_learn(&e);
                if learn.skill_id > 0 {
                    out.push(learn);
                }
            }
            Event::Text(t) if in_social => {
                if let Some(c) = cur.as_mut() {
                    c.social_class = social_class_ordinal(&t.into_inner());
                }
            }
            Event::End(e) => match e.name().as_ref() {
                "socialClass" => in_social = false,
                "skill" => {
                    if let Some(c) = cur.take()
                        && c.skill_id > 0
                    {
                        out.push(c);
                    }
                }
                "skillTree" => in_tree = false,
                _ => {}
            },
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dist_root() -> &'static str {
        crate::data::DIST_GAME
    }

    #[test]
    fn loads_real_pledge_tree() {
        let t = PledgeSkillTreeData::load_from(dist_root());
        // Clan Vitality (370) needs rank 3 (HEIR), and a clan can learn all three levels at
        // clan level 5.
        assert_eq!(
            t.social_class_of(370, 1),
            Some(3),
            "Clan Vitality lv1 is HEIR-gated"
        );
        // A level-5 clan qualifies for it, at its highest level (3).
        let none: HashMap<i32, i32> = HashMap::new();
        let l5 = t.max_pledge_skills(5, &none, false);
        assert!(
            l5.contains(&(370, 3)),
            "level-5 clan qualifies for Clan Vitality 3"
        );
        // Clan skills start at clan level 5.
        assert!(t.max_pledge_skills(4, &none, false).is_empty());
        // There are no skills for clan units, so nothing is added.
        assert_eq!(
            t.max_pledge_skills(8, &none, true).len(),
            t.max_pledge_skills(8, &none, false).len(),
        );
    }

    #[test]
    fn keeps_highest_level_and_respects_current() {
        let t = PledgeSkillTreeData::load_from(dist_root());
        let none: HashMap<i32, i32> = HashMap::new();
        // A clan can learn all three levels of Clan Vitality at clan level 5, so it gets
        // only the highest one.
        let all = t.max_pledge_skills(11, &none, false);
        let clan_body: Vec<_> = all.iter().filter(|&&(id, _)| id == 370).collect();
        assert_eq!(clan_body.len(), 1, "one entry per skill id");
        let max_lvl = clan_body[0].1;
        // A clan that already has it at max level gets no new entry for it.
        let mut current = HashMap::new();
        current.insert(370, max_lvl);
        let refreshed = t.max_pledge_skills(11, &current, false);
        assert!(
            !refreshed.iter().any(|&(id, _)| id == 370),
            "already-max skill is skipped"
        );
    }
}
