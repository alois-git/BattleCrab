//! Port of `data/xml/SkillTreeData` — the class skill trees driving character
//! creation (`initNewChar`), `RequestAcquireSkill`'s `CLASS` learn path, and
//! `Player.rewardSkills` / `checkPlayerSkills` on level and class change.
//!
//! The `classSkillTree` entries live in four directories keyed by class tier
//! (`StartingClass/`, `1stClass/`, `2ndClass/`, `3rdClass/`), each `<skillTree>`
//! carrying its `classId` and (for non-base classes) a `parentClassId`. Java's
//! `getCompleteClassSkillTree` walks that parent chain and unions in the
//! class-agnostic `Commons.xml` tree, so a Warlord (3 → Warrior 1 → Human
//! Fighter 0) reaches its own skills *and* every ancestor's plus the common
//! ones (Lucky, Expertise, …). [`SkillTreeData::complete_entries`] reproduces
//! that union; all the per-class queries below run through it.
//!
//! The only `<skill>` child present is `<item>` (a book required to learn some
//! 2nd/3rd-class skills) — parsed into [`SkillLearn::required_items`] (Java
//! `SkillLearn.getRequiredItems`), honored by the auto-learn gates
//! (`AutoLearnSkillsWithoutItems`, `AutoLearnDivineInspiration`), written into
//! `AcquireSkillList`, and verified + consumed by the manual learn path. In
//! these trees every `<item>` belongs to **Divine Inspiration** (1405, Ancient
//! Books 8618–8621); no `preReqSkill`, `learnedByFS`, or `removeSkill` entries
//! exist, so those Java code paths stay out of scope — every entry is gated by
//! `getLevel`/`levelUpSp` (plus the optional book) alone.

use std::collections::{HashMap, HashSet};

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_i64, attr_str};
use quick_xml::Reader;
use quick_xml::events::Event;
use tracing::info;

/// CT_0 keeps the trees under `stats/players/` (`SkillTreeData.load` →
/// `parseDatapackDirectory("data/stats/players/skillTrees/", true)`).
pub const SKILL_TREES_DIR: &str = "data/stats/players/skillTrees";
/// The per-tier subdirectories of `data/skillTrees` holding `classSkillTree`
/// files, most-derived last (order is irrelevant — each entry carries its own
/// `classId`/`parentClassId`).
const CLASS_TREE_SUBDIRS: [&str; 4] = ["StartingClass", "1stClass", "2ndClass", "3rdClass"];
/// The class-agnostic tree unioned into every class (Java `_commonSkillTree`).
/// Classic shipped one; **CT_0 ships no `classSkillTree` without a `classId`**,
/// so Java's common tree is empty there. The file is still probed so an
/// operator-added common tree is honoured exactly as Java's directory walk
/// would.
const COMMON_TREE_FILE: &str = "Commons.xml";
pub const HERO_SKILL_TREE_FILE: &str = "data/stats/players/skillTrees/heroSkillTree.xml";
pub const NOBLE_SKILL_TREE_FILE: &str = "data/stats/players/skillTrees/nobleSkillTree.xml";
pub const GM_SKILL_TREE_FILE: &str = "data/stats/players/skillTrees/gameMasterSkillTree.xml";
pub const GM_AURA_SKILL_TREE_FILE: &str =
    "data/stats/players/skillTrees/gameMasterAuraSkillTree.xml";
/// The fishing tree: what the Fisherman teaches (`RequestAcquireSkill`
/// `FISHING`), and part of `isSkillAllowed`'s allow-list.
pub const FISHING_SKILL_TREE_FILE: &str = "data/stats/players/skillTrees/fishingSkillTree.xml";

/// Java `CommonSkill.EXPERTISE` (239): the one skill `checkPlayerSkills`
/// verifies with no level grace — its level *is* the wearable grade, so it may
/// not outrank the character even by the usual 9 levels.
const EXPERTISE_SKILL_ID: i32 = 239;

