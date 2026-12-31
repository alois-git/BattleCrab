//! The skills (`data/stats/skills/*.xml`).
//!
//! A value of a skill is either one number for all levels (`<castRange>40</castRange>`) or
//! a table with one row for each level (`<mpConsume><value
//! level="1">4</value>…</mpConsume>`). The parameters of effects and conditions work the
//! same way.
//!
//! - `parse` reads the XML into the `Parsed*` types of this file.
//! - `build` makes the finished `Skill` for one level from them.
//! - `crates/tools/tests/coverage_census.rs` checks that the server knows all effects of
//!   the skills that players can get.

use std::cell::RefCell;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use tracing::info;

use crate::model::skill::Skill;
use crate::model::skill::condition::SkillCondition;
use crate::model::skill::effects::RestorationGroup;
use crate::model::skill::target::OperateType;
use crate::model::stats::Stat;

mod build;
pub(crate) mod parse;

pub(crate) use build::build_skill;

pub(crate) use parse::parse_str;

pub(crate) use crate::data::xml::attr_i32;

pub const SKILLS_DIR: &str = "data/stats/skills";

/// How many ticks fear lasts. A feared creature runs again every 2 seconds, as on the
/// official C4 server.
pub(crate) const FEAR_TICKS: i32 = 3;

/// The stat that an effect name stands for. Skills and the options of augmented weapons use
/// the same names.
pub fn stat_for_effect_name(name: &str) -> Option<Stat> {
    EFFECT_REGISTRY
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, s)| *s)
}

pub(crate) const EFFECT_REGISTRY: &[(&str, Stat)] = &[
    ("PhysicalDefence", Stat::PhysicalDefence),
    ("MagicalDefence", Stat::MagicalDefence),
    ("PhysicalAttackSpeed", Stat::PhysicalAttackSpeed),
    ("MagicalAttackSpeed", Stat::MagicAttackSpeed),
    ("CriticalRate", Stat::CriticalRate),
    ("PhysicalEvasion", Stat::EvasionRate),
    ("Accuracy", Stat::AccuracyCombat),
    ("MaxHp", Stat::MaxHp),
    ("MaxMp", Stat::MaxMp),
    ("MaxCp", Stat::MaxCp),
    ("HpRegen", Stat::RegenerateHpRate),
    ("MpRegen", Stat::RegenerateMpRate),
    ("CpRegen", Stat::RegenerateCpRate),
    ("Breath", Stat::Breath),
];

/// The names that the server does not know, with the skills that use them.
pub type GapMap = BTreeMap<String, BTreeSet<i32>>;

/// The names in the skill data that the parser does not know, and the skills using them.
///
/// Such a skill still loads and can be cast, but this part of it does nothing. The server
/// logs these names at boot, and `coverage_census.rs` in the `tools` crate fails if a skill
/// that a player can get uses one.
#[derive(Default, Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SkillGaps {
    /// Effects with an unknown name, or with a parameter that is not supported, such as
    /// `Escape` with an unknown `escapeType`.
    pub effects: GapMap,
    /// Effects in a block that the server does not know, as `"<block>/<effect name>"`.
    pub effect_scopes: GapMap,
    /// `<condition name>`s under `<conditions>`, `<targetConditions>` or
    /// `<passiveConditions>`, keyed `"<block>/<name>"`. Everything except
    /// `conditions/OpExistNpc` is unenforced today.
    pub conditions: GapMap,
    /// `<targetType>` values that fell to [`TargetType::Other`].
    pub target_types: GapMap,
    /// `<affectScope>` values that fell to [`AffectScope::Other`].
    pub affect_scopes: GapMap,
    /// `<affectObject>` values that fell to [`AffectObject::Other`].
    pub affect_objects: GapMap,
    /// `<operateType>` values that fell to [`OperateType::Other`].
    pub operate_types: GapMap,
}

impl SkillGaps {
    /// This runs very often while loading, so the key is only copied when the name is new.
    fn record(map: &mut GapMap, name: &str, skill_id: i32) {
        if let Some(ids) = map.get_mut(name) {
            ids.insert(skill_id);
        } else {
            map.insert(name.to_owned(), BTreeSet::from([skill_id]));
        }
    }

