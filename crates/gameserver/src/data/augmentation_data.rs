//! Weapon augmentation (`data/stats/augmentation/`). An augmentation id contains two
//! options.
//!
//! - `retailchances.xml`: the chance of every option by weapon type, life stone and
//!   variation. Used when `RetailLikeAugmentation` is on, which is the default.
//! - `augmentation_skillmap.xml`: which option is which skill, grouped by the life stone's
//!   level and colour. Used by the other way of rolling.
//!
//! [`AugmentationData::generate_random_augmentation`] makes the roll. The packets are in
//! `game_loop::items::augment`.

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};
use quick_xml::events::Event;
use std::collections::HashMap;
use tracing::info;

pub const RETAIL_CHANCES_FILE: &str = "data/stats/augmentation/retailchances.xml";
pub const SKILL_MAP_FILE: &str = "data/stats/augmentation/augmentation_skillmap.xml";

/// The first option id of the skills, and the number of ids per life stone level.
pub const BLUE_START: i32 = 14561;
pub const SKILLS_BLOCKSIZE: i32 = 178;

/// The number of option ids per block and part of a block of stats.
const STAT_BLOCKSIZE: i32 = 3640;
const STAT_SUBBLOCKSIZE: i32 = 91;

/// The option ids of the base stats: STR, CON, INT and MEN.
const BASESTAT_STR: i32 = 16341;
const BASESTAT_MEN: i32 = 16344;

/// The levels of a life stone, 0 to 9.
const LIFE_STONE_LEVELS: usize = 10;

/// A random number from `min` to `max`, both included.
fn rnd_between(rnd: &mut impl FnMut(i32) -> i32, min: i32, max: i32) -> i32 {
    min + rnd(max - min + 1)
}

/// The augmentation-relevant `PlayerConfig` keys
/// (`config::character::CharacterConfig` carries them).
#[derive(Debug, Clone, Copy)]
pub struct AugmentationRules {
    pub retail_like: bool,
    pub retail_grade_chance: [[i32; 4]; 4],
    pub skill_chance: [i32; 4],
    pub glow_chance: [i32; 4],
    pub base_stat_chance: i32,
}

/// One option with its chance, and the weapon type and life stone it belongs to.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AugmentationChance {
    pub weapon_type: String,
    pub stone_id: i32,
    pub variation_id: i32,
    pub category_chance: i32,
    pub augment_id: i32,
    pub augment_chance: f32,
}

/// An option that is a skill.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AugmentationSkill {
    pub augmentation_id: i32,
    pub skill_id: i32,
    pub skill_level: i32,
    /// `blue` or `purple`. Anything else counts as red.
    pub colour: String,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AugmentationData {
    /// In the order of the file.
    pub chances: Vec<AugmentationChance>,
    /// By augmentation id.
    pub skills: HashMap<i32, AugmentationSkill>,
    /// The skill options of each life stone level, as `[blue, purple, red]`.
    pub skill_buckets: Vec<[Vec<i32>; 3]>,
    /// Rows without a skill id or level.
    pub skipped_skill_rows: usize,
}

impl AugmentationData {
    pub fn load_from(file_path: &str) -> Self {
        let mut data = Self {
            skill_buckets: vec![Default::default(); LIFE_STONE_LEVELS],
            ..Self::default()
        };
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
                            let colour = match c.colour.to_ascii_lowercase().as_str() {
                                "blue" => 0,
                                "purple" => 1,
                                _ => 2,
                            };
                            if let Some(bucket) =
                                usize::try_from(Self::life_stone_level(c.augmentation_id))
                                    .ok()
                                    .and_then(|level| data.skill_buckets.get_mut(level))
                            {
                                bucket[colour].push(c.augmentation_id);
                            }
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
        Self {
            skill_buckets: vec![Default::default(); LIFE_STONE_LEVELS],
            ..Self::default()
        }
    }

    /// Rolls an augmentation for a weapon refined with the life stone `life_stone_id`.
    /// `grade` is 0 to 3, where 3 is the best, and `level` is 0 to 9.
    ///
    /// The result is `(stat34 << 16) + stat12`. `rnd(bound)` returns a number from 0 to
    /// `bound - 1`.
    pub fn generate_random_augmentation(
        &self,
        rules: &AugmentationRules,
        level: i32,
        grade: i32,
        life_stone_id: i32,
        is_magic_weapon: bool,
        rnd: &mut impl FnMut(i32) -> i32,
    ) -> i32 {
        if rules.retail_like {
            return self.generate_retail(rules, grade, life_stone_id, is_magic_weapon, rnd);
        }
        self.generate_algorithmic(rules, level, grade, rnd)
    }