/// Java `CommonSkill.DIVINE_INSPIRATION` (1405): an item-gated class skill the
/// auto-learn path withholds unless `AutoLearnDivineInspiration` is set, and
/// the one skill `DivineInspirationSpBookNeeded` can waive the book for.
pub const DIVINE_INSPIRATION_SKILL_ID: i32 = 1405;

/// A skill a character knows: `(skill_id, skill_level)`.
pub type Skill = (i32, i32);

/// One `<skill>` entry from a class tree (Java `SkillLearn`, trimmed to the
/// fields the `CLASS` learn path needs).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SkillLearn {
    pub skill_id: i32,
    pub skill_level: i32,
    pub name: String,
    /// Minimum character level to learn this entry (`getLevel` attribute).
    pub get_level: i32,
    /// SP cost (0 for autoGet skills, which are granted free at creation).
    pub level_up_sp: i64,
    pub auto_get: bool,
    /// The `<item id count/>` children — books learning this entry consumes
    /// (Java `SkillLearn.getRequiredItems`, an `ItemHolder` list). The
    /// `AutoLearnSkills` path skips entries with any, unless
    /// `AutoLearnSkillsWithoutItems`; the manual `RequestAcquireSkill` path
    /// lists them in `AcquireSkillList` and verifies + consumes them.
    pub required_items: Vec<(i32, i64)>,
}

impl SkillLearn {
    /// Whether learning this entry costs a book (Java
    /// `!getRequiredItems().isEmpty()`).
    pub fn requires_item(&self) -> bool {
        !self.required_items.is_empty()
    }
}

