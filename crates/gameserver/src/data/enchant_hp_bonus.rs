//! Port of `data/xml/EnchantItemHPBonusData` — `data/stats/enchantHPBonus.xml`,
//! the flat max-HP an **enchanted armour piece** grants on top of its own
//! stats.
//!
//! One list of bonuses per crystal grade, indexed by enchant level. CT_0
//! Interlude ships the file with every bonus at **0** (the bonus arrived in a
//! later chronicle), so on this datapack the lookup answers 0 for every item;
//! the lookup is kept so an operator's table applies as CT_0's Java would.

use crate::data::item_data::kinds::CrystalType;
use crate::data::xml;
use quick_xml::events::Event;
use std::collections::HashMap;
use tracing::info;

pub const ENCHANT_HP_BONUS_FILE: &str = "data/stats/enchantHPBonus.xml";

/// Java's `FULL_ARMOR_MODIFIER`, with its own `// TODO: Move it to config!`
/// still attached upstream: a one-piece suit is worth half again as much as the
/// same grade's chest piece.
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
                    // The file declares `grade="S80"` **twice**. Java stores
                    // into an `EnumMap`, so the second row silently replaces the
                    // first; inserting into a map here does the same thing.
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

    /// Java `getHPBonus(item)`.
    ///
    /// `enchant <= 0` is worth nothing, and the level indexes the grade's list
    /// clamped to its length — so a +20 piece keeps the +12 figure rather than
    /// running off the end. `SLOT_FULL_ARMOR` takes the ×1.5.
    ///
    /// The grade is `getCrystalTypePlus()`, which folds S80/S84 into S — a
    /// no-op below S, i.e. everywhere on this chronicle.
    ///
    /// Java reads `getOlyEnchantLevel()` rather than the raw level, which caps
    /// the enchant during an Olympiad match at `AltOlyArmorEnchantLimit`. That
    /// key is **-1 on this dist** (no limit), so the two are the same number
    /// here and the caller needs no Olympiad context.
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
            // Java truncates the product to `int`.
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

    /// The shipped table. CT_0 `stats/enchantHPBonus.xml` declares six
    /// grades (NONE with 20 rows, D–S with 12) and every bonus is **0** —
    /// Interlude has no enchanted-armour HP bonus — so the lookup answers 0
    /// everywhere while still reading every row.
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

    /// The lookup itself (CT_0 `EnchantItemHPBonusData.getHPBonus`), on a
    /// synthetic table since CT_0's is all zeros.
    #[test]
    fn the_lookup_indexes_clamps_and_scales_full_armor() {
        let mut d = EnchantHpBonusData::default();
        d.by_grade
            .insert(CrystalType::B, (1..=12).map(|i| i * 10).collect());
        d.by_grade.insert(CrystalType::S, vec![7; 12]);

        // No enchant, no bonus — the `<= 0` gate, not a zero row.
        assert_eq!(d.bonus(CrystalType::B, 0, 0), 0.0);
        assert_eq!(d.bonus(CrystalType::B, 4, 0), 40.0, "row enchant - 1");
        // Past the table's end the top row stands in.
        assert_eq!(d.bonus(CrystalType::B, 30, 0), 120.0);
        // A one-piece suit is worth 1.5x, truncated.
        assert_eq!(d.bonus(CrystalType::B, 1, SLOT_FULL_ARMOR), 15.0);
        // `getCrystalTypePlus` — S80 reads the S row.
        assert_eq!(d.bonus(CrystalType::S80, 6, 0), 7.0);
        // A grade with no row answers 0.
        assert_eq!(d.bonus(CrystalType::C, 6, 0), 0.0);
    }
}