    /// The seven categories as `(label, map)`, in report order.
    pub fn categories(&self) -> [(&'static str, &GapMap); 7] {
        [
            ("effect", &self.effects),
            ("effect-scope", &self.effect_scopes),
            ("condition", &self.conditions),
            ("targetType", &self.target_types),
            ("affectScope", &self.affect_scopes),
            ("affectObject", &self.affect_objects),
            ("operateType", &self.operate_types),
        ]
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SkillData {
    skills: HashMap<(i32, i32), Skill>,
    /// The enchanted skills by `(id, level, sub_level)`.
    enchanted: HashMap<(i32, i32, i32), Skill>,
    /// The enchant routes of a skill by `(id, level)`, as ranges of sub levels. Without
    /// any, the skill cannot be enchanted.
    routes: HashMap<(i32, i32), Vec<(i32, i32)>>,
    /// The names of the skills by id. All levels share one.
    names: HashMap<i32, String>,
    /// What was not understood while reading, see [`SkillGaps`].
    gaps: SkillGaps,
}

/// The maps one parse pass fills (skills + enchanted variants + routes + the
/// per-id names), plus the coverage record of everything it had to drop.
#[derive(Default)]
pub(crate) struct ParsedSkills {
    pub(crate) skills: HashMap<(i32, i32), Skill>,
    pub(crate) enchanted: HashMap<(i32, i32, i32), Skill>,
    pub(crate) routes: HashMap<(i32, i32), Vec<(i32, i32)>>,
    pub(crate) names: HashMap<i32, String>,
    /// A `RefCell`, because the closure that builds each block of effects adds to it.
    pub(crate) gaps: RefCell<SkillGaps>,
}

impl SkillData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        Self::load_from_with(file_path, true)
    }

    /// Loads all skills. With `custom` it also reads `stats/skills/custom/`, which contains
    /// for example Ghost Walking (100000), the protection after spawning in the TvT event.
    pub fn load_from_with(file_path: &str, custom: bool) -> Self {
        let mut out = ParsedSkills::default();
        let mut dirs = vec![format!("{file_path}{SKILLS_DIR}")];
        if custom {
            dirs.push(format!("{file_path}{SKILLS_DIR}/custom"));
        }
        // The custom folder comes second, so its skills win. The files in each folder are
        // sorted, so the result is always the same.
        for d in dirs {
            for path in crate::data::xml::xml_files_in(&d) {
                parse_file(&path, &mut out);
            }
        }
        info!(
            "SkillData: Loaded {} skill levels (+{} enchanted variants, {} enchantable).",
            out.skills.len(),
            out.enchanted.len(),
            out.routes.len()
        );
        // The gaps are not logged here. The skill trees are needed to tell whether a player
        // can learn the skill, and `GameData::load` logs them once those are loaded.
        let gaps = out.gaps.into_inner();
        Self {
            skills: out.skills,
            enchanted: out.enchanted,
            routes: out.routes,
            names: out.names,
            gaps,
        }
    }

    /// The name of the skill, such as "Wind Strike".
    pub fn name(&self, id: i32) -> Option<&str> {
        self.names.get(&id).map(String::as_str)
    }

    /// What was not understood while reading.
    pub fn gaps(&self) -> &SkillGaps {
        &self.gaps
    }

    pub fn get(&self, id: i32, level: i32) -> Option<&Skill> {
        self.skills.get(&(id, level))
    }

    /// The skill at an enchant sub-level (`sub <= 0` = the plain skill).
    pub fn get_enchanted(&self, id: i32, level: i32, sub: i32) -> Option<&Skill> {
        if sub <= 0 {
            self.get(id, level)
        } else {
            self.enchanted.get(&(id, level, sub))
        }
    }

    /// The enchant routes of this skill level, as the first and last sub level. Empty if it
    /// cannot be enchanted.
    pub fn enchant_routes(&self, id: i32, level: i32) -> &[(i32, i32)] {
        self.routes
            .get(&(id, level))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// The highest level of the skill, or 0 if it is unknown.
    pub fn max_level(&self, id: i32) -> i32 {
        self.skills
            .keys()
            .filter(|(sid, _)| *sid == id)
            .map(|(_, lvl)| *lvl)
            .max()
            .unwrap_or(0)
    }

    /// The highest level that is not an enchanted one, or 0 if the skill is unknown.
    pub fn max_plain_level(&self, id: i32) -> i32 {
        const FIRST_ENCHANTED_LEVEL: i32 = 101;
        (1..FIRST_ENCHANTED_LEVEL)
            .rev()
            .find(|&level| self.skills.contains_key(&(id, level)))
            .unwrap_or(0)
    }

    /// The buffs of players whose name contains the text, sorted by name. Upper and lower
    /// case make no difference. If one has exactly this name, it is the only one.
    pub fn player_buffs_named(&self, text: &str) -> Vec<i32> {
        const FIRST_NPC_SKILL: i32 = 4000;
        let text = text.to_lowercase();
        let mut found: Vec<(String, i32)> = self
            .skills
            .values()
            .filter(|s| s.id < FIRST_NPC_SKILL && s.level == 1)
            .filter(|s| s.is_continuous && !s.is_debuff)
            .map(|s| (s.name.to_lowercase(), s.id))
            .filter(|(name, _)| name.contains(&text))
            .collect();
        found.sort();
        if let Some((_, id)) = found.iter().find(|(name, _)| *name == text) {
            return vec![*id];
        }
        found.into_iter().map(|(_, id)| id).collect()
    }

    /// Applies `SkillDurationList`, if `EnableModifySkillDuration` is on. The value in the
    /// list replaces the duration of the skill. For levels from 100 to 140 it is added
    /// instead. Toggles are left alone. This runs once at boot.
    pub fn apply_skill_duration_list(&mut self, list: &HashMap<i32, i32>) {
        if list.is_empty() {
            return;
        }
        for skill in self.skills.values_mut() {
            if skill.operate_type == OperateType::Toggle {
                continue;
            }
            if let Some(&secs) = list.get(&skill.id) {
                if skill.level < 100 || skill.level > 140 {
                    skill.abnormal_time = secs;
                } else {
                    skill.abnormal_time += secs;
                }
            }
        }
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self {
            skills: HashMap::new(),
            enchanted: HashMap::new(),
            routes: HashMap::new(),
            names: HashMap::new(),
            gaps: SkillGaps::default(),
        }
    }

    #[doc(hidden)]
    pub fn insert_for_test(&mut self, skill: Skill) {
        self.skills.insert((skill.id, skill.level), skill);
    }

    #[doc(hidden)]
    pub fn insert_name_for_test(&mut self, id: i32, name: &str) {
        self.names.insert(id, name.to_string());
    }

    #[doc(hidden)]
    pub fn insert_enchanted_for_test(&mut self, skill: Skill) {
        self.enchanted
            .insert((skill.id, skill.level, skill.sub_level), skill);
    }

    #[doc(hidden)]
    pub fn insert_route_for_test(&mut self, id: i32, level: i32, range: (i32, i32)) {
        self.routes.entry((id, level)).or_default().push(range);
    }
}

/// A field's per-level values, keyed by level; `0` is the "applies to every
/// level" sentinel used for bare scalars.
pub(crate) type LeveledValues = HashMap<String, HashMap<i32, String>>;

/// Look up `field` at `level`, falling back to the scalar (level 0) entry.
pub(crate) fn value_at<'a>(values: &'a LeveledValues, field: &str, level: i32) -> Option<&'a str> {
    let table = values.get(field)?;
    table
        .get(&level)
        .or_else(|| table.get(&0))
        .map(String::as_str)
}

