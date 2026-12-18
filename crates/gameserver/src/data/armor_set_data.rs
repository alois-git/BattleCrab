//! Port of CT_0 Interlude's `data/xml/ArmorSetData` + `data/holders/ArmorSet`
//! (`data/stats/armorsets/*.xml`) — the set bonuses a player gets for wearing
//! matching armor pieces.
//!
//! CT_0 writes a set as one element per slot — `<chest>`, `<legs>`, `<head>`,
//! `<gloves>`, `<feet>`, `<shield>` — plus `<skill>` (granted by the full
//! set), `<shield_skill>` (full set **and** the set's shield),
//! `<enchant6skill>` (full set with every listed piece at +6 or more) and flat
//! base-stat bonuses `<str|con|dex|int|wit|men val>`. Java keys the set by its
//! chest (`ArmorSet.containAll` = every listed slot holds its piece).
//!
//! This port keeps the engine's per-skill gate model (it was ported from the
//! Classic `ArmorSet`) and maps CT_0's set onto it exactly:
//!
//! - the five armor slots → `required_items`, and `minimum_pieces` = their
//!   count, so "pieces worn ≥ minimum" is CT_0's `containAll` (one id per slot
//!   on CT_0's 51 sets, so a count cannot be met by two pieces of one slot);
//! - `<shield>` → `optional_items`, `<shield_skill>` → an `optional` skill;
//! - `<enchant6skill>` → `minimum_enchant = 6` over the required pieces,
//!   which is CT_0's `isEnchanted6` (the shield never counts);
//! - `<str…>` → [`ArmorSetStats`], applied on the full set as CT_0's
//!   `BaseStatFinalizer` does.
//!
//! ## Why set skills ride the `SkillBook`
//!
//! Java grants them with `addSkill(skill, false)` — the `false` is *store*, so
//! they never reach `character_skills`. Here they go into the ordinary
//! [`SkillBook`](crate::model::components::skills::SkillBook) and are filtered out of
//! every flush by [`ArmorSetData::is_armor_set_skill`], exactly as transform
//! skills are. The payoff is that `conditioned_passive_buffs` already turns
//! any passive in the book into its stat modifiers, so a set's passives apply
//! through the machinery that was already there.
//!
//! That filter is only unambiguous because **no armor-set skill is
//! learnable** — re-check that (against `stats/players/skillTrees`) before
//! adding a set skill to a tree.

use std::collections::{HashMap, HashSet};

use quick_xml::Reader;
use quick_xml::events::Event;

use super::xml::{attr_f64, attr_i32};
use tracing::info;

pub const ARMOR_SET_DIR: &str = "data/stats/armorsets";

/// One `<skill>` row of a set (Java `ArmorsetSkillHolder`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ArmorSetSkill {
    pub skill_id: i32,
    pub level: i32,
    /// `minimumPieces`, **defaulting to the set's own** — Java
    /// `parseInteger(attrs, "minimumPieces", minimumPieces)`, where the
    /// fallback is the `<set>` attribute, not 0.
    pub minimum_pieces: i32,
    /// `minimumEnchant` — the set's *lowest* piece must be at least this.
    pub minimum_enchant: i32,
    /// `optional="true"` — also requires one of the set's `<optionalItems>`
    /// (the shield) to be equipped.
    pub optional: bool,
}

/// A `<set>` (Java `ArmorSet`).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ArmorSet {
    pub id: i32,
    pub minimum_pieces: i32,
    /// `visual="true"`. Java matches these against an item's `visualId` behind
    /// an `AppearanceType.FIXED` stone. SKIP(census): no appearance stone or
    /// visual-id item exists on this dist, and no set in `Visual_Sets.xml` has
    /// obtainable pieces, so the visual branch is unreachable and unported —
    /// the flag is parsed only so such a set can be *excluded* from the
    /// by-item index rather than silently behaving like a real set.
    pub visual: bool,
    pub required_items: Vec<i32>,
    pub optional_items: Vec<i32>,
    pub skills: Vec<ArmorSetSkill>,
    /// `<stats>` — flat base-stat bonuses, keyed by the `type` attribute
    /// (`STR`/`DEX`/`CON`/`INT`/`WIT`/`MEN`). Java `getStatsBonus`, consumed by
    /// `BaseStatFinalizer`.
    pub stats: ArmorSetStats,
}

