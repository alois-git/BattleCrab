//! The skills that each class can learn, with the level, the SP and the books they cost.
//!
//! Each file under `skillTrees/` has the skills of one class and names the class before it.
//! A Warlord (3) can also learn the skills of the Warrior (1) and the Human Fighter (0).
//! [`SkillTreeData::complete_entries`] puts them together, and all questions about a class
//! use it.
//!
//! The skills of heroes, nobles and GMs and the fishing skills have files of their own.

use std::collections::{HashMap, HashSet};

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_i64, attr_str};
use quick_xml::Reader;
use quick_xml::events::Event;
use tracing::info;

pub const SKILL_TREES_DIR: &str = "data/stats/players/skillTrees";
/// The folders of `data/skillTrees` with the skills of the classes. Their order does not
/// matter, because each tree names its class and the class before it.
const CLASS_TREE_SUBDIRS: [&str; 4] = ["StartingClass", "1stClass", "2ndClass", "3rdClass"];
/// Skills for every class. There is no such file at the moment, but one can be added.
const COMMON_TREE_FILE: &str = "Commons.xml";
pub const HERO_SKILL_TREE_FILE: &str = "data/stats/players/skillTrees/heroSkillTree.xml";
pub const NOBLE_SKILL_TREE_FILE: &str = "data/stats/players/skillTrees/nobleSkillTree.xml";
pub const GM_SKILL_TREE_FILE: &str = "data/stats/players/skillTrees/gameMasterSkillTree.xml";
pub const GM_AURA_SKILL_TREE_FILE: &str =
    "data/stats/players/skillTrees/gameMasterAuraSkillTree.xml";
/// What the Fisherman teaches.
pub const FISHING_SKILL_TREE_FILE: &str = "data/stats/players/skillTrees/fishingSkillTree.xml";

/// Expertise (239) must match the character's level exactly, because its level is the grade
/// of the items the character can wear.
const EXPERTISE_SKILL_ID: i32 = 239;

/// Divine Inspiration (1405) is only learned automatically if `AutoLearnDivineInspiration`
/// is on. `DivineInspirationSpBookNeeded` decides whether it costs a book.
pub const DIVINE_INSPIRATION_SKILL_ID: i32 = 1405;

/// A skill a character knows: `(skill_id, skill_level)`.
pub type Skill = (i32, i32);

/// One level of one skill in a class tree.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SkillLearn {
    pub skill_id: i32,
    pub skill_level: i32,
    pub name: String,
    /// The character level needed to learn it.
    pub get_level: i32,
    /// SP cost (0 for autoGet skills, which are granted free at creation).
    pub level_up_sp: i64,
    pub auto_get: bool,
    /// The books it costs. `AutoLearnSkills` skips such skills unless
    /// `AutoLearnSkillsWithoutItems` is on. A trainer takes the books.
    pub required_items: Vec<(i32, i64)>,
}

impl SkillLearn {
    pub fn requires_item(&self) -> bool {
        !self.required_items.is_empty()
    }
}

/// One level of one skill that the Fisherman teaches.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FishingSkillLearn {
    pub skill_id: i32,
    pub skill_level: i32,
    pub get_level: i32,
    pub level_up_sp: i64,
    pub learned_by_npc: bool,
    /// `<race>` children; empty means every race.
    pub races: Vec<crate::enums::Race>,
    /// `<item id count/>` children, consumed by the learn.
    pub required_items: Vec<(i32, i64)>,
    /// `<preRequisiteSkill id lvl/>` children.
    pub pre_req_skills: Vec<(i32, i32)>,
}