fn parse_file(path: &std::path::Path, out: &mut ParsedSkills) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };
    parse_str(&content, out);
}

/// The levels for which an `<effect>` counts, as from, to, from sub level, to sub level.
/// `level` stands for both `fromLevel` and `toLevel`, and `subLevel` for both sub levels.
pub(crate) fn effect_level_attrs(
    e: &quick_xml::events::BytesStart,
) -> (Option<i32>, Option<i32>, Option<i32>, Option<i32>) {
    let level = attr_i32(e, "level");
    let sub_level = attr_i32(e, "subLevel");
    (
        attr_i32(e, "fromLevel").or(level),
        attr_i32(e, "toLevel").or(level),
        attr_i32(e, "fromSubLevel").or(sub_level),
        attr_i32(e, "toSubLevel").or(sub_level),
    )
}

/// A `<value>` for a range of levels. Its formula can use `base`, `index` and `subIndex`,
/// so it is only calculated at the end, for each level.
#[derive(Debug, Clone)]
pub(crate) struct RangedRow {
    from_level: i32,
    to_level: i32,
    /// 0 for a plain per-level row; ≥ 1001 for an enchant-route row.
    from_sub: i32,
    to_sub: i32,
    text: String,
}

/// The range of levels of a `<value>`, or `None` if it has only one level. Without
/// `fromLevel` it starts at 1, and without `toLevel` it has no end.
pub(crate) fn ranged_bounds(e: &quick_xml::events::BytesStart) -> Option<RangedRow> {
    let from_level = attr_i32(e, "fromLevel");
    let from_sub = attr_i32(e, "fromSubLevel");
    if from_level.is_none() && from_sub.is_none() {
        return None;
    }
    Some(RangedRow {
        from_level: from_level.unwrap_or(1),
        to_level: attr_i32(e, "toLevel").unwrap_or(i32::MAX),
        from_sub: from_sub.unwrap_or(0),
        to_sub: attr_i32(e, "toSubLevel").or(from_sub).unwrap_or(0),
        text: String::new(),
    })
}

