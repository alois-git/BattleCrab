//! Port of the loader half of CT_0 Interlude's `data/AugmentationData` — the
//! two tables under `data/stats/augmentation/`:
//!
//! * `retailchances.xml` — `<weapon type><stone id><variation id><category
//!   probability><augment id chance/>`: the per-life-stone option odds CT_0
//!   rolls from when `RetailLikeAugmentation = True` (its shipped default);
//! * `augmentation_skillmap.xml` — `<augmentation id><skillId/><skillLevel/>
//!   <type/>`: the augment-id → skill map the non-retail roll uses, bucketed
//!   by life-stone level (`(id - 14561) / 178`) and colour.
//!
//! Java reads only one of the two, chosen by `RetailLikeAugmentation`; both
//! are parsed here so either branch has its table. The roll itself
//! (`generateRandomAugmentation`) is Interlude's algorithmic one and differs
//! from the Classic `Variations.xml` engine the port runs
//! ([`super::variation_data`], which finds no `Variations.xml` on CT_0).
//! Switching refining onto these tables is recorded in `docs/PURE_INTERLUDE.md`.

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};
use quick_xml::events::Event;
use std::collections::HashMap;
use tracing::info;

pub const RETAIL_CHANCES_FILE: &str = "data/stats/augmentation/retailchances.xml";
pub const SKILL_MAP_FILE: &str = "data/stats/augmentation/augmentation_skillmap.xml";

/// Java `AugmentationData.BLUE_START` / `SKILLS_BLOCKSIZE`.
pub const BLUE_START: i32 = 14561;
pub const SKILLS_BLOCKSIZE: i32 = 178;

/// Java `AugmentationChance` — one `<augment>` with its enclosing context.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AugmentationChance {
    pub weapon_type: String,
    pub stone_id: i32,
    pub variation_id: i32,
    pub category_chance: i32,
    pub augment_id: i32,
    pub augment_chance: f32,
}

/// One `augmentation_skillmap.xml` row Java keeps (`skillId` and `skillLevel`
/// both non-zero).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AugmentationSkill {
    pub augmentation_id: i32,
    pub skill_id: i32,
    pub skill_level: i32,
    /// `blue`, `purple`, or anything else (Java files it as red).
    pub colour: String,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AugmentationData {
    /// `_augmentationChances`, document order.
    pub chances: Vec<AugmentationChance>,
    /// `_allSkills`, keyed by augmentation id.
    pub skills: HashMap<i32, AugmentationSkill>,
    /// Rows Java skips as "negative effect skill(s)" (no skill id or level).
    pub skipped_skill_rows: usize,
}

impl AugmentationData {
    pub fn load_from(file_path: &str) -> Self {
        let mut data = Self::default();
        let read = |f: &str| std::fs::read_to_string(format!("{file_path}{f}")).unwrap_or_default();

        let (mut weapon, mut stone, mut variation, mut category) = (String::new(), 0, 0, 0);
        for event in xml::events(&read(RETAIL_CHANCES_FILE)) {
            let e = match event {
                Event::Start(e) | Event::Empty(e) => e,
                _ => continue,
            };
            match e.name().as_ref() {
                "weapon" => weapon = attr_str(&e, "type").unwrap_or_default(),
                "stone" => stone = attr_i32(&e, "id").unwrap_or(0),
                "variation" => variation = attr_i32(&e, "id").unwrap_or(0),
                "category" => category = attr_i32(&e, "probability").unwrap_or(0),
                "augment" => data.chances.push(AugmentationChance {
                    weapon_type: weapon.clone(),
                    stone_id: stone,
                    variation_id: variation,
                    category_chance: category,
                    augment_id: attr_i32(&e, "id").unwrap_or(0),
                    augment_chance: attr_str(&e, "chance")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0.0),
                }),
                _ => {}
            }
        }

        let mut cur: Option<AugmentationSkill> = None;
        for event in xml::events(&read(SKILL_MAP_FILE)) {
            match event {
                Event::Start(e) if e.name().as_ref() == "augmentation" => {
                    cur = Some(AugmentationSkill {
                        augmentation_id: attr_i32(&e, "id").unwrap_or(0),
                        skill_id: 0,
                        skill_level: 0,
                        colour: "blue".to_string(),
                    });
                }
                Event::Empty(e) | Event::Start(e) => {
                    let Some(c) = cur.as_mut() else { continue };
                    match e.name().as_ref() {
                        "skillId" => c.skill_id = attr_i32(&e, "val").unwrap_or(0),
                        "skillLevel" => c.skill_level = attr_i32(&e, "val").unwrap_or(0),
                        "type" => c.colour = attr_str(&e, "val").unwrap_or_default(),
                        _ => {}
                    }
                }
                Event::End(e) if e.name().as_ref() == "augmentation" => {
                    if let Some(c) = cur.take() {
                        if c.skill_id == 0 || c.skill_level == 0 {
                            data.skipped_skill_rows += 1;
                        } else {
                            data.skills.insert(c.augmentation_id, c);
                        }
                    }
                }
                _ => {}
            }
        }

        info!(
            "AugmentationData: Loaded {} augmentations, {} augment skills.",
            data.chances.len(),
            data.skills.len()
        );
        data
    }

    pub fn empty() -> Self {
        Self::default()
    }

    /// Java's `(augmentationId - BLUE_START) / SKILLS_BLOCKSIZE` — the life
    /// stone level a skill-map row is bucketed under.
    pub fn life_stone_level(augmentation_id: i32) -> i32 {
        (augmentation_id - BLUE_START) / SKILLS_BLOCKSIZE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ct0_augmentation_tables_load() {
        let d = AugmentationData::load_from(crate::data::DIST_GAME);
        // Counted off CT_0's files (comments stripped): 22640 `<augment>`
        // rows, 1780 skill-map rows all carrying a skill id and level.
        assert_eq!(d.chances.len(), EXPECTED_CHANCES);
        assert_eq!(d.skills.len(), EXPECTED_SKILLS);

        let first = &d.chances[0];
        assert_eq!(
            (
                first.weapon_type.as_str(),
                first.stone_id,
                first.variation_id
            ),
            ("warrior", 8723, 1)
        );
        assert_eq!((first.category_chance, first.augment_id), (100, 1));
        assert!((first.augment_chance - 1.1).abs() < 1e-6);

        // Skill-map row 14561 → Mystery Skill 3203 lv1, blue, stone level 0.
        let head = &d.skills[&14561];
        assert_eq!((head.skill_id, head.skill_level), (3203, 1));
        assert_eq!(head.colour, "blue");
        assert_eq!(AugmentationData::life_stone_level(14561), 0);
    }

    const EXPECTED_CHANCES: usize = 22640;
    const EXPECTED_SKILLS: usize = 1780;
}
