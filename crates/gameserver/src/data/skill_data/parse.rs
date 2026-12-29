use super::CondScope;
use super::EffectScope;
use super::LeveledValues;
use super::ParsedCondition;
use super::ParsedEffect;
use super::ParsedSkills;
use super::RangedRow;
use super::SkillGaps;
use super::effect_level_attrs;
use super::finalize_skill;
use super::ranged_bounds;
use super::record_dropped_scope;
use crate::data::xml;
use crate::data::xml::attr_f64;
use crate::data::xml::attr_i32;
use crate::data::xml::attr_i64;
use crate::data::xml::attr_str;
use crate::model::skill::effects::RestorationGroup;
use crate::model::skill::effects::RestorationItem;
use quick_xml::events::Event;
use std::collections::BTreeSet;
use std::collections::HashMap;
use tracing::info;
use tracing::warn;

pub(crate) fn parse_str(content: &str, out: &mut ParsedSkills) {
    // Current `<skill>` being built (id/name/toLevel + the generic field map).
    let mut skill_id = -1;
    let mut skill_name = String::new();
    let mut to_level = 1;
    let mut values: LeveledValues = HashMap::new();
    let mut cur_field = String::new();
    let mut pending_level: i32 = 0;

    // The effects of the current skill, with their parameters by name and level.
    let mut effects: Vec<ParsedEffect> = Vec::new();
    let mut cur_effect_levels: (Option<i32>, Option<i32>, Option<i32>, Option<i32>) =
        (None, None, None, None);
    let mut in_effects = false;
    let mut cur_scope = EffectScope::General;
    // The block of conditions that is open.
    let mut cond_block: Option<String> = None;
    // Conditions collected for the current skill, all three scopes.
    let mut conditions: Vec<ParsedCondition> = Vec::new();
    let mut cur_cond_params: LeveledValues = HashMap::new();
    let mut cur_cond_sub_params: HashMap<String, Vec<RangedRow>> = HashMap::new();
    let mut cur_cond_lists: HashMap<String, Vec<String>> = HashMap::new();
    let mut cur_cond_name: Option<String> = None;
    let mut cur_cond_field = String::new();
    // A `<value>` for a range of levels. It is calculated at the end.
    let mut pending_range: Option<RangedRow> = None;
    let mut field_rows: HashMap<String, Vec<RangedRow>> = HashMap::new();
    let mut cur_effect_sub_params: HashMap<String, Vec<RangedRow>> = HashMap::new();
    let mut cur_effect_name: Option<String> = None;
    let mut cur_effect_params: LeveledValues = HashMap::new();
    let mut cur_effect_mode = String::from("DIFF");
    let mut cur_effect_field = String::new();
    // OR of `ArmorType::mask_bit`s from the current effect's `<armorType>`
    // list (`ConditionUsingItemType`); 0 = no armor condition. Reset per effect.
    let mut cur_effect_armor: u8 = 0;
    // OR of `WeaponType::mask_bit`s from the current effect's `<weaponType>`
    // list; 0 = no weapon condition. Reset per effect.
    let mut cur_effect_weapon: u32 = 0;

    // The items of `RestorationRandom`: groups of items, each with a chance. They are
    // neither one value nor a table, so they are collected here. `cur_group_chance` and
    // `cur_group_items` belong to the group that is open.
    let mut cur_restoration_groups: Vec<RestorationGroup> = Vec::new();
    let mut cur_group_chance: f64 = 0.0;
    let mut cur_group_items: Vec<RestorationItem> = Vec::new();

    // Tag-name stack relative to `<skill>` (path[0] == "skill" once inside one).
    let mut path: Vec<String> = Vec::new();

    for event in xml::events(content) {
        match event {
            Event::Empty(e) => {
                // A condition without parameters, such as `<condition name="CanSummon" />`,
                // has no end tag, so it is added here.
                if path.len() == 2
                    && e.name().as_ref() == "condition"
                    && let Some(block) = &cond_block
                {
                    // A tag without content has no end tag, so a condition without
                    // parameters must be added here. Most conditions are like that.
                    if let (Some(scope), Some(name)) =
                        (CondScope::from_xml(block), attr_str(&e, "name"))
                    {
                        conditions.push(ParsedCondition {
                            scope,
                            name,
                            params: HashMap::new(),
                            sub_params: HashMap::new(),
                            lists: HashMap::new(),
                        });
                    }
                }
                // A tag without content has no end tag, so it is not pushed onto `path`.
                // Here this can only be an `<item id="…" count="…"/>` of a
                // `RestorationRandom` group.
                if in_effects
                    && cur_effect_field == "items"
                    && path.len() == 5
                    && e.name().as_ref() == "item"
                {
                    if let (Some(item_id), Some(count)) =
                        (attr_i32(&e, "id"), attr_i64(&e, "count"))
                    {
                        cur_group_items.push(RestorationItem {
                            item_id,
                            count,
                            min_enchant: attr_i32(&e, "minEnchant").unwrap_or(0),
                            max_enchant: attr_i32(&e, "maxEnchant").unwrap_or(0),
                        });
                    }
                } else if in_effects && path.len() == 2 && e.name().as_ref() == "effect" {
                    // An effect without parameters, such as `<effect name="Spoil" />`, has
                    // no end tag, so it is added here.
                    if let Some(effect_name) = attr_str(&e, "name") {
                        if cur_scope == EffectScope::Other {
                            record_dropped_scope(
                                &mut out.gaps.borrow_mut(),
                                &cur_field,
                                Some(&effect_name),
                                skill_id,
                            );
                        }
                        let (from_level, to_level, from_sub_level, to_sub_level) =
                            effect_level_attrs(&e);
                        effects.push(ParsedEffect {
                            scope: cur_scope,
                            name: effect_name,
                            params: HashMap::new(),
                            sub_params: HashMap::new(),
                            mode: String::from("DIFF"),
                            groups: Vec::new(),
                            armor_condition: 0,
                            weapon_condition: 0,
                            from_level,
                            to_level,
                            from_sub_level,
                            to_sub_level,
                        });
                    }
                }
            }
            Event::Start(e) => {
                let name = e.name().as_ref().to_owned();

                if path.is_empty() {
                    if name != "skill" {
                        // Tags outside a `<skill>` are ignored, so the depth is counted
                        // from `<skill>`.
                        continue;
                    }
                    skill_id = attr_i32(&e, "id").unwrap_or(-1);
                    skill_name = attr_str(&e, "name").unwrap_or_default();
                    to_level = attr_i32(&e, "toLevel").unwrap_or(1).max(1);
                    values.clear();
                    effects.clear();
                    conditions.clear();
                    cond_block = None;
                    in_effects = false;
                    field_rows.clear();
                    pending_range = None;
                } else if path.len() == 1 {
                    cur_field = name.clone();
                    // Any `<*Effects>` block opens the effect section; which one
                    // it is decides the scope every effect inside gets.
                    if name.ends_with("ffects") {
                        in_effects = true;
                        cur_scope = EffectScope::from_xml(&name);
                    } else if name.ends_with("onditions") {
                        cond_block = Some(name.clone());
                    }
                } else if path.len() == 2 && name == "value" && !in_effects && cond_block.is_none()
                {
                    pending_level = attr_i32(&e, "level").unwrap_or(0);
                    pending_range = ranged_bounds(&e);
                } else if path.len() == 2 && cond_block.is_some() && name == "condition" {
                    cur_cond_name = attr_str(&e, "name");
                } else if path.len() == 4 && cond_block.is_some() && name == "value" {
                    // A condition's `<value level="2">`. It is one level less deep than
                    // that of an effect.
                    pending_level = attr_i32(&e, "level").unwrap_or(0);
                    pending_range = ranged_bounds(&e);
                } else if path.len() == 3 && cond_block.is_some() {
                    cur_cond_field = name.clone();
                } else if path.len() == 2 && in_effects && name == "effect" {
                    if cur_scope == EffectScope::Other {
                        record_dropped_scope(
                            &mut out.gaps.borrow_mut(),
                            &cur_field,
                            attr_str(&e, "name").as_deref(),
                            skill_id,
                        );
                    }
                    cur_effect_name = attr_str(&e, "name");
                    cur_effect_levels = effect_level_attrs(&e);
                    cur_effect_params = HashMap::new();
                    cur_effect_mode = String::from("DIFF");
                    cur_effect_armor = 0;
                    cur_effect_weapon = 0;
                    cur_restoration_groups = Vec::new();
                    cur_effect_sub_params = HashMap::new();
                } else if path.len() == 3 && in_effects {
                    cur_effect_field = name.clone();
                } else if path.len() == 4 && in_effects && name == "value" {
                    pending_level = attr_i32(&e, "level").unwrap_or(0);
                    pending_range = ranged_bounds(&e);
                } else if path.len() == 4
                    && in_effects
                    && cur_effect_field == "items"
                    && name == "item"
                {
                    // `RestorationRandom`'s outer `<item chance="30">` group tag.
                    cur_group_chance = attr_f64(&e, "chance").unwrap_or(0.0);
                    cur_group_items = Vec::new();
                }
                path.push(name);
            }
            Event::Text(txt) => {
                let text = txt.into_inner();
                let text = text.trim();
                if text.is_empty() {
                    continue;
                }
                if cond_block.is_some() {
                    match path.len() {
                        // A parameter without levels, such as `<range>10</range>`. It is
                        // stored as level 0, which `value_at` uses for every level.
                        4 => {
                            cur_cond_params
                                .entry(cur_cond_field.clone())
                                .or_default()
                                .insert(0, text.to_string());
                        }
                        // The parameters that are lists.
                        5 if path.last().is_some_and(|t| t == "item") => {
                            cur_cond_lists
                                .entry(cur_cond_field.clone())
                                .or_default()
                                .push(text.to_string());
                        }
                        // A condition's value for a range of levels.
                        5 if pending_range.is_some() => {
                            let mut row = pending_range.take().expect("checked");
                            row.text = text.to_string();
                            cur_cond_sub_params
                                .entry(cur_cond_field.clone())
                                .or_default()
                                .push(row);
                        }
                        5 => {
                            cur_cond_params
                                .entry(cur_cond_field.clone())
                                .or_default()
                                .insert(pending_level, text.to_string());
                        }
                        _ => {}
                    }
                } else if in_effects && cur_effect_field == "armorType" && path.len() == 5 {
                    // Adds this kind of armour to those that the effect needs.
                    cur_effect_armor |=
                        crate::data::item_data::kinds::ArmorType::from_name(text).mask_bit();
                } else if in_effects && cur_effect_field == "weaponType" && path.len() == 5 {
                    // Adds this kind of weapon to those that the effect needs.
                    cur_effect_weapon |=
                        crate::data::item_data::kinds::WeaponType::from_name(text).mask_bit();
                } else if in_effects {
                    match path.len() {
                        4 if cur_effect_field == "mode" => {
                            cur_effect_mode = text.to_string();
                        }
                        // Directly under `<effect><param>SCALAR</param>`.
                        4 => {
                            cur_effect_params
                                .entry(cur_effect_field.clone())
                                .or_default()
                                .insert(0, text.to_string());
                        }
                        // An effect's value for a range of levels.
                        5 if pending_range.is_some() => {
                            let mut row = pending_range.take().expect("checked");
                            row.text = text.to_string();
                            cur_effect_sub_params
                                .entry(cur_effect_field.clone())
                                .or_default()
                                .push(row);
                        }
                        // `<effect><param><value level="N">...`
                        5 => {
                            cur_effect_params
                                .entry(cur_effect_field.clone())
                                .or_default()
                                .insert(pending_level, text.to_string());
                        }
                        _ => {}
                    }
                } else {
                    match path.len() {
                        // `<field>SCALAR</field>` directly under `<skill>`.
                        2 => {
                            values
                                .entry(cur_field.clone())
                                .or_default()
                                .insert(0, text.to_string());
                        }
                        // A row for a range of levels.
                        3 if pending_range.is_some() => {
                            let mut row = pending_range.take().expect("checked");
                            row.text = text.to_string();
                            field_rows.entry(cur_field.clone()).or_default().push(row);
                        }
                        // `<field><value level="N">...`
                        3 => {
                            values
                                .entry(cur_field.clone())
                                .or_default()
                                .insert(pending_level, text.to_string());
                        }
                        _ => {}
                    }
                }
            }
            Event::End(_) => {
                let closed = path.pop().unwrap_or_default();
                if closed == "skill" {
                    finalize_skill(
                        skill_id,
                        &skill_name,
                        to_level,
                        &values,
                        &effects,
                        &field_rows,
                        &conditions,
                        out,
                    );
                    skill_id = -1;
                } else if closed.ends_with("ffects") {
                    in_effects = false;
                } else if closed.ends_with("onditions") {
                    cond_block = None;
                } else if closed == "condition" {
                    if let (Some(block), Some(name)) = (&cond_block, &cur_cond_name)
                        && let Some(scope) = CondScope::from_xml(block)
                    {
                        conditions.push(ParsedCondition {
                            scope,
                            name: name.clone(),
                            params: std::mem::take(&mut cur_cond_params),
                            sub_params: std::mem::take(&mut cur_cond_sub_params),
                            lists: std::mem::take(&mut cur_cond_lists),
                        });
                    }
                    cur_cond_name = None;
                } else if closed == "item" && in_effects && cur_effect_field == "items" {
                    // Closes a `RestorationRandom` group (the inner
                    // `<item id=".." count=".."/>` is self-closing, so this
                    // `End` only ever fires for the outer group tag).
                    cur_restoration_groups.push(RestorationGroup {
                        chance: cur_group_chance,
                        items: std::mem::take(&mut cur_group_items),
                    });
                } else if closed == "effect"
                    && in_effects
                    && let Some(name) = cur_effect_name.take()
                {
                    effects.push(ParsedEffect {
                        scope: cur_scope,
                        name,
                        params: cur_effect_params.clone(),
                        sub_params: std::mem::take(&mut cur_effect_sub_params),
                        mode: cur_effect_mode.clone(),
                        groups: std::mem::take(&mut cur_restoration_groups),
                        armor_condition: cur_effect_armor,
                        weapon_condition: cur_effect_weapon,
                        from_level: cur_effect_levels.0,
                        to_level: cur_effect_levels.1,
                        from_sub_level: cur_effect_levels.2,
                        to_sub_level: cur_effect_levels.3,
                    });
                }
            }
            _ => {}
        }
    }
}