/// Reports a condition that the server does not know, as `"<block>/<name>"`. Only called
/// when [`build_condition`] returned `None`, so the condition will not be checked.
pub(crate) fn record_unported_condition(gaps: &mut SkillGaps, c: &ParsedCondition, skill_id: i32) {
    let block = match c.scope {
        CondScope::General => "conditions",
        CondScope::Target => "targetConditions",
        CondScope::Passive => "passiveConditions",
    };
    SkillGaps::record(
        &mut gaps.conditions,
        &format!("{block}/{}", c.name),
        skill_id,
    );
}

/// Reports an effect in a block that the server does not know. The effect itself may be
/// known, so this is separate from [`SkillGaps::effects`].
pub(crate) fn record_dropped_scope(
    gaps: &mut SkillGaps,
    block: &str,
    name: Option<&str>,
    skill_id: i32,
) {
    let Some(name) = name else { return };
    SkillGaps::record(
        &mut gaps.effect_scopes,
        &format!("{block}/{name}"),
        skill_id,
    );
}

/// The block that an effect is in.
///
/// - `Start`: applied when the cast starts.
/// - `Channeling`: applied on every tick of a channeled skill.
/// - `End`: applied when the buff ends. Anchor (1170) first holds the target and then
///   paralyzes it with skill 6091.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EffectScope {
    General,
    SelfScope,
    Pve,
    Pvp,
    Channeling,
    End,
    Start,
    Other,
}

impl EffectScope {
    fn from_xml(node: &str) -> Self {
        match node {
            "effects" => Self::General,
            "selfEffects" => Self::SelfScope,
            "pveEffects" => Self::Pve,
            "pvpEffects" => Self::Pvp,
            "channelingEffects" => Self::Channeling,
            "endEffects" => Self::End,
            "startEffects" => Self::Start,
            _ => Self::Other,
        }
    }
}

/// The block that a condition is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CondScope {
    General,
    Target,
    Passive,
}

impl CondScope {
    fn from_xml(node: &str) -> Option<Self> {
        match node {
            "conditions" => Some(Self::General),
            "targetConditions" => Some(Self::Target),
            "passiveConditions" => Some(Self::Passive),
            _ => None,
        }
    }
}

/// One `<condition>`. Like an effect, it can have a table with one row for each level, or
/// rows for a range of levels.
#[derive(Clone)]
pub(crate) struct ParsedCondition {
    scope: CondScope,
    name: String,
    params: LeveledValues,
    sub_params: HashMap<String, Vec<RangedRow>>,
    /// Parameters that are lists, such as `<weaponType><item>DUAL</item>…`. They are the
    /// same for all levels.
    lists: HashMap<String, Vec<String>>,
}

