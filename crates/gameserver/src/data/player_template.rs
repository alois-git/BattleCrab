//! The base values of each class (`data/stats/players/templates/**/*.xml`): base stats, HP,
//! MP and CP by level, speeds, size, and where new characters start.

use std::collections::HashMap;

use quick_xml::Reader;
use quick_xml::events::Event;
use tracing::info;

use crate::enums::Race;

pub const BASE_STATS_DIR: &str = "data/stats/players/templates";

/// The creatable base classes and their race / mage flag (from `ClassId`).
/// Only these can be created; `NewCharacter` offers exactly this set.
pub const CREATABLE_CLASSES: &[(i32, Race, bool)] = &[
    (0, Race::Human, false),    // Human Fighter
    (10, Race::Human, true),    // Human Mystic
    (18, Race::Elf, false),     // Elven Fighter
    (25, Race::Elf, true),      // Elven Mystic
    (31, Race::DarkElf, false), // Dark Fighter
    (38, Race::DarkElf, true),  // Dark Mystic
    (44, Race::Orc, false),     // Orc Fighter
    (49, Race::Orc, true),      // Orc Mystic
    (53, Race::Dwarf, false),   // Dwarven Fighter
];

pub fn creatable_race(class_id: i32) -> Option<Race> {
    CREATABLE_CLASSES
        .iter()
        .find(|(id, _, _)| *id == class_id)
        .map(|(_, r, _)| *r)
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PlayerTemplate {
    pub class_id: i32,
    pub base_str: i32,
    pub base_dex: i32,
    pub base_con: i32,
    pub base_int: i32,
    pub base_wit: i32,
    pub base_men: i32,
    /// Per-level max HP/MP/CP (`lvlUpgainData`), indexed by level.
    pub hp_table: Vec<f64>,
    pub mp_table: Vec<f64>,
    pub cp_table: Vec<f64>,
    /// Per-level passive HP/MP/CP regen (`lvlUpgainData`'s `hpRegen`/`mpRegen`/
    /// `cpRegen`), indexed by level.
    pub hp_regen_table: Vec<f64>,
    pub mp_regen_table: Vec<f64>,
    pub cp_regen_table: Vec<f64>,
    // The base stats of the class, without items or bonuses.
    pub base_p_atk: i32,
    pub base_p_atk_spd: i32,
    pub base_m_atk: i32,
    pub base_m_atk_spd: i32,
    pub base_crit_rate: i32,
    pub base_m_crit_rate: i32,
    pub base_atk_range: i32,
    /// Sum of the base armor-slot defenses / jewel defenses.
    pub base_p_def: i32,
    pub base_m_def: i32,
    /// The defense of each empty equipment slot, by `PaperdollSlot as usize`. An item in
    /// the slot replaces this value and is not added to it.
    pub base_def_by_slot: HashMap<usize, i32>,
    // Movement (before the run-speed multiplier).
    pub base_run_spd: i32,
    pub base_walk_spd: i32,
    pub base_swim_run_spd: i32,
    pub base_swim_walk_spd: i32,
    /// The size, which differs between men and women. A male Human Fighter has a radius of
    /// 9 and a height of 23.5, a female one 7.5 and 22.8. It matters for the cast range,
    /// for height checks and for `CharInfo`.
    ///
    /// Use [`PlayerTemplate::collision`] instead of reading these directly.
    pub collision_radius: f64,
    pub collision_height: f64,
    pub collision_radius_female: f64,
    pub collision_height_female: f64,
    /// The height from which this class can fall without damage.
    pub base_safe_fall_height: i32,
    /// Random spawn points offered at creation.
    pub creation_points: Vec<(i32, i32, i32)>,
}

impl PlayerTemplate {
    pub fn race(&self) -> Option<Race> {
        creatable_race(self.class_id)
    }

    /// The radius and height for the character's sex. If the file has no female size, the
    /// male one is used.
    pub fn collision(&self, is_female: bool) -> (f64, f64) {
        if is_female && self.collision_radius_female > 0.0 {
            (self.collision_radius_female, self.collision_height_female)
        } else {
            (self.collision_radius, self.collision_height)
        }
    }

    /// Level-1 max HP (used at creation).
    pub fn base_hp(&self) -> f64 {
        self.base_hp_max(1)
    }
    pub fn base_mp(&self) -> f64 {
        self.base_mp_max(1)
    }

    /// A level outside the table gives its first or last row.
    pub fn base_hp_max(&self, level: i32) -> f64 {
        table_get(&self.hp_table, level)
    }
    pub fn base_mp_max(&self, level: i32) -> f64 {
        table_get(&self.mp_table, level)
    }
    pub fn base_cp_max(&self, level: i32) -> f64 {
        table_get(&self.cp_table, level)
    }
    pub fn base_hp_regen(&self, level: i32) -> f64 {
        table_get(&self.hp_regen_table, level)
    }
    pub fn base_mp_regen(&self, level: i32) -> f64 {
        table_get(&self.mp_regen_table, level)
    }
    pub fn base_cp_regen(&self, level: i32) -> f64 {
        table_get(&self.cp_regen_table, level)
    }

    /// The defense of this slot while it is empty.
    pub fn base_def_by_slot(&self, slot: usize) -> i32 {
        self.base_def_by_slot.get(&slot).copied().unwrap_or(0)
    }
}

/// The equipment slot that a child tag of `<basePDef>` or `<baseMDef>` stands for.
fn def_slot_index(tag: &str) -> Option<usize> {
    use crate::model::inventory::PaperdollSlot;
    Some(match tag {
        "chest" => PaperdollSlot::Chest,
        "legs" => PaperdollSlot::Legs,
        "head" => PaperdollSlot::Head,
        "feet" => PaperdollSlot::Feet,
        "gloves" => PaperdollSlot::Gloves,
        "underwear" => PaperdollSlot::Under,
        "cloak" => PaperdollSlot::Cloak,
        "hair" => PaperdollSlot::Hair,
        "rear" => PaperdollSlot::REar,
        "lear" => PaperdollSlot::LEar,
        "rfinger" => PaperdollSlot::RFinger,
        "lfinger" => PaperdollSlot::LFinger,
        "neck" => PaperdollSlot::Neck,
        _ => return None,
    } as usize)
}

fn table_get(table: &[f64], level: i32) -> f64 {
    if table.is_empty() {
        return 0.0;
    }
    let idx = (level.max(1) as usize).min(table.len() - 1);
    table[idx]
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct PlayerTemplateData {
    templates: HashMap<i32, PlayerTemplate>,
}

impl PlayerTemplateData {
    /// Every loaded class id.
    pub fn class_ids(&self) -> Vec<i32> {
        self.templates.keys().copied().collect()
    }

    pub fn load() -> Self {
        Self::load_from("")
    }
    pub fn load_from(file_path: &str) -> Self {
        let mut templates = HashMap::new();
        // `xml::xml_files_in` would return an empty list for a missing folder. Without
        // templates no character can be created or loaded, so stop here. The message
        // contains the working directory, because it is usually the wrong one.
        let root = format!("{file_path}{BASE_STATS_DIR}");
        if let Err(e) = std::fs::read_dir(&root) {
            let cwd = std::env::current_dir().unwrap();
            panic!("PlayerTemplateData: cannot read {BASE_STATS_DIR}: {e}, CWD: {cwd:?}")
        }
        // `parseDatapackDirectory("data/stats/players/templates", true)`.
        for path in crate::data::xml::xml_files_under(&root) {
            if let Some(t) = parse_template(&path) {
                templates.insert(t.class_id, t);
            }
        }
        info!(
            "PlayerTemplateData: Loaded {} character templates.",
            templates.len()
        );
        Self { templates }
    }

    pub fn get(&self, class_id: i32) -> Option<&PlayerTemplate> {
        self.templates.get(&class_id)
    }

    /// The template of the active class, or of the base class if the active one has none.
    /// Without this, a player who switches to such a subclass would have stats of 0.
    pub fn get_or_base(&self, class_id: i32, base_class_id: i32) -> Option<&PlayerTemplate> {
        self.get(class_id).or_else(|| self.get(base_class_id))
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self {
            templates: HashMap::new(),
        }
    }

    #[doc(hidden)]
    pub fn from_vec(templates: Vec<PlayerTemplate>) -> Self {
        Self {
            templates: templates.into_iter().map(|t| (t.class_id, t)).collect(),
        }
    }
}

fn parse_template(path: &std::path::Path) -> Option<PlayerTemplate> {
    let content = std::fs::read_to_string(path).ok()?;
    let mut reader = Reader::from_str(&content);

    // The files leave out some values, such as `baseMAtkSpd` and `baseMCritRate`. These are
    // the defaults.
    let mut t = PlayerTemplate {
        class_id: -1,
        base_m_atk_spd: 333,
        base_safe_fall_height: 333,
        base_m_crit_rate: 5,
        base_crit_rate: 4,
        base_p_atk_spd: 300,
        base_atk_range: 40,
        ..Default::default()
    };
    // Level tables sized to the classic max (85, +buffer); index by level.
    t.hp_table = vec![0.0; 90];
    t.mp_table = vec![0.0; 90];
    t.cp_table = vec![0.0; 90];
    t.hp_regen_table = vec![0.0; 90];
    t.mp_regen_table = vec![0.0; 90];
    t.cp_regen_table = vec![0.0; 90];

    let mut cur_tag = String::new();
    let mut in_creation_points = false;
    let mut cur_level: i32 = 0; // 0 = not inside a <level>
    // Nested section we're inside, if any (for summed / grouped values).
    let mut section: Option<String> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = e.name().as_ref().to_owned();
                match name.as_str() {
                    "creationPoints" => in_creation_points = true,
                    "basePDef" | "baseMDef" | "baseMoveSpd" | "collisionMale"
                    | "collisionFemale" => section = Some(name.clone()),
                    "level" => {
                        cur_level = e
                            .attributes()
                            .flatten()
                            .find(|a| a.key.as_ref() == "val")
                            .and_then(|a| a.value.parse::<i32>().ok())
                            .unwrap_or(0);
                    }
                    _ => {}
                }
                cur_tag = name;
            }
            Ok(Event::Empty(e)) => {
                if in_creation_points && e.name().as_ref() == "node" {
                    let (mut x, mut y, mut z) = (0, 0, 0);
                    for a in e.attributes().flatten() {
                        let v = a.value.parse::<i32>().unwrap_or(0);
                        match a.key.as_ref() {
                            "x" => x = v,
                            "y" => y = v,
                            "z" => z = v,
                            _ => {}
                        }
                    }
                    t.creation_points.push((x, y, z));
                }
            }
            Ok(Event::Text(txt)) => {
                let text = txt.into_inner();
                let text = text.trim().to_string();
                if text.is_empty() {
                    continue;
                }
                let int = || text.parse::<i32>().unwrap_or(0);
                let flt = || text.parse::<f64>().unwrap_or(0.0);
                // Per-level HP/MP/CP tables.
                if cur_level > 0 && (cur_level as usize) < t.hp_table.len() {
                    match cur_tag.as_str() {
                        "hp" => t.hp_table[cur_level as usize] = flt(),
                        "mp" => t.mp_table[cur_level as usize] = flt(),
                        "cp" => t.cp_table[cur_level as usize] = flt(),
                        "hpRegen" => t.hp_regen_table[cur_level as usize] = flt(),
                        "mpRegen" => t.mp_regen_table[cur_level as usize] = flt(),
                        "cpRegen" => t.cp_regen_table[cur_level as usize] = flt(),
                        _ => {}
                    }
                    continue;
                }
                // Summed / grouped sections.
                match section.as_deref() {
                    Some("basePDef") => {
                        t.base_p_def += int();
                        if let Some(slot) = def_slot_index(&cur_tag) {
                            t.base_def_by_slot.insert(slot, int());
                        }
                        continue;
                    }
                    Some("baseMDef") => {
                        t.base_m_def += int();
                        if let Some(slot) = def_slot_index(&cur_tag) {
                            t.base_def_by_slot.insert(slot, int());
                        }
                        continue;
                    }
                    Some("baseMoveSpd") => {
                        match cur_tag.as_str() {
                            "walk" => t.base_walk_spd = int(),
                            "run" => t.base_run_spd = int(),
                            "slowSwim" => t.base_swim_walk_spd = int(),
                            "fastSwim" => t.base_swim_run_spd = int(),
                            _ => {}
                        }
                        continue;
                    }
                    Some("collisionMale") => {
                        match cur_tag.as_str() {
                            "radius" => t.collision_radius = flt(),
                            "height" => t.collision_height = flt(),
                            _ => {}
                        }
                        continue;
                    }
                    Some("collisionFemale") => {
                        match cur_tag.as_str() {
                            "radius" => t.collision_radius_female = flt(),
                            "height" => t.collision_height_female = flt(),
                            _ => {}
                        }
                        continue;
                    }
                    _ => {}
                }
                match cur_tag.as_str() {
                    "classId" => t.class_id = int(),
                    "baseSTR" => t.base_str = int(),
                    "baseDEX" => t.base_dex = int(),
                    "baseCON" => t.base_con = int(),
                    "baseINT" => t.base_int = int(),
                    "baseWIT" => t.base_wit = int(),
                    "baseMEN" => t.base_men = int(),
                    "basePAtk" => t.base_p_atk = int(),
                    "basePAtkSpd" => t.base_p_atk_spd = int(),
                    "baseMAtk" => t.base_m_atk = int(),
                    "baseMAtkSpd" => t.base_m_atk_spd = int(),
                    "baseCritRate" => t.base_crit_rate = int(),
                    "baseMCritRate" => t.base_m_crit_rate = int(),
                    "baseAtkRange" => t.base_atk_range = int(),
                    "baseSafeFall" => t.base_safe_fall_height = int(),
                    _ => {}
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                "creationPoints" => in_creation_points = false,
                "level" => cur_level = 0,
                "basePDef" | "baseMDef" | "baseMoveSpd" | "collisionMale" | "collisionFemale" => {
                    section = None
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => return None,
            _ => {}
        }
    }

    if t.class_id < 0 {
        return None;
    }
    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::dist;

    /// Every class has a size for men and one for women, and they differ. Checking all
    /// classes shows whether the female one was read.
    #[test]
    fn every_class_has_a_distinct_female_collision_box() {
        let data = dist::player_templates();
        let ids = data.class_ids();
        assert!(ids.len() > 30, "sanity: templates loaded ({})", ids.len());
        let all: Vec<&PlayerTemplate> = ids.iter().filter_map(|id| data.get(*id)).collect();

        let mut differing = 0;
        for t in &all {
            assert!(
                t.collision_radius_female > 0.0 && t.collision_height_female > 0.0,
                "class {} parsed no <collisionFemale>",
                t.class_id
            );
            assert_eq!(
                t.collision(false),
                (t.collision_radius, t.collision_height),
                "class {}: male lookup must give the male box",
                t.class_id
            );
            assert_eq!(
                t.collision(true),
                (t.collision_radius_female, t.collision_height_female),
                "class {}: female lookup must give the female box",
                t.class_id
            );
            if t.collision(true) != t.collision(false) {
                differing += 1;
            }
        }
        assert_eq!(
            differing,
            all.len(),
            "the two boxes differ for every class on this dist, so a test that \
             passed while returning the male box for both would be vacuous"
        );
    }
}