/// Logs the names in the skill data that the parser does not know: a warning if a player can
/// learn a skill that uses one, otherwise only a summary.
pub fn log_gaps(gaps: &SkillGaps, learnable: &BTreeSet<i32>) {
    /// The learnable ids behind one gap name, ascending.
    fn hits(ids: &BTreeSet<i32>, learnable: &BTreeSet<i32>) -> Vec<i32> {
        let mut hit: Vec<i32> = ids
            .iter()
            .copied()
            .filter(|id| learnable.contains(id))
            .collect();
        hit.sort_unstable();
        hit
    }

    /// Lists each name with the ids of its skills.
    fn named(rows: &[(&String, &BTreeSet<i32>)], learnable: &BTreeSet<i32>) -> String {
        rows.iter()
            .map(|(name, ids)| {
                let shown = hits(ids, learnable)
                    .iter()
                    .map(i32::to_string)
                    .collect::<Vec<_>>()
                    .join("/");
                format!("{name} (skill {shown})")
            })
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// Worst-first `Name(count)`, capped so one line stays readable.
    fn summarise(mut top: Vec<(&str, usize)>, cap: usize) -> String {
        top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        let listed = top
            .iter()
            .take(cap)
            .map(|(name, n)| format!("{name}({n})"))
            .collect::<Vec<_>>()
            .join(", ");
        match top.len().saturating_sub(cap) {
            0 => listed,
            rest => format!("{listed}, +{rest} more"),
        }
    }

    // Without the skill trees, every skill would look as if nobody could learn it.
    if learnable.is_empty() {
        warn!(
            "SkillData: no skill tree loaded, so parser gaps cannot be split into \
             learnable and untaught skills; every gap below is reported as untaught."
        );
    }
    for (label, map) in gaps.categories() {
        if map.is_empty() {
            continue;
        }

        // Split the names by whether any skill carrying them is learnable.
        let (reachable, not_learnable): (Vec<_>, Vec<_>) = map
            .iter()
            .partition(|(_, ids)| ids.iter().any(|id| learnable.contains(id)));

        if !reachable.is_empty() {
            warn!(
                "SkillData: <{label}> — {} unknown name(s) on skills a player can learn, so \
                 those skills are wrong in game: {}.",
                reachable.len(),
                named(&reachable, learnable),
            );
        }

        if !not_learnable.is_empty() {
            let skills: BTreeSet<i32> = not_learnable
                .iter()
                .flat_map(|(_, ids)| ids.iter().copied())
                .collect();
            let top = not_learnable
                .iter()
                .map(|(name, ids)| (name.as_str(), ids.len()))
                .collect();
            info!(
                "SkillData: <{label}> — {} unhandled name(s) across {} skill(s) that no \
                 player skill tree teaches (NPC, item, pet or otherwise untaught skills — \
                 they still lose this part wherever they are cast): {}",
                not_learnable.len(),
                skills.len(),
                summarise(top, 12),
            );
        }
    }
}