/// One `<effect>` before its values are chosen for one level.
#[derive(Clone)]
pub(crate) struct ParsedEffect {
    scope: EffectScope,
    name: String,
    params: LeveledValues,
    /// Ranged `<value>` rows inside this effect's params, resolved per
    /// (level, sub) at finalize.
    sub_params: HashMap<String, Vec<RangedRow>>,
    mode: String,
    groups: Vec<RestorationGroup>,
    armor_condition: u8,
    weapon_condition: u32,
    /// The levels for which the effect counts. `level="3"` means only level 3.
    from_level: Option<i32>,
    to_level: Option<i32>,
    /// The sub levels for which the effect counts. They stand for the steps of an enchanted
    /// skill, and 0 is the normal skill.
    from_sub_level: Option<i32>,
    to_sub_level: Option<i32>,
}

impl ParsedEffect {
    /// Whether the effect counts at this level and sub level. Without any range it always
    /// does. `sub` is 0 for a skill that is not enchanted, so effects of an enchant route
    /// do not count for it.
    fn applies_at(&self, level: i32, sub: i32) -> bool {
        let sub_level: i32 = sub;
        let level_ok = match (self.from_level, self.to_level) {
            (None, None) => true,
            (from, to) => from.is_none_or(|f| f <= level) && to.is_none_or(|t| t >= level),
        };
        let sub_ok = match (self.from_sub_level, self.to_sub_level) {
            (None, None) => true,
            (from, to) => from.is_none_or(|f| f <= sub_level) && to.is_none_or(|t| t >= sub_level),
        };
        level_ok && sub_ok
    }
}

pub(crate) fn finalize_skill(
    id: i32,
    name: &str,
    to_level: i32,
    values: &LeveledValues,
    effects: &[ParsedEffect],
    field_rows: &HashMap<String, Vec<RangedRow>>,
    conditions: &[ParsedCondition],
    out: &mut ParsedSkills,
) {
    if id < 0 {
        return;
    }
    if !name.is_empty() {
        out.names.insert(id, name.to_string());
    }
    for level in 1..=to_level {
        // The plain (sub 0) skill: ranged level rows resolved, sub rows inert.
        let vals = patched_values(values, field_rows, level, 0);
        let effs = patched_effects(effects, level, 0);
        out.skills.insert(
            (id, level),
            build_skill(id, name, level, 0, &vals, &effs, conditions, &out.gaps),
        );

        // One skill for each enchant step.
        for (from_sub, to_sub) in declared_sub_ranges(field_rows, effects, level) {
            out.routes
                .entry((id, level))
                .or_default()
                .push((from_sub, to_sub));
            for sub in from_sub..=to_sub {
                let vals = patched_values(values, field_rows, level, sub);
                let effs =
                    drop_enchant_overridden(patched_effects(effects, level, sub), level, sub);
                out.enchanted.insert(
                    (id, level, sub),
                    build_skill(id, name, level, sub, &vals, &effs, conditions, &out.gaps),
                );
            }
        }
    }
}

/// The values of a skill at one level and sub level. The rows for ranges of levels come
/// first. For an enchanted skill (`sub > 0`), the rows of its route follow.
///
/// In an expression, `base` is the value before the row is applied. `index` and `subIndex`
/// count from 1 at the start of the row's range.
fn patched_values(
    values: &LeveledValues,
    field_rows: &HashMap<String, Vec<RangedRow>>,
    level: i32,
    sub: i32,
) -> LeveledValues {
    if field_rows.is_empty() {
        return values.clone();
    }
    let mut out = values.clone();
    apply_ranged_rows(&mut out, field_rows, level, sub);
    out
}

/// Applies the rows for ranges of levels, and then for `sub > 0` those of the enchant
/// route. Each row sees the values that the earlier ones wrote.
fn apply_ranged_rows(
    out: &mut LeveledValues,
    rows_by_field: &HashMap<String, Vec<RangedRow>>,
    level: i32,
    sub: i32,
) {
    for pass_sub in [false, true] {
        if pass_sub && sub == 0 {
            break;
        }
        for (field, rows) in rows_by_field {
            for r in rows {
                let is_sub_row = r.from_sub > 0;
                if is_sub_row != pass_sub || !(r.from_level <= level && level <= r.to_level) {
                    continue;
                }
                if is_sub_row && !(r.from_sub <= sub && sub <= r.to_sub) {
                    continue;
                }
                if let Some(resolved) = resolve_row(out, field, r, level, sub) {
                    out.entry(field.clone())
                        .or_default()
                        .insert(level, resolved);
                }
            }
        }
    }
}