    /// The roll with `RetailLikeAugmentation`. The first option comes from the table for
    /// variation 1. The second comes from variation 2, in a colour that the grade of the
    /// stone makes more or less likely.
    fn generate_retail(
        &self,
        rules: &AugmentationRules,
        grade: i32,
        life_stone_id: i32,
        is_magic_weapon: bool,
        rnd: &mut impl FnMut(i32) -> i32,
    ) -> i32 {
        let weapon_type = if is_magic_weapon { "mage" } else { "warrior" };
        let (chances12, chances34): (Vec<&AugmentationChance>, Vec<&AugmentationChance>) = self
            .chances
            .iter()
            .filter(|ac| ac.weapon_type == weapon_type && ac.stone_id == life_stone_id)
            .partition(|ac| ac.variation_id == 1);

        let stat12 = Self::pick_retail(&chances12, rnd);

        // Other grades use the chances of grade 0.
        let grade_chance = usize::try_from(grade)
            .ok()
            .and_then(|g| rules.retail_grade_chance.get(g))
            .unwrap_or(&rules.retail_grade_chance[0]);
        let c = rnd(100);
        let category = if c < grade_chance[0] {
            55
        } else if c < grade_chance[0] + grade_chance[1] {
            35
        } else if c < grade_chance[0] + grade_chance[1] + grade_chance[2] {
            7
        } else {
            3
        };
        let chances34: Vec<&AugmentationChance> = chances34
            .into_iter()
            .filter(|ac| ac.category_chance == category)
            .collect();
        let stat34 = Self::pick_retail(&chances34, rnd);

        (stat34 << 16) + stat12
    }

    /// Picks an option by its chance. It rolls 0 to 9999, then goes down from 10000 by
    /// `chance * 100` for each row until it is no longer above the roll. The last row
    /// reached wins. Returns 0 for an empty table.
    fn pick_retail(chances: &[&AugmentationChance], rnd: &mut impl FnMut(i32) -> i32) -> i32 {
        let r = rnd(10000) as f32;
        let mut s: f32 = 10000.0;
        let mut picked = 0;
        for ac in chances {
            if s > r {
                s -= ac.augment_chance * 100.0;
                picked = ac.augment_id;
            }
        }
        picked
    }

    /// The roll without `retailchances.xml`: first whether there is a skill, a glow or a
    /// base stat, then a colour, then the stat ids.
    fn generate_algorithmic(
        &self,
        rules: &AugmentationRules,
        level: i32,
        grade: i32,
        rnd: &mut impl FnMut(i32) -> i32,
    ) -> i32 {
        // The life stone level picks the stat sub-block and skill level; the
        // tables stop at 9.
        let life_stone_level = level.min(9);

        let (mut generate_skill, mut generate_glow) = (false, false);
        if let Some(g) = usize::try_from(grade).ok().filter(|&g| g < 4) {
            generate_skill = rnd_between(rnd, 1, 100) <= rules.skill_chance[g];
            generate_glow = rnd_between(rnd, 1, 100) <= rules.glow_chance[g];
        }

        let mut stat34 = 0;
        if !generate_skill && rnd_between(rnd, 1, 100) <= rules.base_stat_chance {
            stat34 = rnd_between(rnd, BASESTAT_STR, BASESTAT_MEN);
        }

        // Colour 0 yellow, 1 blue, 2 purple, 3 red. Yellow never comes with a
        // skill or a base stat; a base stat is always red.
        let roll = rnd_between(rnd, 0, 100);
        let result_color = if stat34 == 0 && !generate_skill {
            if roll <= 15 * grade + 40 { 1 } else { 0 }
        } else if roll <= 10 * grade + 5 || stat34 != 0 {
            3
        } else if roll <= 10 * grade + 10 {
            1
        } else {
            2
        };

        if generate_skill
            && let Some(bucket) = usize::try_from(result_color - 1)
                .ok()
                .and_then(|colour| {
                    self.skill_buckets
                        .get(life_stone_level as usize)
                        .and_then(|b| b.get(colour))
                })
            // Without a skill for this level and colour, the second option becomes a stat.
            && !bucket.is_empty()
        {
            stat34 = bucket[rnd_between(rnd, 0, bucket.len() as i32 - 1) as usize];
        }

        let offset = if stat34 == 0 {
            let temp = rnd_between(rnd, 2, 3);
            let color_offset = result_color * (10 * STAT_SUBBLOCKSIZE) + temp * STAT_BLOCKSIZE + 1;
            let offset = life_stone_level * STAT_SUBBLOCKSIZE + color_offset;
            stat34 = rnd_between(rnd, offset, offset + STAT_SUBBLOCKSIZE - 1);
            if generate_glow && grade >= 2 {
                life_stone_level * STAT_SUBBLOCKSIZE
                    + (temp - 2) * STAT_BLOCKSIZE
                    + grade * (10 * STAT_SUBBLOCKSIZE)
                    + 1
            } else {
                life_stone_level * STAT_SUBBLOCKSIZE
                    + (temp - 2) * STAT_BLOCKSIZE
                    + rnd_between(rnd, 0, 1) * (10 * STAT_SUBBLOCKSIZE)
                    + 1
            }
        } else if !generate_glow {
            life_stone_level * STAT_SUBBLOCKSIZE + rnd_between(rnd, 0, 1) * STAT_BLOCKSIZE + 1
        } else {
            life_stone_level * STAT_SUBBLOCKSIZE
                + rnd_between(rnd, 0, 1) * STAT_BLOCKSIZE
                + ((grade + result_color) / 2) * (10 * STAT_SUBBLOCKSIZE)
                + 1
        };

        let stat12 = rnd_between(rnd, offset, offset + STAT_SUBBLOCKSIZE - 1);
        (stat34 << 16) + stat12
    }