impl FishingSkillLearn {
    /// Whether this race can learn it. If no race is listed, every race can.
    pub fn allows_race(&self, race: Option<crate::enums::Race>) -> bool {
        self.races.is_empty() || race.is_some_and(|r| self.races.contains(&r))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SkillTreeData {
    /// The skills of each class, in the order of the file and without those of the classes
    /// before it. [`complete_entries`] adds them.
    trees: HashMap<i32, Vec<SkillLearn>>,
    /// The class that comes before each class.
    parents: HashMap<i32, i32>,
    /// Skills for every class.
    common: Vec<SkillLearn>,
    /// The skills of heroes.
    hero_skills: Vec<Skill>,
    /// The skills of nobles, such as Noblesse Blessing and Build Advanced Headquarters.
    noble_skills: Vec<Skill>,
    /// Extra skills for GMs, such as Super Haste, and the same as auras. A GM gets them
    /// when entering the world, if `GMGiveSpecialSkills` or `GMGiveSpecialAuraSkills` is
    /// on.
    gm_skills: Vec<Skill>,
    gm_aura_skills: Vec<Skill>,
    /// The skills that the Fisherman teaches, in the order of the file.
    fishing: Vec<FishingSkillLearn>,
}

impl SkillTreeData {
    pub fn load() -> Self {
        Self::load_from("")
    }
    pub fn load_from(file_path: &str) -> Self {
        let mut trees: HashMap<i32, Vec<SkillLearn>> = HashMap::new();
        let mut parents: HashMap<i32, i32> = HashMap::new();
        let mut common: Vec<SkillLearn> = Vec::new();
        for sub in CLASS_TREE_SUBDIRS {
            for path in xml::xml_files_in(format!("{file_path}{SKILL_TREES_DIR}/{sub}")) {
                parse_tree(&path, &mut trees, &mut parents, &mut common);
            }
        }
        // The tree in `Commons.xml` has no `classId`, so its skills are for all classes.
        parse_tree(
            std::path::Path::new(&format!("{file_path}{SKILL_TREES_DIR}/{COMMON_TREE_FILE}")),
            &mut trees,
            &mut parents,
            &mut common,
        );
        let hero_skills = parse_hero_tree(&format!("{file_path}{HERO_SKILL_TREE_FILE}"));
        let gm_skills = parse_hero_tree(&format!("{file_path}{GM_SKILL_TREE_FILE}"));
        let gm_aura_skills = parse_hero_tree(&format!("{file_path}{GM_AURA_SKILL_TREE_FILE}"));
        // Same flat `<skill id level/>` shape as the hero tree.
        let noble_skills = parse_hero_tree(&format!("{file_path}{NOBLE_SKILL_TREE_FILE}"));
        let fishing = parse_fishing_tree(&format!("{file_path}{FISHING_SKILL_TREE_FILE}"));
        let total: usize = trees.values().map(|v| v.len()).sum();
        info!(
            "SkillTreeData: Loaded skill trees for {} classes ({total} skill levels), {} common + {} hero skills.",
            trees.len(),
            common.len(),
            hero_skills.len()
        );
        info!("SkillTreeData: Loaded {} noble skills.", noble_skills.len());
        info!(
            "SkillTreeData: Loaded {} fishing skills, {} Dwarven only fishing skills.",
            fishing.len(),
            fishing
                .iter()
                .filter(|f| f.races.contains(&crate::enums::Race::Dwarf))
                .count()
        );
        Self {
            trees,
            parents,
            common,
            hero_skills,
            gm_skills,
            gm_aura_skills,
            noble_skills,
            fishing,
        }
    }

    /// All skills of the class: its own, then those of the classes before it, then those
    /// for every class. If the same level of a skill appears twice, the first one counts.
    fn complete_entries(&self, class_id: i32) -> Vec<&SkillLearn> {
        let mut out: Vec<&SkillLearn> = Vec::new();
        let mut seen: HashSet<(i32, i32)> = HashSet::new();
        let mut current = Some(class_id);
        // Guard against a malformed `parentClassId` cycle in the data.
        for _ in 0..CLASS_TREE_SUBDIRS.len() + 1 {
            let Some(cid) = current else { break };
            if let Some(entries) = self.trees.get(&cid) {
                for s in entries {
                    if seen.insert((s.skill_id, s.skill_level)) {
                        out.push(s);
                    }
                }
            }
            current = self.parents.get(&cid).copied();
        }
        for s in &self.common {
            if seen.insert((s.skill_id, s.skill_level)) {
                out.push(s);
            }
        }
        out
    }

    pub fn hero_skills(&self) -> &[Skill] {
        &self.hero_skills
    }

    /// All skills that a player can get from a class, as a hero or as a noble. Skills of
    /// GMs are left out.
    ///
    /// The report of unknown skill parts at boot uses this to tell whether players are
    /// affected. The test `coverage_census.rs` reads the files itself, so that it does not
    /// depend on this code.
    pub fn all_learnable_skill_ids(&self) -> std::collections::BTreeSet<i32> {
        self.trees
            .values()
            .flatten()
            .chain(self.common.iter())
            .map(|l| l.skill_id)
            .chain(self.fishing.iter().map(|f| f.skill_id))
            .chain(self.hero_skills.iter().map(|&(id, _)| id))
            .chain(self.noble_skills.iter().map(|&(id, _)| id))
            .collect()
    }

    /// The skills that this class and the classes before it learn, each with its highest
    /// level, by skill id.
    pub fn highest_class_skills(&self, class_id: i32) -> std::collections::BTreeMap<i32, i32> {
        let mut highest = std::collections::BTreeMap::new();
        let classes = self.class_lineage(class_id);
        for learn in classes.iter().filter_map(|id| self.trees.get(id)).flatten() {
            let level = highest.entry(learn.skill_id).or_insert(0);
            *level = learn.skill_level.max(*level);
        }
        highest
    }

    /// All extra skills for GMs, or those as auras.
    pub fn gm_skills(&self, aura: bool) -> &[Skill] {
        if aura {
            &self.gm_aura_skills
        } else {
            &self.gm_skills
        }
    }

    /// Whether a character can have this skill at this level at all. If not, the saved
    /// skill is wrong. The character's own level does not matter here.
    ///
    /// These skills are allowed:
    ///
    /// 1. Skills with `excludedFromCheck` in the skill files.
    /// 2. Skills of GMs, for a GM.
    /// 3. Skills of the class and the classes before it.
    /// 4. Fishing skills for the character's race or for every race.
    ///
    /// `max_skill_level` limits the level first. The level of an enchanted skill is above
    /// 100 and must match the highest normal level.
    pub fn is_skill_allowed(
        &self,
        class_id: i32,
        race: Option<crate::enums::Race>,
        is_gm: bool,
        skill_id: i32,
        skill_level: i32,
        max_skill_level: i32,
    ) -> bool {
        if is_gm && self.is_gm_skill(skill_id) {
            return true;
        }
        let level = skill_level.min(max_skill_level.max(1));
        if self
            .complete_entries(class_id)
            .iter()
            .any(|e| e.skill_id == skill_id && e.skill_level == level)
        {
            return true;
        }
        self.fishing
            .iter()
            .any(|f| f.skill_id == skill_id && f.skill_level == level && f.allows_race(race))
    }

    /// Whether heroes or nobles get this skill.
    ///
    /// These skills are never saved, because they follow from the hero or noble status each
    /// time the character is loaded. If they were saved, a character who lost the status
    /// while offline would keep them for ever.
    pub fn is_hero_or_noble_skill(&self, skill_id: i32) -> bool {
        self.hero_skills
            .iter()
            .chain(&self.noble_skills)
            .any(|(id, _)| *id == skill_id)
    }

    /// Whether this is an extra skill for GMs. These are never saved, or a GM would keep
    /// them after the setting is turned off.
    pub fn is_gm_skill(&self, skill_id: i32) -> bool {
        self.gm_skills
            .iter()
            .chain(&self.gm_aura_skills)
            .any(|(id, _)| *id == skill_id)
    }

    /// The class before this one, if there is one.
    pub fn parent_class(&self, class_id: i32) -> Option<i32> {
        self.parents.get(&class_id).copied()
    }

    /// Walk up to the class's root (1st-occupation) ancestor, inclusive.
    pub fn class_lineage(&self, class_id: i32) -> Vec<i32> {
        let mut out = vec![class_id];
        let mut cur = class_id;
        while let Some(p) = self.parents.get(&cur).copied() {
            if out.contains(&p) {
                break;
            }
            out.push(p);
            cur = p;
        }
        out
    }

    /// Test hook: install a synthetic noble tree.
    #[doc(hidden)]
    pub fn set_noble_skills_for_test(&mut self, skills: Vec<Skill>) {
        self.noble_skills = skills;
    }

    /// Test hook: install a synthetic hero tree.
    #[doc(hidden)]
    pub fn set_hero_skills_for_test(&mut self, skills: Vec<Skill>) {
        self.hero_skills = skills;
    }

    pub fn noble_skills(&self) -> &[Skill] {
        &self.noble_skills
    }

    /// The skills of a new character: those that a class gets automatically at level 1. The
    /// files also have automatic skills for higher levels, such as Expertise at level 20.
    /// The character gets them later.
    pub fn initial_skills(&self, class_id: i32) -> Vec<Skill> {
        self.trees
            .get(&class_id)
            .map(|entries| {
                entries
                    .iter()
                    .filter(|s| s.auto_get && s.get_level <= 1 && s.skill_level == 1)
                    .map(|s| (s.skill_id, s.skill_level))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The skills a trainer can teach now. The character's level must be high enough, and
    /// the skill level must be the next one after the known level.
    pub fn available_skills(
        &self,
        class_id: i32,
        level: i32,
        known: &HashMap<i32, i32>,
    ) -> Vec<&SkillLearn> {
        self.complete_entries(class_id)
            .into_iter()
            .filter(|s| !s.auto_get && s.get_level <= level)
            .filter(|s| s.skill_level == known.get(&s.skill_id).copied().unwrap_or(0) + 1)
            .collect()
    }

    /// The skills that the class gets automatically up to this level. The caller leaves out
    /// those that the character already has.
    pub fn auto_get_skills(&self, class_id: i32, level: i32) -> Vec<&SkillLearn> {
        self.complete_entries(class_id)
            .into_iter()
            .filter(|s| s.auto_get && s.get_level <= level)
            .collect()
    }

    /// For `AutoLearnSkills`: the highest level of each skill that the character's level
    /// allows, if it is above the known one.
    ///
    /// `include_required_items` also gives the skills that cost a book, and
    /// `include_divine_inspiration` also gives Divine Inspiration.
    pub fn all_available_skills(
        &self,
        class_id: i32,
        level: i32,
        known: &HashMap<i32, i32>,
        include_required_items: bool,
        include_divine_inspiration: bool,
    ) -> Vec<Skill> {
        let mut best: HashMap<i32, i32> = HashMap::new();
        for s in self
            .complete_entries(class_id)
            .into_iter()
            .filter(|s| s.get_level <= level)
        {
            if !include_required_items && s.requires_item() {
                continue;
            }
            if s.skill_id == DIVINE_INSPIRATION_SKILL_ID && !include_divine_inspiration {
                continue;
            }
            let slot = best.entry(s.skill_id).or_insert(0);
            *slot = (*slot).max(s.skill_level);
        }
        best.into_iter()
            .filter(|&(id, lvl)| lvl > known.get(&id).copied().unwrap_or(0))
            .collect()
    }

    /// The next character level at which a trainer has something new to teach, or 0 if
    /// there is none.
    pub fn min_level_for_new_skill(&self, class_id: i32, level: i32) -> i32 {
        self.complete_entries(class_id)
            .into_iter()
            .filter(|s| !s.auto_get && s.get_level > level)
            .map(|s| s.get_level)
            .min()
            .unwrap_or(0)
    }

    /// The `SkillLearn` for a specific `(class_id, skill_id, skill_level)`,
    /// used by `RequestAcquireSkill` to re-validate the client's request.
    pub fn skill_learn(
        &self,
        class_id: i32,
        skill_id: i32,
        skill_level: i32,
    ) -> Option<&SkillLearn> {
        self.complete_entries(class_id)
            .into_iter()
            .find(|s| s.skill_id == skill_id && s.skill_level == skill_level)
    }

    /// What to do with skills whose required level is now above the character's level,
    /// after it lost a level. The result is sorted by skill id. `Some(level)` lowers the
    /// skill to that level, and `None` removes it. Skills outside the class tree stay as
    /// they are.
    ///
    /// A skill is only touched when the character is more than 9 levels below its required
    /// level. For Expertise, and for all skills if `strict` is set, there is no such
    /// margin.
    pub fn delevel_skill_changes(
        &self,
        class_id: i32,
        level: i32,
        known: &HashMap<i32, i32>,
        strict: bool,
    ) -> Vec<(i32, Option<i32>)> {
        let entries = self.complete_entries(class_id);
        if entries.is_empty() {
            return Vec::new();
        }
        let level_diff_of = |skill_id: i32| {
            if strict || skill_id == EXPERTISE_SKILL_ID {
                0
            } else {
                9
            }
        };
        let mut out = Vec::new();
        for (&skill_id, &skill_level) in known {
            // The hundreds of an enchanted skill's level are its enchant route.
            let base_level = skill_level % 100;
            let Some(learn) = entries
                .iter()
                .find(|s| s.skill_id == skill_id && s.skill_level == base_level)
            else {
                continue;
            };
            let level_diff = level_diff_of(skill_id);
            if level >= (learn.get_level - level_diff) {
                continue; // still within range — keep as is
            }
            // deacreaseSkillLevel: highest level of this skill still reachable.
            let mut next = -1;
            for s in entries.iter() {
                if s.skill_id == skill_id
                    && s.skill_level > next
                    && level >= (s.get_level - level_diff)
                {
                    next = s.skill_level;
                }
            }
            out.push((skill_id, (next != -1).then_some(next)));
        }
        out.sort_by_key(|&(id, _)| id);
        out
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self {
            trees: HashMap::new(),
            parents: HashMap::new(),
            common: Vec::new(),
            hero_skills: Vec::new(),
            gm_skills: Vec::new(),
            gm_aura_skills: Vec::new(),
            noble_skills: Vec::new(),
            fishing: Vec::new(),
        }
    }

    pub fn fishing_skill(&self, skill_id: i32, skill_level: i32) -> Option<&FishingSkillLearn> {
        self.fishing
            .iter()
            .find(|f| f.skill_id == skill_id && f.skill_level == skill_level)
    }

    /// The fishing skills this race can learn now, in the order of the file: the next level
    /// of a known skill, or level 1 of an unknown one.
    pub fn available_fishing_skills(
        &self,
        race: Option<crate::enums::Race>,
        level: i32,
        known: &HashMap<i32, i32>,
    ) -> Vec<&FishingSkillLearn> {
        self.fishing
            .iter()
            .filter(|f| f.allows_race(race) && f.learned_by_npc && level >= f.get_level)
            .filter(|f| match known.get(&f.skill_id) {
                Some(&old) => old == f.skill_level - 1,
                None => f.skill_level == 1,
            })
            .collect()
    }

    /// The next character level at which the Fisherman has something new to teach, or 0 if
    /// there is none.
    pub fn min_level_for_new_fishing_skill(&self, level: i32) -> i32 {
        self.fishing
            .iter()
            .filter(|f| f.learned_by_npc && level < f.get_level)
            .map(|f| f.get_level)
            .min()
            .unwrap_or(0)
    }

    #[doc(hidden)]
    pub fn insert_fishing_for_test(&mut self, learn: FishingSkillLearn) {
        self.fishing.push(learn);
    }

    #[doc(hidden)]
    pub fn insert_for_test(&mut self, class_id: i32, learn: SkillLearn) {
        self.trees.entry(class_id).or_default().push(learn);
    }

    #[doc(hidden)]
    pub fn set_parent_for_test(&mut self, class_id: i32, parent_class_id: i32) {
        self.parents.insert(class_id, parent_class_id);
    }
}

/// Reads the class skills of one file. `out` gets the skills of each class, `parents` the
/// class before it, and `common` the skills of a tree without a class. Other kinds of trees
/// are skipped.
fn parse_tree(
    path: &std::path::Path,
    out: &mut HashMap<i32, Vec<SkillLearn>>,
    parents: &mut HashMap<i32, i32>,
    common: &mut Vec<SkillLearn>,
) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };
    let mut reader = Reader::from_str(&content);
    // The class of the current `<skillTree>`, or `None` for the skills of all classes.
    // `is_class_tree` is false for other kinds of trees.
    let mut current_class: Option<i32> = None;
    let mut is_class_tree = false;
    // The `<skill>` whose `<item>` tags are still being read. It is added at its end tag. A
    // `<skill …/>` without items is added at once.
    let mut pending: Option<SkillLearn> = None;
    loop {
        // A skill that needs a book has it as an `<item>` inside, so its tag has an end. A
        // skill without one has no end tag.
        let (e, self_closing) = match reader.read_event() {
            Ok(Event::Start(e)) => (e, false),
            Ok(Event::Empty(e)) => (e, true),
            Ok(Event::End(e)) => {
                if e.name().as_ref() == "skill"
                    && let Some(learn) = pending.take()
                {
                    push_learn(learn, current_class, out, common);
                }
                continue;
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => continue,
        };
        match e.name().as_ref() {
            "skillTree" => {
                is_class_tree = attr_str(&e, "type").as_deref() == Some("classSkillTree");
                current_class = attr_i32(&e, "classId");
                if let (Some(cid), Some(parent)) = (current_class, attr_i32(&e, "parentClassId"))
                    && cid > -1
                    && parent > -1
                    && parent != cid
                {
                    parents.entry(cid).or_insert(parent);
                }
            }
            "skill" if is_class_tree => {
                let skill_id = attr_i32(&e, "skillId").unwrap_or(-1);
                let skill_level = attr_i32(&e, "skillLevel").unwrap_or(0);
                let get_level = attr_i32(&e, "getLevel").unwrap_or(99);
                let level_up_sp = attr_i64(&e, "levelUpSp").unwrap_or(0);
                let name = attr_str(&e, "skillName").unwrap_or_default();
                let auto_get = attr_str(&e, "autoGet").as_deref() == Some("true")
                    || (get_level <= 1 && skill_level == 1);
                if skill_id > 0 {
                    let learn = SkillLearn {
                        skill_id,
                        skill_level,
                        name,
                        get_level,
                        level_up_sp,
                        auto_get,
                        required_items: Vec::new(),
                    };
                    if self_closing {
                        push_learn(learn, current_class, out, common);
                    } else {
                        pending = Some(learn);
                    }
                }
            }
            // An item belongs to the skill that is being read. Outside a skill it is
            // ignored.
            "item" if is_class_tree => {
                if let Some(learn) = pending.as_mut()
                    && let Some(item_id) = attr_i32(&e, "id")
                {
                    let count = attr_i64(&e, "count").unwrap_or(1);
                    learn.required_items.push((item_id, count));
                }
            }
            _ => {}
        }
    }
}

/// Adds a skill to its class, or to the skills of all classes if the tree has no `classId`.
fn push_learn(
    learn: SkillLearn,
    current_class: Option<i32>,
    out: &mut HashMap<i32, Vec<SkillLearn>>,
    common: &mut Vec<SkillLearn>,
) {
    match current_class {
        Some(class_id) => out.entry(class_id).or_default().push(learn),
        None => common.push(learn),
    }
}

/// Reads the fishing skills, in the order of the file.
fn parse_fishing_tree(path: &str) -> Vec<FishingSkillLearn> {
    let Ok(content) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out: Vec<FishingSkillLearn> = Vec::new();
    let mut in_race = false;
    for event in xml::events(&content) {
        match event {
            Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "skill" => {
                let id = attr_i32(&e, "skillId").unwrap_or(-1);
                if id > 0 {
                    out.push(FishingSkillLearn {
                        skill_id: id,
                        skill_level: attr_i32(&e, "skillLevel").unwrap_or(1),
                        get_level: attr_i32(&e, "getLevel").unwrap_or(0),
                        level_up_sp: attr_i64(&e, "levelUpSp").unwrap_or(0),
                        learned_by_npc: attr_str(&e, "learnedByNpc")
                            .is_some_and(|v| v.eq_ignore_ascii_case("true")),
                        races: Vec::new(),
                        required_items: Vec::new(),
                        pre_req_skills: Vec::new(),
                    });
                }
            }
            Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "item" => {
                if let Some(entry) = out.last_mut() {
                    entry.required_items.push((
                        attr_i32(&e, "id").unwrap_or(0),
                        attr_i64(&e, "count").unwrap_or(0),
                    ));
                }
            }
            Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "preRequisiteSkill" => {
                if let Some(entry) = out.last_mut() {
                    entry.pre_req_skills.push((
                        attr_i32(&e, "id").unwrap_or(0),
                        attr_i32(&e, "lvl").unwrap_or(0),
                    ));
                }
            }
            Event::Start(e) if e.name().as_ref() == "race" => in_race = true,
            Event::End(e) if e.name().as_ref() == "race" => in_race = false,
            Event::Text(t) if in_race => {
                if let Some(entry) = out.last_mut()
                    && let name = t.into_inner()
                    && let Some(race) = crate::enums::Race::from_name(name.trim())
                {
                    entry.races.push(race);
                }
            }
            _ => {}
        }
    }
    out
}

fn parse_hero_tree(path: &str) -> Vec<Skill> {
    let Ok(content) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for event in xml::events(&content) {
        match event {
            Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "skill" => {
                let id = attr_i32(&e, "skillId").unwrap_or(-1);
                let level = attr_i32(&e, "skillLevel").unwrap_or(1);
                if id > 0 {
                    out.push((id, level));
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::dist;
    use crate::enums::Race;

    fn learn(skill_id: i32, skill_level: i32, get_level: i32, level_up_sp: i64) -> SkillLearn {
        SkillLearn {
            skill_id,
            skill_level,
            name: String::new(),
            get_level,
            level_up_sp,
            auto_get: false,
            required_items: Vec::new(),
        }
    }

    /// Every effect, condition and target of a skill that a player can learn is known.
    #[test]
    fn learnable_skills_use_only_known_names() {
        let trees = dist::skill_trees();
        let skills = dist::skills();
        let learnable = trees.all_learnable_skill_ids();
        assert!(
            learnable.len() > 500,
            "sanity: the class trees should yield hundreds of ids, got {}",
            learnable.len()
        );

        let mut reachable: Vec<String> = Vec::new();
        for (label, map) in skills.gaps().categories() {
            for (name, ids) in map {
                let mut hit: Vec<i32> = ids
                    .iter()
                    .copied()
                    .filter(|id| learnable.contains(id))
                    .collect();
                hit.sort_unstable();
                if !hit.is_empty() {
                    reachable.push(format!("{label}/{name} {hit:?}"));
                }
            }
        }
        reachable.sort();
        assert_eq!(
            reachable,
            Vec::<String>::new(),
            "unknown names on learnable skills"
        );
    }

    /// Power Strike (3) belongs to the Human Fighter. No tree has the skill 8.
    #[test]
    fn is_skill_allowed_accepts_the_class_tree_and_refuses_what_no_tree_grants() {
        let trees = dist::skill_trees();
        let skills = dist::skills();
        let max = |id: i32| skills.max_level(id);

        assert!(
            trees.is_skill_allowed(0, Some(Race::Human), false, 3, 1, max(3)),
            "Power Strike is a Human Fighter class skill"
        );
        assert!(
            !trees.is_skill_allowed(0, Some(Race::Human), false, 1000, 1, max(1000)),
            "a skill no tree on this dist grants is refused"
        );
    }

    /// Expand Dwarven Craft (1368) is a fishing skill that only dwarves can have.
    #[test]
    fn is_skill_allowed_honours_the_race_scope_of_the_fishing_tree() {
        let trees = dist::skill_trees();
        let max = dist::skills().max_level(1368);
        assert!(
            trees.is_skill_allowed(53, Some(Race::Dwarf), false, 1368, 1, max),
            "a Dwarven Fighter may hold Expand Dwarven Craft"
        );
        assert!(
            !trees.is_skill_allowed(0, Some(Race::Human), false, 1368, 1, max),
            "a Human may not — the entry names DWARF"
        );
    }

    /// Expand Inventory and Expand Storage have no race, so every race can have them.
    #[test]
    fn is_skill_allowed_accepts_race_less_entries_for_everyone() {
        let trees = dist::skill_trees();
        let max = dist::skills().max_level(1369);
        for (class_id, race) in [(0, Race::Human), (53, Race::Dwarf), (18, Race::Elf)] {
            assert!(
                trees.is_skill_allowed(class_id, Some(race), false, 1369, 1, max),
                "{race:?} keeps the race-less fishing entry"
            );
        }
    }

    /// An enchanted skill is saved with a level above 100. It is allowed if the class can
    /// have the highest normal level.
    #[test]
    fn is_skill_allowed_clamps_an_enchanted_level_to_the_tree_maximum() {
        let trees = dist::skill_trees();
        let max = dist::skills().max_level(3);
        assert!(max > 1, "sanity: Power Strike has several levels");
        assert!(
            trees.is_skill_allowed(0, Some(Race::Human), false, 3, 101, max),
            "an enchanted Power Strike matches its max-level tree entry"
        );
    }

    /// Only a GM can have a skill of the GM tree.
    #[test]
    fn is_skill_allowed_lets_a_gm_keep_gm_tree_skills() {
        let trees = dist::skill_trees();
        let Some(&(gm_skill, level)) = trees.gm_skills(false).first() else {
            panic!("the GM tree should not be empty");
        };
        let max = dist::skills().max_level(gm_skill);
        assert!(trees.is_skill_allowed(0, Some(Race::Human), true, gm_skill, level, max));
        assert!(!trees.is_skill_allowed(0, Some(Race::Human), false, gm_skill, level, max));
    }

    /// The skills of heroes and nobles are never saved, so a saved one is wrong.
    #[test]
    fn hero_and_noble_skills_are_deliberately_not_allowed() {
        let trees = dist::skill_trees();
        let skills = dist::skills();
        for &(id, level) in trees.hero_skills().iter().chain(trees.noble_skills()) {
            assert!(
                !trees.is_skill_allowed(
                    0,
                    Some(Race::Human),
                    false,
                    id,
                    level,
                    skills.max_level(id)
                ),
                "{id}/{level} must not pass the check as a stored row"
            );
            assert!(
                trees.is_hero_or_noble_skill(id),
                "{id} must be recognised by the persistence filter instead"
            );
        }
    }

    #[test]
    fn available_skills_gates_by_level_and_next_skill_level_only() {
        let mut data = SkillTreeData::empty();
        data.insert_for_test(0, learn(91, 1, 5, 100));
        data.insert_for_test(0, learn(91, 2, 10, 200));
        data.insert_for_test(0, learn(3, 1, 5, 50));

        // The level is too low for everything.
        assert!(data.available_skills(0, 4, &HashMap::new()).is_empty());

        // Both skills at level 1. Level 2 of the second one needs a higher character level
        // and level 1 first.
        let known = HashMap::new();
        let mut ids: Vec<i32> = data
            .available_skills(0, 5, &known)
            .iter()
            .map(|s| s.skill_id)
            .collect();
        ids.sort();
        assert_eq!(ids, vec![3, 91]);

        // Skill 91 is known at level 1, and its next level needs character level 10. Skill
        // 3 is still unknown.
        let mut known = HashMap::new();
        known.insert(91, 1);
        let ids_at_5: Vec<i32> = data
            .available_skills(0, 5, &known)
            .iter()
            .map(|s| s.skill_id)
            .collect();
        assert_eq!(ids_at_5, vec![3]);
        let mut ids_at_10: Vec<i32> = data
            .available_skills(0, 10, &known)
            .iter()
            .map(|s| s.skill_id)
            .collect();
        ids_at_10.sort();
        assert_eq!(
            ids_at_10,
            vec![3, 91],
            "91's next level (getLevel=10) now shows up alongside still-unlearned 3"
        );
    }

    #[test]
    fn all_available_skills_returns_highest_reachable_level_per_skill() {
        let mut data = SkillTreeData::empty();
        data.insert_for_test(0, learn(91, 1, 5, 100));
        data.insert_for_test(0, learn(91, 2, 10, 200));
        data.insert_for_test(0, learn(91, 3, 20, 300));
        data.insert_for_test(0, learn(3, 1, 5, 50));
        let auto = SkillLearn {
            auto_get: true,
            ..learn(1000, 1, 1, 0)
        };
        data.insert_for_test(0, auto);

        // The level is only high enough for the automatic skill.
        let mut got: Vec<(i32, i32)> = data.all_available_skills(0, 1, &HashMap::new(), true, true);
        got.sort();
        assert_eq!(got, vec![(1000, 1)]);

        // At level 10, skill 91 goes directly to level 2.
        let mut got: Vec<(i32, i32)> =
            data.all_available_skills(0, 10, &HashMap::new(), true, true);
        got.sort();
        assert_eq!(got, vec![(3, 1), (91, 2), (1000, 1)]);

        // The character already knows skill 91 at level 2 and the automatic skill. Skill 3
        // is missing, and at level 20 also level 3 of skill 91.
        let mut known = HashMap::new();
        known.insert(91, 2);
        known.insert(1000, 1);
        let mut got: Vec<(i32, i32)> = data.all_available_skills(0, 20, &known, true, true);
        got.sort();
        assert_eq!(got, vec![(3, 1), (91, 3)]);
    }

    #[test]
    fn delevel_skill_changes_downgrades_or_removes_past_the_grace() {
        let mut data = SkillTreeData::empty();
        // Skill 91: level 1 @ getLevel 20, level 2 @ getLevel 40.
        data.insert_for_test(0, learn(91, 1, 20, 100));
        data.insert_for_test(0, learn(91, 2, 40, 200));
        // Expertise (239) is learned exactly at its level, never up to 9 levels earlier.
        data.insert_for_test(0, learn(EXPERTISE_SKILL_ID, 1, 20, 0));

        let known = |pairs: &[(i32, i32)]| pairs.iter().copied().collect::<HashMap<i32, i32>>();

        // The skill needs level 40, and the character is only 9 levels below it. The skill
        // stays.
        assert!(
            data.delevel_skill_changes(0, 31, &known(&[(91, 2)]), false)
                .is_empty()
        );

        // Below grace for level 2 (30 < 40-9) but still fine for level 1
        // (30 ≥ 20-9): downgrade 91 to level 1.
        assert_eq!(
            data.delevel_skill_changes(0, 30, &known(&[(91, 2)]), false),
            vec![(91, Some(1))]
        );

        // Below grace even for level 1 (10 < 20-9): remove 91 entirely.
        assert_eq!(
            data.delevel_skill_changes(0, 10, &known(&[(91, 2)]), false),
            vec![(91, None)]
        );

        // Expertise has no grace even in non-strict mode: at level 19 (< 20)
        // it's removed, even though a 9-level grace would have kept it.
        assert_eq!(
            data.delevel_skill_changes(0, 19, &known(&[(EXPERTISE_SKILL_ID, 1)]), false),
            vec![(EXPERTISE_SKILL_ID, None)]
        );
        assert!(
            data.delevel_skill_changes(0, 20, &known(&[(EXPERTISE_SKILL_ID, 1)]), false)
                .is_empty()
        );

        // A skill not in this class tree is left untouched.
        assert!(
            data.delevel_skill_changes(0, 1, &known(&[(777, 5)]), false)
                .is_empty()
        );
    }

    #[test]
    fn delevel_skill_changes_strict_matches_level_exactly() {
        let mut data = SkillTreeData::empty();
        // Skill 91: level 1 @ getLevel 20, level 2 @ getLevel 40.
        data.insert_for_test(0, learn(91, 1, 20, 100));
        data.insert_for_test(0, learn(91, 2, 40, 200));
        let known = |pairs: &[(i32, i32)]| pairs.iter().copied().collect::<HashMap<i32, i32>>();

        // Level 2 of skill 91 needs character level 40. At level 31 the strict check lowers
        // the skill to level 1. The normal check allows 9 levels less and keeps level 2.
        assert!(
            data.delevel_skill_changes(0, 31, &known(&[(91, 2)]), false)
                .is_empty()
        );
        assert_eq!(
            data.delevel_skill_changes(0, 31, &known(&[(91, 2)]), true),
            vec![(91, Some(1))]
        );

        // At level 19 even level 1 of the skill is too high, so it is removed.
        assert_eq!(
            data.delevel_skill_changes(0, 19, &known(&[(91, 2)]), true),
            vec![(91, None)]
        );

        // At level 40 the skill is allowed, so nothing changes.
        assert!(
            data.delevel_skill_changes(0, 40, &known(&[(91, 2)]), true)
                .is_empty()
        );

        // Real HumanMystic case that non-strict keeps but strict strips: Wind
        // Strike @ level 3 has getLevel 7; a level-1 char in strict mode
        // downgrades it to the highest reachable level (its autoGet level 1).
        data.insert_for_test(
            10,
            SkillLearn {
                auto_get: true,
                ..learn(1177, 1, 1, 0)
            },
        );
        data.insert_for_test(10, learn(1177, 2, 7, 240));
        data.insert_for_test(10, learn(1177, 3, 7, 240));
        assert!(
            data.delevel_skill_changes(10, 1, &known(&[(1177, 3)]), false)
                .is_empty()
        );
        assert_eq!(
            data.delevel_skill_changes(10, 1, &known(&[(1177, 3)]), true),
            vec![(1177, Some(1))]
        );
    }

    /// A class also has the skills of the classes before it and those for every class.
    #[test]
    fn complete_entries_walk_parents_and_common() {
        let mut data = SkillTreeData::empty();
        // Class 3 comes from class 1, which comes from class 0. There is also a skill for
        // all classes.
        data.insert_for_test(0, learn(10, 1, 5, 100)); // grandparent skill
        data.insert_for_test(1, learn(20, 1, 20, 100)); // parent skill
        data.insert_for_test(3, learn(30, 1, 40, 100)); // child skill
        data.set_parent_for_test(3, 1);
        data.set_parent_for_test(1, 0);
        data.common.push(learn(999, 1, 1, 0));

        let mut ids: Vec<i32> = data
            .all_available_skills(3, 40, &HashMap::new(), true, true)
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        ids.sort();
        assert_eq!(
            ids,
            vec![10, 20, 30, 999],
            "child reaches parent + grandparent + common skills"
        );

        // The parent (class 1) reaches only its own + grandparent + common, not
        // the child's skill 30.
        let mut pids: Vec<i32> = data
            .all_available_skills(1, 40, &HashMap::new(), true, true)
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        pids.sort();
        assert_eq!(pids, vec![10, 20, 999]);
    }

    /// Skills that cost a book and Divine Inspiration are only learned automatically when
    /// asked for.
    #[test]
    fn all_available_skills_gates_item_and_divine_inspiration() {
        let mut data = SkillTreeData::empty();
        data.insert_for_test(0, learn(50, 1, 5, 100)); // ordinary skill
        data.insert_for_test(
            0,
            SkillLearn {
                required_items: vec![(8618, 1)],
                ..learn(60, 1, 5, 100)
            },
        ); // book-gated
        data.insert_for_test(0, learn(DIVINE_INSPIRATION_SKILL_ID, 1, 5, 100)); // Divine Inspiration

        let ids = |items: bool, di: bool| {
            let mut v: Vec<i32> = data
                .all_available_skills(0, 40, &HashMap::new(), items, di)
                .into_iter()
                .map(|(id, _)| id)
                .collect();
            v.sort();
            v
        };
        // Dist config (both on): everything.
        assert_eq!(ids(true, true), vec![50, 60, DIVINE_INSPIRATION_SKILL_ID]);
        // Skill 60 costs a book and is left out. Divine Inspiration costs none in this
        // test, so only its own flag counts.
        assert_eq!(ids(false, true), vec![50, DIVINE_INSPIRATION_SKILL_ID]);
        // No Divine Inspiration: drop 1405.
        assert_eq!(ids(true, false), vec![50, 60]);
        // Neither: only the ordinary skill.
        assert_eq!(ids(false, false), vec![50]);
    }

    /// A Warlord (3) can learn its own Whirlwind (36), a skill of the classes before it,
    /// and Expertise (239).
    #[test]
    fn dist_warlord_inherits_ancestor_and_common_skills() {
        let data = dist::skill_trees();
        let warlord: HashMap<i32, i32> = data
            .all_available_skills(3, 80, &HashMap::new(), true, true)
            .into_iter()
            .collect();
        assert!(warlord.contains_key(&36), "Warlord's own Whirlwind (36)");
        assert!(
            warlord.contains_key(&239),
            "common Expertise (239) inherited by every class"
        );
        // Inheritance: the Human Fighter (0) ancestor tree is a subset reachable
        // through the parent chain, so Warlord strictly out-reaches it.
        let base: HashMap<i32, i32> = data
            .all_available_skills(0, 80, &HashMap::new(), true, true)
            .into_iter()
            .collect();
        assert!(
            base.keys().all(|id| warlord.contains_key(id)),
            "Warlord inherits every Human Fighter skill"
        );
        assert!(
            warlord.len() > base.len(),
            "Warlord adds its own tier on top ({} vs {})",
            warlord.len(),
            base.len()
        );
    }

    /// A new Human Mystic (10) gets the seven automatic skills for level 1, and not those
    /// for later levels.
    #[test]
    fn dist_initial_skills_are_the_level_one_auto_get_entries() {
        let mut got = dist::skill_trees().initial_skills(10);
        got.sort();
        assert_eq!(
            got,
            vec![
                (118, 1),
                (163, 1),
                (194, 1),
                (214, 1),
                (1177, 1),
                (1216, 1),
                (1322, 1)
            ]
        );
    }

    /// Each level of Divine Inspiration (1405) costs an Ancient Book. The first level of
    /// other skills costs a spellbook.
    #[test]
    fn dist_divine_inspiration_carries_its_ancient_books() {
        // The books, in skill-level order.
        const BOOKS: [i32; 4] = [8618, 8619, 8620, 8621];

        let data = dist::skill_trees();
        // Warlord (3) reaches Divine Inspiration through Human Fighter's tree.
        let mut di: Vec<&SkillLearn> = data
            .complete_entries(3)
            .into_iter()
            .filter(|s| s.skill_id == DIVINE_INSPIRATION_SKILL_ID)
            .collect();
        di.sort_by_key(|s| s.skill_level);
        assert_eq!(di.len(), 4, "Divine Inspiration levels 1-4");
        for (entry, book) in di.iter().zip(BOOKS) {
            assert_eq!(
                entry.required_items,
                vec![(book, 1)],
                "level {} wants its Ancient Book",
                entry.skill_level
            );
        }
        // Every class needs the book for Divine Inspiration.
        for class_id in 0..=118 {
            for entry in data.complete_entries(class_id) {
                if entry.skill_id == DIVINE_INSPIRATION_SKILL_ID {
                    assert!(
                        entry.requires_item(),
                        "class {class_id} DI {}",
                        entry.skill_level
                    );
                }
            }
        }

        // A Human Knight (4) needs a spellbook (1097) for level 1 of Drain Health (70), and
        // only SP for level 2.
        let drain: Vec<&SkillLearn> = data
            .complete_entries(4)
            .into_iter()
            .filter(|s| s.skill_id == 70)
            .collect();
        let level = |l: i32| {
            drain
                .iter()
                .find(|s| s.skill_level == l && s.get_level == 20)
        };
        assert_eq!(
            level(1).expect("Drain Health 1").required_items,
            vec![(1097, 1)]
        );
        assert!(level(2).expect("Drain Health 2").required_items.is_empty());
    }
}