/// The value of one row. An expression in `{…}` is calculated, and one that fails gives
/// `None`. Other text stays as it is.
fn resolve_row(
    current: &LeveledValues,
    field: &str,
    r: &RangedRow,
    level: i32,
    sub: i32,
) -> Option<String> {
    let text = r.text.trim();
    if !text.starts_with('{') {
        return Some(text.to_string());
    }
    let vars = crate::data::skill_expr::ExprVars {
        base: value_at(current, field, level).and_then(|v| v.parse().ok()),
        index: (level - r.from_level + 1) as f64,
        sub_index: if r.from_sub > 0 {
            (sub - r.from_sub + 1) as f64
        } else {
            0.0
        },
    };
    crate::data::skill_expr::eval_braced(text, vars).map(fmt_num)
}

/// Writes whole numbers without a decimal point (`214`), so that they can be read as `i32`
/// or `f64`.
fn fmt_num(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        v.to_string()
    }
}

/// The same two-pass resolution over each effect's ranged param rows.
fn patched_effects(effects: &[ParsedEffect], level: i32, sub: i32) -> Vec<ParsedEffect> {
    effects
        .iter()
        .map(|e| {
            if e.sub_params.is_empty() {
                return e.clone();
            }
            let mut out = e.clone();
            apply_ranged_rows(&mut out.params, &e.sub_params, level, sub);
            out
        })
        .collect()
}

/// The enchant route of a sub level. The two routes are numbered 101 to 130 and 141 to 170.
/// Sub levels from 1001 on are also accepted, with one route per thousand.
fn enchant_route_bucket(sub: i32) -> i32 {
    if sub >= 1000 {
        sub / 1000
    } else {
        // 101 to 140 give 1000, and 141 to 180 give 1001.
        1000 + (sub - 101).div_euclid(40)
    }
}

/// Removes the effects that an enchanted skill replaces. `Summon`, `SummonCubic` with the
/// same cubic and `StatModify` with the same stat only count once, because the enchanted
/// row already has the final value. All other effects keep both rows.
fn drop_enchant_overridden(effects: Vec<ParsedEffect>, level: i32, sub: i32) -> Vec<ParsedEffect> {
    if sub <= 0 {
        return effects;
    }
    let is_ranged = |e: &ParsedEffect| e.from_sub_level.is_some() || e.to_sub_level.is_some();
    let param =
        |e: &ParsedEffect, key: &str| value_at(&e.params, key, level).map(str::to_ascii_lowercase);
    let replaced = |current: &ParsedEffect, candidate: &ParsedEffect| {
        if !current.name.eq_ignore_ascii_case(&candidate.name) {
            return false;
        }
        match current.name.to_ascii_lowercase().as_str() {
            "summon" => true,
            "summoncubic" => {
                let (a, b) = (param(current, "cubicId"), param(candidate, "cubicId"));
                a.is_some() && a == b
            }
            "statmodify" => {
                let (a, b) = (param(current, "stat"), param(candidate, "stat"));
                a.is_some() && a == b
            }
            _ => false,
        }
    };
    let keep: Vec<bool> = effects
        .iter()
        .map(|current| {
            is_ranged(current)
                || !effects.iter().any(|candidate| {
                    is_ranged(candidate)
                        && candidate.scope == current.scope
                        && candidate.applies_at(level, sub)
                        && replaced(current, candidate)
                })
        })
        .collect();
    effects
        .into_iter()
        .zip(keep)
        .filter_map(|(e, k)| k.then_some(e))
        .collect()
}