/// The six flat base-stat bonuses a set can carry, in the order the rest of
/// the port names them. Kept as a struct rather than a map so the summing at
/// the call site is total.
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArmorSetStats {
    pub str_: f64,
    pub dex: f64,
    pub con: f64,
    pub int_: f64,
    pub wit: f64,
    pub men: f64,
}

impl ArmorSetStats {
    pub fn is_zero(&self) -> bool {
        *self == Self::default()
    }

    fn set(&mut self, key: &str, val: f64) {
        match key {
            "STR" => self.str_ = val,
            "DEX" => self.dex = val,
            "CON" => self.con = val,
            "INT" => self.int_ = val,
            "WIT" => self.wit = val,
            "MEN" => self.men = val,
            _ => {}
        }
    }
}

impl std::ops::AddAssign for ArmorSetStats {
    fn add_assign(&mut self, o: Self) {
        self.str_ += o.str_;
        self.dex += o.dex;
        self.con += o.con;
        self.int_ += o.int_;
        self.wit += o.wit;
        self.men += o.men;
    }
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct ArmorSetData {
    by_id: HashMap<i32, ArmorSet>,
    /// item id → the sets that item belongs to, required **or** optional
    /// (Java's `_itemSets`, built from `Stream.concat` of both lists).
    by_item: HashMap<i32, Vec<i32>>,
    /// Every skill id any set can grant — the persistence filter.
    skill_ids: HashSet<i32>,
}

impl ArmorSetData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let mut by_id: HashMap<i32, ArmorSet> = HashMap::new();
        {
            // Sorted by `xml_files_in`: Java's `putIfAbsent` makes the *first*
            // file to claim an id win, so readdir order must not decide it.
            for path in super::xml::xml_files_in(format!("{file_path}{ARMOR_SET_DIR}")) {
                let Ok(content) = std::fs::read_to_string(&path) else {
                    continue;
                };
                for set in parse(&content) {
                    // Java logs and keeps the first on a duplicate id.
                    by_id.entry(set.id).or_insert(set);
                }
            }
        }
        let mut by_item: HashMap<i32, Vec<i32>> = HashMap::new();
        let mut skill_ids = HashSet::new();
        for set in by_id.values() {
            for &item in set.required_items.iter().chain(set.optional_items.iter()) {
                by_item.entry(item).or_default().push(set.id);
            }
            skill_ids.extend(set.skills.iter().map(|s| s.skill_id));
        }
        // `by_item` is iterated to build the granted-skill set; hash order
        // would make that traversal order unstable between runs, which shows up
        // as a flaky `SkillList`. Sort each bucket.
        for sets in by_item.values_mut() {
            sets.sort_unstable();
        }
        info!("ArmorSetData: Loaded {} armor sets.", by_id.len());
        Self {
            by_id,
            by_item,
            skill_ids,
        }
    }

    pub fn empty() -> Self {
        Self::default()
    }

    pub fn get(&self, set_id: i32) -> Option<&ArmorSet> {
        self.by_id.get(&set_id)
    }

    /// Java `getSets(itemId)` — every set the item takes part in.
    pub fn sets_for_item(&self, item_id: i32) -> &[i32] {
        self.by_item.get(&item_id).map_or(&[], |v| v.as_slice())
    }

    /// Whether `id` is a skill some armor set grants. These live in the
    /// `SkillBook` only while the set is worn and must never reach
    /// `character_skills` — see the module header for why the test is
    /// unambiguous.
    pub fn is_armor_set_skill(&self, id: i32) -> bool {
        self.skill_ids.contains(&id)
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

/// A skill row whose `minimum_pieces` is the set's own, filled in once the
/// set's last slot has been read.
const PIECES_OF_THE_SET: i32 = -1;

/// Parse one armorsets file. A file holds many `<set>` elements.
fn parse(content: &str) -> Vec<ArmorSet> {
    let mut reader = Reader::from_str(content);
    let mut out = Vec::new();
    let mut cur: Option<ArmorSet> = None;
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name();
                let name = name.as_ref();
                if name == "set" {
                    cur = Some(ArmorSet {
                        id: attr_i32(&e, "id").unwrap_or(-1),
                        ..Default::default()
                    });
                    continue;
                }
                let Some(set) = cur.as_mut() else {
                    continue;
                };
                match name {
                    "chest" | "legs" | "head" | "gloves" | "feet" => {
                        if let Some(id) = attr_i32(&e, "id")
                            && !set.required_items.contains(&id)
                        {
                            set.required_items.push(id);
                        }
                    }
                    "shield" => {
                        if let Some(id) = attr_i32(&e, "id")
                            && !set.optional_items.contains(&id)
                        {
                            set.optional_items.push(id);
                        }
                    }
                    "skill" | "shield_skill" | "enchant6skill" => {
                        if let (Some(skill_id), Some(level)) =
                            (attr_i32(&e, "id"), attr_i32(&e, "level"))
                        {
                            set.skills.push(ArmorSetSkill {
                                skill_id,
                                level,
                                minimum_pieces: PIECES_OF_THE_SET,
                                minimum_enchant: if name == "enchant6skill" { 6 } else { 0 },
                                optional: name == "shield_skill",
                            });
                        }
                    }
                    "str" | "con" | "dex" | "int" | "wit" | "men" => {
                        if let Some(val) = attr_f64(&e, "val") {
                            set.stats.set(&name.to_ascii_uppercase(), val);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) if e.name().as_ref() == "set" => {
                if let Some(mut set) = cur.take()
                    && set.id >= 0
                {
                    // CT_0 `containAll`: every listed armor slot.
                    set.minimum_pieces = set.required_items.len() as i32;
                    for skill in &mut set.skills {
                        if skill.minimum_pieces == PIECES_OF_THE_SET {
                            skill.minimum_pieces = set.minimum_pieces;
                        }
                    }
                    out.push(set);
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CT_0's slot elements: armor slots are the required pieces, the
    /// shield is the optional item, and each skill kind maps onto its gate.
    #[test]
    fn ct0_slots_and_skill_kinds_map_onto_the_gates() {
        let xml = r#"
        <list>
          <set id="3">
            <chest id="58" /><legs id="59" /><head id="47" /><shield id="628" />
            <skill id="3006" level="1" />
            <skill id="3502" level="1" />
            <shield_skill id="3543" level="1" />
            <enchant6skill id="3611" level="1" />
            <str val="4" /><con val="-1" />
          </set>
        </list>"#;
        let sets = parse(xml);
        assert_eq!(sets.len(), 1);
        let s = &sets[0];
        assert_eq!(s.required_items, vec![58, 59, 47]);
        assert_eq!(
            s.optional_items,
            vec![628],
            "the shield never counts as a piece"
        );
        assert_eq!(s.minimum_pieces, 3, "the full set: every listed slot");
        assert!(!s.visual);

        let plain = s.skills.iter().find(|k| k.skill_id == 3502).unwrap();
        assert_eq!((plain.minimum_pieces, plain.minimum_enchant), (3, 0));
        assert!(!plain.optional);

        let shield = s.skills.iter().find(|k| k.skill_id == 3543).unwrap();
        assert_eq!(shield.minimum_pieces, 3);
        assert!(shield.optional);

        let enchant = s.skills.iter().find(|k| k.skill_id == 3611).unwrap();
        assert_eq!((enchant.minimum_pieces, enchant.minimum_enchant), (3, 6));
        assert!(!enchant.optional);

        assert_eq!(s.stats.str_, 4.0);
        assert_eq!(s.stats.con, -1.0);
        assert_eq!(s.stats.dex, 0.0);
    }

    /// A file holds many sets; the parser must not leak state between them.
    #[test]
    fn multiple_sets_in_one_file_do_not_bleed() {
        let xml = r#"
        <list>
          <set id="1"><chest id="10" /><legs id="11" /><skill id="100" level="1" /></set>
          <set id="2"><chest id="20" /><skill id="200" level="2" /></set>
        </list>"#;
        let sets = parse(xml);
        assert_eq!(sets.len(), 2);
        assert_eq!(sets[0].required_items, vec![10, 11]);
        assert!(sets[0].optional_items.is_empty());
        assert_eq!(sets[1].required_items, vec![20], "set 2 keeps only its own");
        assert_eq!(sets[1].skills[0].minimum_pieces, 1);
    }

    /// CT_0 `ArmorSetData` on the shipped files: 51 `<set>`s (the reserved
    /// slots in c_grade.xml are commented out), one chest each.
    #[test]
    fn ct0_armor_sets_load() {
        let data = ArmorSetData::load_from(crate::data::DIST_GAME);
        assert_eq!(data.len(), 51);
        // d_grade.xml set 3: Mithril Breastplate / Gaiters / Helmet + Hoplon.
        let s = data.get(3).expect("set 3");
        assert_eq!(s.required_items, vec![58, 59, 47]);
        assert_eq!(s.optional_items, vec![628]);
        assert_eq!(data.sets_for_item(58), &[3]);
        assert!(data.is_armor_set_skill(3611));
    }
}
