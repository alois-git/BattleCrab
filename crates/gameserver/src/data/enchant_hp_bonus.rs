//! The extra HP of enchanted armor (`data/stats/enchantHPBonus.xml`), by grade and enchant
//! level.
//!
//! Every bonus in the current file is 0, because Interlude has no such bonus.

use crate::data::item_data::kinds::CrystalType;
use crate::data::xml;
use quick_xml::events::Event;
use std::collections::HashMap;
use tracing::info;

pub const ENCHANT_HP_BONUS_FILE: &str = "data/stats/enchantHPBonus.xml";

/// A one-piece armor gives half as much again as a chest piece.
const FULL_ARMOR_MODIFIER: f64 = 1.5;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct EnchantHpBonusData {
    by_grade: HashMap<CrystalType, Vec<i32>>,
}

impl EnchantHpBonusData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let full_path = format!("{file_path}{ENCHANT_HP_BONUS_FILE}");
        let content = std::fs::read_to_string(&full_path).unwrap_or_else(|e| {
            let cwd = std::env::current_dir().unwrap();
            panic!("EnchantHpBonusData: cannot read {full_path}: {e}, CWD: {cwd:?}")
        });
        let mut by_grade: HashMap<CrystalType, Vec<i32>> = HashMap::new();
        let mut current: Option<CrystalType> = None;
        let mut text = String::new();
        for event in xml::events(&content) {
            match event {
                Event::Start(e) if e.name().as_ref() == "enchantHP" => {
                    // The file may have the same grade twice. The last one wins.
                    current = Some(CrystalType::from_name(
                        xml::attr_str(&e, "grade").as_deref(),
                    ));
                    if let Some(g) = current {
                        by_grade.insert(g, Vec::with_capacity(12));
                    }
                }
                Event::Start(e) if e.name().as_ref() == "bonus" => {
                    text.clear();
                    let _ = e;
                }
                Event::Text(t) => {
                    text = t.trim().to_string();
                }
                Event::End(e) if e.name().as_ref() == "bonus" => {
                    if let Some(g) = current
                        && let Ok(v) = text.parse::<i32>()
                        && let Some(list) = by_grade.get_mut(&g)
                    {
                        list.push(v);
                    }
                    text.clear();
                }
                Event::End(e) if e.name().as_ref() == "enchantHP" => current = None,
                _ => {}
            }
        }
        info!(
            "EnchantHpBonusData: Loaded {} enchant HP bonuses.",
            by_grade.len()
        );
        Self { by_grade }
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self::default()
    }

    /// The extra max HP of an item.
    ///
    /// A level above the end of the list gives the last value. A one-piece armor gives 1.5
    /// times as much. S80 and S84 count as S.
    ///
    /// The limit `AltOlyArmorEnchantLimit` for Olympiad matches is not applied here.
    pub fn bonus(&self, grade: CrystalType, enchant: i32, body_part: i32) -> f64 {
        if enchant <= 0 {
            return 0.0;
        }
        let Some(values) = self.by_grade.get(&grade.plus()) else {
            return 0.0;
        };
        if values.is_empty() {
            return 0.0;
        }
        let index = (enchant.min(values.len() as i32) - 1) as usize;
        let bonus = f64::from(values[index]);
        if body_part == crate::data::item_data::SLOT_FULL_ARMOR {
            // The result is a whole number.
            (bonus * FULL_ARMOR_MODIFIER).trunc()
        } else {
            bonus
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::DIST_GAME;
    use crate::data::item_data::SLOT_FULL_ARMOR;

    /// The file has six grades, and every bonus is 0.
    #[test]
    fn real_dist_enchant_hp_bonus_loads() {
        let d = EnchantHpBonusData::load_from(DIST_GAME);
        assert_eq!(d.by_grade.len(), 6, "NONE, D, C, B, A, S");
        assert_eq!(d.by_grade[&CrystalType::None].len(), 20);
        for g in [
            CrystalType::D,
            CrystalType::C,
            CrystalType::B,
            CrystalType::A,
            CrystalType::S,
        ] {
            assert_eq!(d.by_grade[&g].len(), 12, "{g:?} rows");
        }
        assert!(d.by_grade.values().flatten().all(|&v| v == 0));
        assert_eq!(d.bonus(CrystalType::B, 4, 0), 0.0);
        assert_eq!(d.bonus(CrystalType::S, 12, SLOT_FULL_ARMOR), 0.0);
    }

    /// Uses made-up values, because those in the file are all 0.
    #[test]
    fn the_lookup_indexes_clamps_and_scales_full_armor() {
        let mut d = EnchantHpBonusData::default();
        d.by_grade
            .insert(CrystalType::B, (1..=12).map(|i| i * 10).collect());
        d.by_grade.insert(CrystalType::S, vec![7; 12]);

        assert_eq!(d.bonus(CrystalType::B, 0, 0), 0.0);
        assert_eq!(d.bonus(CrystalType::B, 4, 0), 40.0, "row enchant - 1");
        // Past the table's end the top row stands in.
        assert_eq!(d.bonus(CrystalType::B, 30, 0), 120.0);
        // A one-piece suit is worth 1.5x, truncated.
        assert_eq!(d.bonus(CrystalType::B, 1, SLOT_FULL_ARMOR), 15.0);
        // S80 uses the values of S.
        assert_eq!(d.bonus(CrystalType::S80, 6, 0), 7.0);
        // A grade with no row answers 0.
        assert_eq!(d.bonus(CrystalType::C, 6, 0), 0.0);
    }
}