/// One `<skill>` entry of `fishingSkillTree.xml` (Java `SkillLearn`, the
/// fields the `FISHING` learn path reads). The tree holds no SP costs and no
/// prerequisite skills on this dist; `levelUpSp` is still read (default 0).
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
    /// Java's race filter: an entry naming races is for those races only.
    pub fn allows_race(&self, race: Option<crate::enums::Race>) -> bool {
        self.races.is_empty() || race.is_some_and(|r| self.races.contains(&r))
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SkillTreeData {
    /// Every `<skill>` entry per class id, in document order (Java
    /// `_classSkillTrees`). Holds only the class's *own* tier entries — the
    /// parent chain and common tree are merged on lookup by [`complete_entries`].
    trees: HashMap<i32, Vec<SkillLearn>>,
    /// `classId → parentClassId` from each `<skillTree parentClassId=…>` (Java
    /// `_parentClassMap`), walked by [`complete_entries`].
    parents: HashMap<i32, i32>,
    /// The class-agnostic tree unioned into every class (Java `_commonSkillTree`,
    /// from `Commons.xml`): Lucky, the Expertise grades, weapon masteries, …
    common: Vec<SkillLearn>,
    /// The hero skill tree (Java `getHeroSkillTree`) — a flat `(id, level)`
    /// list from `heroSkillTree.xml`, granted/removed by `//sethero`.
    hero_skills: Vec<Skill>,
    /// The noble skill tree (Java `getNobleSkillTree`) — 8 skills from
    /// `nobleSkillTree.xml` (Noblesse Blessing, the three Noblesse songs,
    /// Build Advanced Headquarters, …), granted/removed with nobless status.
    noble_skills: Vec<Skill>,
    /// `gameMasterSkillTree.xml` / `gameMasterAuraSkillTree.xml` — the GM
    /// convenience kits (Super Haste, the Master's Blessing buffs, and their
    /// party-wide aura twins), handed out at enter-world under
    /// `GMGiveSpecialSkills` / `GMGiveSpecialAuraSkills`.
    ///
    /// Flat lists like the hero/noble trees: Java's `addSkills` ignores every
    /// learn condition and grants outright.
    gm_skills: Vec<Skill>,
    gm_aura_skills: Vec<Skill>,
    /// `fishingSkillTree.xml` in document order (Java `_fishingSkillTree`):
    /// the Fisherman's skills, and the input to Java's
    /// `_skillsByRaceHashCodes` (entries that name races) and the race-less
    /// part of `_allSkillsHashCodes`.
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
        // `Commons.xml` is a `classSkillTree` with no `classId` → the common tree.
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

    /// Java `getCompleteClassSkillTree`: the class's own `<skill>` entries, then
    /// every ancestor's (following `parentClassId`), then the common tree —
    /// deduped by `(skill_id, skill_level)` so the most-derived definition wins
    /// (child before parent before common, matching Java's `putAll` layering
    /// where the earliest-inserted key survives an identical re-put). Returns
    /// borrowed entries so the per-class queries can filter without cloning.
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

    /// Java `SkillTreeData.getHeroSkillTree` — the `(skill_id, level)` list
    /// granted while a player holds hero status.
    pub fn hero_skills(&self) -> &[Skill] {
        &self.hero_skills
    }

    /// Every skill id some tree here can put on a character: the class trees,
    /// the common tree, and the hero and noble grants.
    ///
    /// Used by the boot-time skill-gap report to tell a parser gap that touches
    /// a skill a player can actually hold from one that only touches datapack
    /// content no Interlude tree references. **GM skills are excluded on
    /// purpose** — they are handed to staff by config rather than learned, so
    /// counting them would inflate "reachable" with skills no player holds.
    ///
    /// A boot-time approximation for a *log line*, not the parity gate:
    /// `coverage_census::datapack_skill_coverage_census` scans the
    /// `skillTrees/**` XML directly, deliberately not through these loaders, so
    /// that it cannot measure the port against itself.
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

    /// Java `SkillTreeData.addSkills(gm, auraSkills)` — the whole tree, no
    /// conditions.
    pub fn gm_skills(&self, aura: bool) -> &[Skill] {
        if aura {
            &self.gm_aura_skills
        } else {
            &self.gm_skills
        }
    }

    /// Java's `isSkillAllowed`, the whole allow-list.
    ///
    /// The question it answers is narrow and worth stating exactly: **may this
    /// `character_skills` row exist for this character?** Not "can they cast it",
    /// not "have they met the level" — those are other gates. A `false` here means
    /// the row could never have been produced legitimately.
    ///
    /// Java's seven arms, in order, and what each is on this dist:
    ///
    /// 1. `skill.isExcludedFromCheck()` — the datapack's own opt-out.
    /// 2. GM holding a GM-tree skill.
    /// 3. `_loading` — a reload guard with no counterpart here: the port's trees
    ///    are built once at boot, before any character loads.
    /// 4. The complete class tree (class chain ∪ commons).
    /// 5. The race-scoped fishing entries.
    /// 6. The race-less fishing/commons entries, plus the collect,
    ///    ability and alchemy trees — **none of which ship on this dist**, so 5
    ///    and 6 collapse onto the fishing tree plus the commons the
    ///    class tree already carries.
    /// 7. Transfer and race skills — `transferSkillTree`/`raceSkillTree` ship
    ///    nowhere in this datapack either, so both arms are vacuous.
    ///
    /// Java clamps the level to `SkillData.getMaxLevel(skillId)` before hashing,
    /// which is what lets an *enchanted* skill (level 100+) match its level-`max`
    /// tree entry. `max_skill_level` supplies that clamp.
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
        // Java splits these into two arrays — race-scoped entries are
        // matched against the player's race, race-less ones against
        // everyone — and both are consulted, so one predicate covers it.
        self.fishing.iter().any(|f| {
            f.skill_id == skill_id && f.skill_level == level && f.allows_race(race)
        })
    }

    /// Whether `skill_id` is a hero or noble grant — the two other trees Java
    /// hands out with `addSkill(skill, false)` (`Player.setHero` carries the
    /// comment *"Don't persist hero skills into database"* verbatim).
    ///
    /// Both are **derived state**: hero from the `heroes` table at enter-world,
    /// nobless from the character's `nobless` column at load. Persisting them
    /// as learned rows is not merely redundant, it is wrong in the direction
    /// that matters — a hero stripped of the crown while offline, or a nobless
    /// revoked, would keep the skills forever, because nothing re-derives a row
    /// that is already there.
    pub fn is_hero_or_noble_skill(&self, skill_id: i32) -> bool {
        self.hero_skills
            .iter()
            .chain(&self.noble_skills)
            .any(|(id, _)| *id == skill_id)
    }

    /// Whether `skill_id` came from a GM tree. Read by the persistence flush:
    /// Java grants these with `addSkill(skill, false)` — **not saved** — so a
    /// GM who logs in once must not carry Super Haste in `character_skills`
    /// forever, least of all after the config is turned back off. Same shape
    /// as the transform-skill filter that flush already has.
    pub fn is_gm_skill(&self, skill_id: i32) -> bool {
        self.gm_skills
            .iter()
            .chain(&self.gm_aura_skills)
            .any(|(id, _)| *id == skill_id)
    }

    /// The class this one advanced from (`ClassId.getParent`), if any.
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

    /// Java `SkillTreeData.getNobleSkillTree`.
    pub fn noble_skills(&self) -> &[Skill] {
        &self.noble_skills
    }

    /// The skills a freshly created character of `class_id` starts with
    /// (CT_0 `CharacterCreate` → `getAvailableSkills(player, class, false,
    /// true)` at level 1): autoGet entries the level-1 character has reached
    /// (`getLevel <= 1`), new skills only (`skillLevel == 1`). CT_0's starting
    /// trees also list higher-level autoGet entries (Create Common Item 1320
    /// from level 5, Expertise 239 from 20, …) that `rewardSkills` grants
    /// later, not at creation. Java also accepts a level-1 `learnedByNpc`
    /// entry here; CT_0's starting trees have none (every `getLevel="1"`
    /// entry is autoGet).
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

    /// Java `SkillTreeData.getAvailableSkills` narrowed to `AcquireSkillType.CLASS`:
    /// every entry whose `getLevel` the player has reached and whose
    /// `skillLevel` is exactly one past what they currently know (0 for an
    /// unknown skill, so `skillLevel == 1` is "new"). autoGet entries are
    /// already granted at creation, so they never reappear here once known.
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

    /// Java `Player.rewardSkills` → `getAvailableAutoGetSkills`: every autoGet
    /// entry reachable at `level`. The caller keeps only levels above what the
    /// player already knows.
    pub fn auto_get_skills(&self, class_id: i32, level: i32) -> Vec<&SkillLearn> {
        self.complete_entries(class_id)
            .into_iter()
            .filter(|s| s.auto_get && s.get_level <= level)
            .collect()
    }

    /// Java `SkillTreeData.getAllAvailableSkills` (the `AutoLearnSkills` path,
    /// `includeAutoGet=true`) narrowed to base-class trees, which carry no
    /// forgotten-scroll / removeSkills / required-item entries. For every skill
    /// in the class tree it returns the highest `skill_level` whose `get_level`
    /// the player has reached — but only when that beats what they already
    /// know. Java grants levels one at a time through a holder until it stops
    /// changing; since `get_level` rises with `skill_level`, taking the max
    /// reachable level per skill lands on the same final state in one pass.
    /// `include_required_items` (Java `AutoLearnSkillsWithoutItems`) keeps
    /// book-gated skills; `include_divine_inspiration` (Java
    /// `AutoLearnDivineInspiration`, or GM) keeps Divine Inspiration — both
    /// otherwise withheld from the free auto-learn grant.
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

    /// Java `SkillTreeData.getMinLevelForNewSkill(player, completeClassTree)`:
    /// the lowest `getLevel` above `level` among the entries a trainer teaches
    /// (`learnedByNpc`, which in the class trees is every entry that is not
    /// `autoGet`), 0 when there is none.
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

    /// Java `Player.checkPlayerSkills` + `deacreaseSkillLevel`: given the
    /// player's current `level` and the skills they `known` (id → level),
    /// decide the corrective action for every skill whose learn level the
    /// player has fallen below. Returns, sorted by skill id for determinism:
    /// `(skill_id, Some(new_level))` to downgrade to the highest still-reachable
    /// level, or `(skill_id, None)` to remove the skill (no reachable level
    /// remains). Skills absent from this class tree are left untouched (Java
    /// `getClassSkill` → null → skip).
    ///
    /// `strict` drops the 9-level grace Java normally applies (`StrictDelevel-
    /// SkillRemoval`): when true, every skill is matched level-exactly (the same
    /// no-grace rule Java always uses for Expertise); when false, the ordinary
    /// 9-level buffer applies (0 for Expertise).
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
            // Java keys the lookup on `getLevel() % 100` — enchanted skills
            // carry the enchant route in the hundreds digit.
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

    /// Java `getFishingSkill(id, lvl)`.
    pub fn fishing_skill(&self, skill_id: i32, skill_level: i32) -> Option<&FishingSkillLearn> {
        self.fishing
            .iter()
            .find(|f| f.skill_id == skill_id && f.skill_level == skill_level)
    }

    /// Java `getAvailableFishingSkills(player)`: the race's NPC-learned
    /// entries the level allows that are the next level of a known skill, or
    /// level 1 of an unknown one. Document order.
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

    /// Java `getMinLevelForNewSkill(player, getFishingSkillTree())`: the
    /// lowest `getLevel` above `level` among NPC-learned entries (any race),
    /// 0 when none.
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

/// Parse one `classSkillTree` file into `out` (per class), `parents`
/// (`classId → parentClassId`), and `common` (entries with no `classId`, i.e.
/// `Commons.xml`). Non-`classSkillTree` blocks (hero/noble/pledge/…) are
/// skipped — those live in their own Java maps outside the class tree.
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
    // The class the current `<skillTree>` applies to: `Some(id)` for a per-class
    // tree, `None` for the common tree; `is_class_tree` gates non-class blocks.
    let mut current_class: Option<i32> = None;
    let mut is_class_tree = false;
    // The `<skill …>` whose `<item>` children are still being read — Java's
    // parser fills each node's `ItemHolder` list before adding the `SkillLearn`,
    // so an entry with children is only pushed at its `</skill>`. `None` between
    // entries and for self-closing `<skill …/>`, which is pushed on sight.
    let mut pending: Option<SkillLearn> = None;
    loop {
        // `self_closing` distinguishes `<skill …/>` (no book) from
        // `<skill …>…</skill>` (an `<item>` requirement, the only child these
        // trees carry) — see the required-item note on `SkillLearn`.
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
                // Java `_parentClassMap`: record a real, distinct parent.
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
            // Java `<item id count/>` → `SkillLearn.addRequiredItem`. Attached to
            // the `<skill>` still being read; a stray `<item>` outside one is
            // ignored rather than mis-assigned.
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

/// File a finished `<skill>` entry under its `<skillTree classId=…>` — or the
/// common tree when the block carries no `classId` (`Commons.xml`).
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

/// Parse `heroSkillTree.xml` (Java `getHeroSkillTree`): a flat `<skill>` list.
/// `fishingSkillTree.xml` → [`FishingSkillLearn`]s, in document order.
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

    /// The boot gap report claims that of everything the skill parser drops,
    /// only a named set sits on a skill a player can actually learn. That claim
    /// is the whole point of the report, so it is asserted against the real
    /// dist rather than left to the log to state.
    ///
    /// On CT_0's datapack that set is **empty**: every effect, condition and
    /// scope a class or fishing tree reaches is ported. Anything that does
    /// appear must be on that list.
    ///
    /// A new name appearing here means a parser gap became reachable, which is
    /// exactly the moment someone should look — the count alone would not say
    /// which skill or why.
    #[test]
    fn only_the_recorded_gap_is_reachable_from_a_skill_tree() {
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
            "the set of parser gaps reachable from a skill tree changed"
        );
        for line in &reachable {
            let ids = line[line.find('[').unwrap() + 1..line.len() - 1]
                .split(", ")
                .map(|n| n.parse::<i32>().unwrap());
            for id in ids {
                assert!(
                    crate::data::skill_data::recorded_reason(id).is_some(),
                    "{line}: skill {id} is not on RECORDED_OUT_OF_SCOPE"
                );
            }
        }
    }

    /// `isSkillAllowed`, against the **real dist trees** rather than a
    /// fixture — the point of the check is what the shipped data does and does
    /// not contain, which a synthetic tree cannot tell you.
    ///
    /// Human Fighter (class 0) is the subject. `Power Strike` (3) is its own,
    /// and 8 is a made-up id no tree carries.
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

    /// The race arm. `Expand Dwarven Craft` (1368) is in the **fishing** tree
    /// — a tree this port never teaches — scoped `<race>DWARF</race>`.
    ///
    /// Two things fail without it: a Dwarf who legitimately holds the skill
    /// has it removed, and a Human who could not have it keeps it. Both are
    /// asserted, because a check that allows everything passes the first.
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

    /// The race-**less** arm of the same trees (Java's `_allSkillsHashCodes`):
    /// `Expand Storage`/`Expand Inventory` carry no `<race>`, so every race
    /// keeps them. Pinned separately from the scoped arm because collapsing
    /// the two — treating "no races listed" as "no race matches" — refuses
    /// every one of them, and that is the failure that eats real skills.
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

    /// Java clamps to `SkillData.getMaxLevel(id)` before matching, which is
    /// what lets an **enchanted** skill — stored at level 101+ — match the
    /// level-`max` tree entry it was enchanted from. Without the clamp every
    /// enchanted skill on the server fails the check at once.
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

    /// A GM holding a GM-tree skill is allowed outright (Java's second arm),
    /// and the same skill on a non-GM is not.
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

    /// **Hero and noble skills are in no allow-list arm at all**, and that is
    /// correct rather than an oversight: Java grants both with
    /// `addSkill(skill, false)` and never writes them to `character_skills`,
    /// so a row carrying one is exactly the garbage the check exists to find.
    ///
    /// Asserted because it is the most surprising thing about the function,
    /// and because it is only safe while the port re-derives both on the way
    /// in — see `is_hero_or_noble_skill` and `Player::from_char`.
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

        // Below the level gate: nothing learnable.
        assert!(data.available_skills(0, 4, &HashMap::new()).is_empty());

        // At the gate: both level-1 entries, not the level-2 (still gated by
        // its own getLevel *and* by not knowing level 1 yet).
        let known = HashMap::new();
        let mut ids: Vec<i32> = data
            .available_skills(0, 5, &known)
            .iter()
            .map(|s| s.skill_id)
            .collect();
        ids.sort();
        assert_eq!(ids, vec![3, 91]);

        // Already knowing skill 91 at level 1: level 5 no longer offers 91
        // level 1 again (would need level 10 for the next level); skill 3
        // (still unknown) stays available regardless.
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

        // Level below any gate: nothing but the level-1 autoGet skill.
        let mut got: Vec<(i32, i32)> = data.all_available_skills(0, 1, &HashMap::new(), true, true);
        got.sort();
        assert_eq!(got, vec![(1000, 1)]);

        // At level 10, skill 91 jumps straight to its level-2 max (not 1), plus
        // skill 3 and the autoGet — all in one pass (Java's holder loop).
        let mut got: Vec<(i32, i32)> =
            data.all_available_skills(0, 10, &HashMap::new(), true, true);
        got.sort();
        assert_eq!(got, vec![(3, 1), (91, 2), (1000, 1)]);

        // Already knowing 91 at level 2 and the autoGet: only the still-missing
        // skill 3, and — at level 20 — 91's level-3 upgrade.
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
        // Expertise (239): level 1 @ getLevel 20 — checked with no 9-lvl grace.
        data.insert_for_test(0, learn(EXPERTISE_SKILL_ID, 1, 20, 0));

        let known = |pairs: &[(i32, i32)]| pairs.iter().copied().collect::<HashMap<i32, i32>>();

        // Non-strict (Java-faithful) 9-level grace below.
        // Within the grace (skill-2 getLevel 40, level 31 ≥ 40-9): keep.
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

        // Strict mode drops the 9-level grace: at level 31, skill 91 @ level 2
        // (getLevel 40) is out of range (31 < 40), so it downgrades to level 1
        // (31 ≥ 20) — where non-strict keeps it (31 ≥ 40 − 9).
        assert!(
            data.delevel_skill_changes(0, 31, &known(&[(91, 2)]), false)
                .is_empty()
        );
        assert_eq!(
            data.delevel_skill_changes(0, 31, &known(&[(91, 2)]), true),
            vec![(91, Some(1))]
        );

        // At level 19 (< 20) even level 1 is out of range → removed.
        assert_eq!(
            data.delevel_skill_changes(0, 19, &known(&[(91, 2)]), true),
            vec![(91, None)]
        );

        // At level 40 the skill is exactly in range → no change.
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

    /// `complete_entries` (Java `getCompleteClassSkillTree`) unions the class's
    /// own tree with every ancestor's (via `parentClassId`) and the common tree,
    /// so a query on a derived class reaches inherited + common skills.
    #[test]
    fn complete_entries_walk_parents_and_common() {
        let mut data = SkillTreeData::empty();
        // 3 (child) → 1 (parent) → 0 (grandparent); plus a common skill.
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

    /// The auto-learn path (`all_available_skills`) withholds book-gated skills
    /// unless `include_required_items`, and Divine Inspiration (1405) unless
    /// `include_divine_inspiration` — matching Java's `giveAvailableSkills` gates.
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
        // No required items: drop the book-gated 60 (DI is also item-gated in the
        // real data, but here 1405 has no item child, so its own flag governs).
        assert_eq!(ids(false, true), vec![50, DIVINE_INSPIRATION_SKILL_ID]);
        // No Divine Inspiration: drop 1405.
        assert_eq!(ids(true, false), vec![50, 60]);
        // Neither: only the ordinary skill.
        assert_eq!(ids(false, false), vec![50]);
    }

    /// Against the real datapack: a 2nd-class Warlord (3) inherits its Warrior
    /// (1) / Human Fighter (0) ancestors and the common tree, so it can learn
    /// its own Whirlwind (36), an ancestor skill, and the common Expertise (239).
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

    /// Against the real datapack: a new Human Mystic (10) starts with exactly
    /// the seven `getLevel="1"` autoGet entries of CT_0's
    /// `StartingClass/HumanMystic.xml` — not the later autoGet entries in the
    /// same file (Create Common Item 1320 from level 5, Expertise 239 from 20),
    /// which CT_0 `CharacterCreate`'s level-1 `getAvailableSkills` excludes.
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

    /// Against the real datapack: the `<item>` children parse into
    /// `required_items`. CT_0 declares Divine Inspiration (1405) in every
    /// `StartingClass` tree, one Ancient Book per skill level; and unlike
    /// Classic, Interlude class skills cost **spellbooks** too — the first
    /// level of a skill carries its book (CT_0 `RequestAcquireSkill` takes
    /// them unconditionally; only Divine Inspiration has a config waiver).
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
        // No class reaches a book-less Divine Inspiration on CT_0.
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

        // A spellbook: Human Knight (4) learns Drain Health (70) level 1 for
        // Spellbook: Drain Health (1097), level 2 for SP alone
        // (CT_0 skillTrees/1stClass/HumanKnight.xml).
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