    /// The life stone level that a skill option belongs to.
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

        // Row 14561: Mystery Skill (3203) at level 1, blue, for stones of level 0.
        let head = &d.skills[&14561];
        assert_eq!((head.skill_id, head.skill_level), (3203, 1));
        assert_eq!(head.colour, "blue");
        assert_eq!(AugmentationData::life_stone_level(14561), 0);
    }

    /// The values from `Player.ini`.
    fn rules(retail_like: bool) -> AugmentationRules {
        AugmentationRules {
            retail_like,
            retail_grade_chance: [[55, 35, 7, 3]; 4],
            skill_chance: [15, 30, 45, 60],
            glow_chance: [0, 40, 70, 100],
            base_stat_chance: 1,
        }
    }

    /// Returns the numbers in `draws`, one after the other, instead of random ones. Each
    /// must be below its bound.
    fn forced(draws: &[i32]) -> impl FnMut(i32) -> i32 + '_ {
        let mut it = draws.iter();
        move |bound| {
            let v = *it.next().expect("more draws than forced");
            assert!(v < bound, "draw {v} out of [0, {bound})");
            v
        }
    }

    #[test]
    fn retail_roll_walks_the_stone_tables_for_the_weapon_type() {
        let d = AugmentationData::load_from(crate::data::DIST_GAME);
        // r = 9999 stops on the first row of each table; c = 0 is the 55%
        // (yellow) category. Warrior stone 8723: rows 1 and 7281.
        let id = d.generate_random_augmentation(
            &rules(true),
            0,
            0,
            8723,
            false,
            &mut forced(&[9999, 0, 9999]),
        );
        assert_eq!(id, (7281 << 16) + 1);
    }

    #[test]
    fn retail_roll_picks_the_category_from_the_grade_colour_split() {
        let d = AugmentationData::load_from(crate::data::DIST_GAME);
        // c = 60 is past the 55% yellow share: the 35% category, led by 8191.
        let id = d.generate_random_augmentation(
            &rules(true),
            0,
            0,
            8723,
            false,
            &mut forced(&[9999, 60, 9999]),
        );
        assert_eq!(id >> 16, 8191);
    }

    #[test]
    fn retail_roll_for_an_unknown_stone_is_zero() {
        let d = AugmentationData::load_from(crate::data::DIST_GAME);
        let id =
            d.generate_random_augmentation(&rules(true), 0, 0, 57, false, &mut forced(&[0, 0, 0]));
        assert_eq!(id, 0);
    }

    #[test]
    fn algorithmic_roll_without_skill_or_base_stat_gives_a_blue_stat_pair() {
        let d = AugmentationData::load_from(crate::data::DIST_GAME);
        // No skill, no glow and no base stat, because 100 is above every chance. The colour
        // roll 0 gives blue, whose stats start at 8191.
        let id = d.generate_random_augmentation(
            &rules(false),
            0,
            0,
            8723,
            false,
            &mut forced(&[99, 99, 99, 0, 0, 0, 0, 0]),
        );
        assert_eq!(id, (8191 << 16) + 1);
    }

    #[test]
    fn algorithmic_roll_base_stat_is_always_red_with_a_plain_stat12() {
        let d = AugmentationData::load_from(crate::data::DIST_GAME);
        // Base stat drawn (1 <= 1), the third of STR..MEN (INT 16343), red;
        // stat12 from the second stat block (3641) plus 5.
        let id = d.generate_random_augmentation(
            &rules(false),
            0,
            0,
            8723,
            false,
            &mut forced(&[99, 99, 0, 2, 50, 1, 5]),
        );
        assert_eq!(id, (16343 << 16) + 3646);
    }

    #[test]
    fn algorithmic_roll_top_grade_skill_takes_a_red_skill_with_glow() {
        let d = AugmentationData::load_from(crate::data::DIST_GAME);
        // A skill and a glow. After a skill there is no roll for a base stat. The colour
        // roll 0 gives red, and the first red skill for stones of level 0 is 14685. The
        // glow is 2731.
        let id = d.generate_random_augmentation(
            &rules(false),
            0,
            3,
            8753,
            false,
            &mut forced(&[0, 0, 0, 0, 0, 0]),
        );
        assert_eq!(id, (14685 << 16) + 2731);
    }

    const EXPECTED_CHANCES: usize = 22640;
    const EXPECTED_SKILLS: usize = 1780;
}