/// The enchant routes of this level, taken from the rows for ranges of sub levels.
fn declared_sub_ranges(
    field_rows: &HashMap<String, Vec<RangedRow>>,
    effects: &[ParsedEffect],
    level: i32,
) -> Vec<(i32, i32)> {
    // The rows of one route often cover only a few sub levels each, so they are merged into
    // one range per route.
    let mut buckets: BTreeMap<i32, (i32, i32)> = BTreeMap::new();
    let mut add = |from_sub: i32, to_sub: i32| {
        let e = buckets
            .entry(enchant_route_bucket(from_sub))
            .or_insert((from_sub, to_sub));
        e.0 = e.0.min(from_sub);
        e.1 = e.1.max(to_sub);
    };
    let covers = |from: i32, to: i32| from <= level && level <= to;
    for rows in field_rows.values() {
        for r in rows {
            if r.from_sub > 0 && covers(r.from_level, r.to_level) {
                add(r.from_sub, r.to_sub);
            }
        }
    }
    for e in effects {
        for rows in e.sub_params.values() {
            for r in rows {
                if r.from_sub > 0 && covers(r.from_level, r.to_level) {
                    add(r.from_sub, r.to_sub);
                }
            }
        }
        if let Some(from_sub) = e.from_sub_level.filter(|&f| f > 0) {
            let level_ok = match (e.from_level, e.to_level) {
                (None, None) => true,
                (f, t) => f.is_none_or(|f| f <= level) && t.is_none_or(|t| t >= level),
            };
            if level_ok {
                add(from_sub, e.to_sub_level.unwrap_or(from_sub));
            }
        }
    }
    buckets.into_values().collect()
}

/// The [`SkillCondition`] for a `<condition>` at one level and sub level.
///
/// Returns `None` for a name that the server does not know. The condition is then not
/// checked and is reported in [`SkillGaps::conditions`].
pub(crate) fn build_condition(c: &ParsedCondition, level: i32, sub: i32) -> Option<SkillCondition> {
    use crate::model::skill::{AffectType, MountKind, PercentType, Vital};

    // Ranged rows (`RemainHpPer`'s `fromLevel`/`fromSubLevel` amounts) are
    // resolved the same way effect params are.
    let params = patched_condition_params(c, level, sub);
    let num = |key: &str| -> Option<i32> {
        value_at(&params, key, level).and_then(|v| v.parse::<f64>().ok().map(|f| f as i32))
    };
    let flag = |key: &str, default: bool| -> bool {
        value_at(&params, key, level).map_or(default, |v| v.eq_ignore_ascii_case("true"))
    };
    let percent =
        || value_at(&params, "percentType", level).map_or(PercentType::More, PercentType::from_xml);
    let affect =
        || value_at(&params, "affectType", level).map_or(AffectType::Caster, AffectType::from_xml);
    let weapon_mask = || {
        c.lists.get("weaponType").map_or(0, |types| {
            types.iter().fold(0u32, |acc, t| {
                acc | crate::data::item_data::kinds::WeaponType::from_name(t).mask_bit()
            })
        })
    };
    let remain = |vital: Vital| {
        Some(SkillCondition::RemainVital {
            vital,
            amount: num("amount").unwrap_or(0),
            percent: percent(),
            affect: affect(),
        })
    };

    match c.name.as_str() {
        "EquipWeapon" => Some(SkillCondition::EquipWeapon {
            mask: weapon_mask(),
        }),
        "EquipShield" => Some(SkillCondition::EquipShield),
        "Op2hWeapon" => Some(SkillCondition::HandedWeapon {
            mask: weapon_mask(),
            two_handed: true,
        }),
        "OpEncumbered" => Some(SkillCondition::Encumbered {
            weight_percent: num("weightPercent").unwrap_or(0),
            slots_percent: num("slotsPercent").unwrap_or(0),
        }),
        "RemainHpPer" => remain(Vital::Hp),
        "RemainMpPer" => remain(Vital::Mp),
        "EnergySaved" => Some(SkillCondition::EnergySaved {
            amount: num("amount").unwrap_or(0),
        }),
        "OpEnergyMax" => Some(SkillCondition::EnergyMax {
            amount: num("amount").unwrap_or(0),
        }),
        // The race of a player or the kind of a monster. A condition with an unknown name
        // is left out, because it could never be true.
        "TargetRace" => value_at(&params, "race", level)
            .and_then(crate::enums::Race::from_name)
            .map(|race| SkillCondition::TargetRace { race }),
        "TargetMyParty" => Some(SkillCondition::TargetMyParty {
            include_me: flag("includeMe", false),
        }),
        "ConsumeBody" => Some(SkillCondition::ConsumeBody),
        "OpCanEscape" => Some(SkillCondition::CanEscape),
        "OpResurrection" => Some(SkillCondition::Resurrection),
        "OpCallPc" => Some(SkillCondition::CallPc),
        "CanSummon" => Some(SkillCondition::CanSummon),
        "CanSummonSiegeGolem" => Some(SkillCondition::CanSummonSiegeGolem),
        "OpSiegeHammer" => Some(SkillCondition::InsideSiegeZone),
        "BuildCamp" => Some(SkillCondition::BuildCamp),
        "PossessHolything" => Some(SkillCondition::PossessHolything),
        "OpStrider" => Some(SkillCondition::Mounted {
            kind: MountKind::Strider,
        }),
        "OpWyvern" => Some(SkillCondition::Mounted {
            kind: MountKind::Wyvern,
        }),
        "CheckLevel" => Some(SkillCondition::CheckLevel {
            min: num("minLevel").unwrap_or(i32::MIN),
            max: num("maxLevel").unwrap_or(i32::MAX),
            affect: affect(),
        }),
        "CheckSex" => Some(SkillCondition::CheckSex {
            is_female: flag("isFemale", false),
        }),
        "OpTargetNpc" => Some(SkillCondition::TargetNpc {
            npc_ids: id_list(c, "npcIds"),
        }),
        "OpAlignment" => value_at(&params, "alignment", level)
            .and_then(|v| match v {
                "LAWFUL" => Some(false),
                _ => None,
            })
            .map(|chaotic| SkillCondition::Alignment {
                affect: affect(),
                chaotic,
            }),
        // ---- answers that do not depend on the cast ----------------------
        // ---- world state --------------------------------------------------
        "OpCheckClassList" => Some(SkillCondition::CheckClassList {
            class_ids: c
                .lists
                .get("classIds")
                .map(|names| {
                    names
                        .iter()
                        .filter_map(|n| crate::model::class_names::class_id_by_name(n))
                        .collect()
                })
                .unwrap_or_default(),
            affect: affect(),
            is_within: flag("isWithin", false),
        }),
        "OpAffectedBySkill" => Some(SkillCondition::AffectedBySkill {
            skill_id: num("skillId").unwrap_or(-1),
            skill_level: num("skillLevel").unwrap_or(-1),
        }),
        "TargetNotAffectedBySkill" => Some(SkillCondition::TargetNotAffectedBySkill {
            skill_id: num("skillId").unwrap_or(-1),
            skill_level: num("skillLevel").unwrap_or(-1),
        }),
        // `OpElementSeedSkillCondition`: `element` (absent = every element),
        // `amount` default 1.
        "OpElementSeed" => Some(SkillCondition::ElementSeed {
            element: value_at(&params, "element", level)
                .and_then(crate::model::stats::Element::from_xml),
            amount: num("amount").unwrap_or(1),
        }),
        "OpInZoneList" => Some(SkillCondition::InZoneList {
            zone_ids: id_list(c, "zoneIds"),
            is_within: flag("isWithin", true),
        }),
        "OpSweeper" => Some(SkillCondition::Sweeper),
        _ => None,
    }
}

/// The ids in a list of a condition, such as `<npcIds>`. Entries that are not numbers are
/// skipped.
fn id_list(c: &ParsedCondition, key: &str) -> Vec<i32> {
    c.lists
        .get(key)
        .map(|ids| ids.iter().filter_map(|v| v.parse().ok()).collect())
        .unwrap_or_default()
}

/// [`patched_effects`] for one condition: resolve its ranged `<value>` rows
/// into the level table before reading params off it.
fn patched_condition_params(c: &ParsedCondition, level: i32, sub: i32) -> LeveledValues {
    if c.sub_params.is_empty() {
        return c.params.clone();
    }
    let mut out = c.params.clone();
    apply_ranged_rows(&mut out, &c.sub_params, level, sub);
    out
}

#[cfg(test)]
mod tests;
