//! Reads `data/stats/items/*.xml` into [`super::ItemTemplate`]s.

use super::kinds::{
    ActionType, ArmorType, CrystalType, EtcItemType, ItemHandler, ItemKind, WeaponType,
};
use super::template::{
    CapsuledItem, ItemStats, ItemTemplate, MagicProcSkill, TradeFlags, WornItemSkills,
};
use super::{
    ADENA_ID, ANCIENT_ADENA_ID, SLOT_L_BRACELET, SLOT_L_EAR, SLOT_L_FINGER, SLOT_NECK,
    SLOT_R_BRACELET, TYPE1_ITEM_QUESTITEM_ADENA, TYPE1_SHIELD_ARMOR,
    TYPE1_WEAPON_RING_EARRING_NECKLACE, TYPE2_ACCESSORY, TYPE2_MONEY, TYPE2_OTHER, TYPE2_QUEST,
    TYPE2_SHIELD_ARMOR, TYPE2_WEAPON, slot_mask,
};
use crate::data::item_cond::{self, CondBuilder, ItemCondition};
use crate::data::xml;
use crate::data::xml::{attr_f64, attr_i32, attr_i64, attr_pairs, attr_str};
use crate::model::stats::Stat;
use quick_xml::events::Event;
use std::collections::HashMap;

/// Reads one part of `damage_range`, which is `a;b;radius;angle`. Without four valid parts
/// it returns `fallback`.
fn damage_range_part(raw: Option<&String>, index: usize, fallback: i32) -> i32 {
    let Some(raw) = raw else { return fallback };
    let parts: Vec<&str> = raw.split(';').collect();
    if parts.len() < 4 {
        return fallback;
    }
    parts
        .get(index)
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(fallback)
}

pub(super) fn parse_file(
    path: &std::path::Path,
    out: &mut HashMap<i32, ItemTemplate>,
    stats_out: &mut HashMap<i32, ItemStats>,
    armor_out: &mut HashMap<i32, ArmorType>,
    weapon_out: &mut HashMap<i32, WeaponType>,
    weapon_shots_out: &mut HashMap<i32, (i32, i32)>,
    icons_out: &mut HashMap<i32, String>,
    worn_skills_out: &mut HashMap<i32, WornItemSkills>,
) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };

    let mut cur_id: Option<i32> = None;
    let mut cur_name = String::new();
    let mut cur_kind = ItemKind::Etc;
    let mut attrs: HashMap<String, String> = HashMap::new();
    let mut in_capsules = false;
    let mut cur_capsules: Vec<CapsuledItem> = Vec::new();
    let mut in_skills = false;
    let mut cur_item_skills: Vec<(i32, i32)> = Vec::new();
    let mut cur_worn_skills = WornItemSkills::default();
    let mut in_stats = false;
    let mut cur_stat_type: Option<String> = None;
    let mut cur_stats = ItemStats::default();
    let mut cur_conditions: Vec<ItemCondition> = Vec::new();
    let mut conds = CondBuilder::default();

    for event in xml::events(&content) {
        match event {
            Event::Start(e) if e.name().as_ref() == "item" => {
                cur_id = attr_i32(&e, "id");
                cur_name = attr_str(&e, "name").unwrap_or_default();
                cur_kind = match attr_str(&e, "type").as_deref() {
                    Some("Weapon") => ItemKind::Weapon,
                    Some("Armor") => ItemKind::Armor,
                    _ => ItemKind::Etc,
                };
                attrs.clear();
                cur_capsules.clear();
                cur_item_skills.clear();
                cur_worn_skills = WornItemSkills::default();
                cur_conditions.clear();
                cur_stats = ItemStats::default();
            }
            Event::Start(e) if e.name().as_ref() == "stats" => {
                in_stats = true;
            }
            Event::End(e) if e.name().as_ref() == "stats" => {
                in_stats = false;
            }
            Event::Start(e) if in_stats && e.name().as_ref() == "stat" => {
                cur_stat_type = attr_str(&e, "type");
            }
            Event::End(e) if in_stats && e.name().as_ref() == "stat" => {
                cur_stat_type = None;
            }
            Event::Text(t) if in_stats && cur_stat_type.is_some() => {
                let ty = cur_stat_type.as_deref().unwrap();
                if let Ok(val) = t.trim().parse::<f64>() {
                    match ty {
                        "pAtkRange" => cur_stats.atk_range = Some(val as i32),
                        "randomDamage" => cur_stats.random_damage = Some(val as i32),
                        "sDef" => cur_stats.shield_def = Some(val as i32),
                        "rShld" => cur_stats.shield_rate = Some(val as i32),
                        _ => {
                            if let Some(stat) = stat_from_xml(ty) {
                                cur_stats.bonuses.push((stat, val));
                            }
                        }
                    }
                }
            }
            Event::Empty(e) if e.name().as_ref() == "set" => {
                if cur_id.is_none() {
                    continue;
                }
                if let (Some(name), Some(val)) = (attr_str(&e, "name"), attr_str(&e, "val")) {
                    attrs.insert(name, val);
                }
            }
            Event::Start(e) if e.name().as_ref() == "capsuled_items" => {
                in_capsules = true;
            }
            Event::End(e) if e.name().as_ref() == "capsuled_items" => {
                in_capsules = false;
            }
            Event::Empty(e) if in_capsules && e.name().as_ref() == "item" => {
                if let (Some(item_id), Some(min), Some(max), Some(chance)) = (
                    attr_i32(&e, "id"),
                    attr_i64(&e, "min"),
                    attr_i64(&e, "max"),
                    attr_f64(&e, "chance"),
                ) {
                    cur_capsules.push(CapsuledItem {
                        item_id,
                        min,
                        max,
                        chance: (chance * 1000.0) as i32,
                    });
                }
            }
            Event::Start(e) if e.name().as_ref() == "skills" => {
                in_skills = true;
            }
            Event::End(e) if e.name().as_ref() == "skills" => {
                in_skills = false;
            }
            Event::Empty(e) if in_skills && e.name().as_ref() == "skill" => {
                if let (Some(id), Some(level)) = (attr_i32(&e, "id"), attr_i32(&e, "level")) {
                    match attr_str(&e, "type").as_deref() {
                        Some("ON_ENCHANT_4") => cur_worn_skills.on_enchant_4 = Some((id, level)),
                        Some("ON_CRITICAL_SKILL") => {
                            cur_worn_skills.on_critical = Some((id, level));
                        }
                        Some("ON_MAGIC_SKILL") => {
                            cur_worn_skills.on_magic = Some(MagicProcSkill {
                                skill_id: id,
                                skill_level: level,
                                chance_percent: attr_f64(&e, "type_chance").unwrap_or(100.0),
                            });
                        }
                        _ => cur_item_skills.push((id, level)),
                    }
                }
            }
            // `<conditions msgId="113" addName="1"><and><player …/></and></conditions>`.
            // The message belongs to the block, and [`CondBuilder`] collects the
            // conditions.
            Event::Start(e) if matches!(e.name().as_ref(), "cond" | "conditions") => {
                conds.begin(item_cond::message_from(
                    attr_str(&e, "msg"),
                    attr_str(&e, "msgId").as_deref(),
                    attr_str(&e, "addName").as_deref(),
                ));
            }
            Event::End(e) if matches!(e.name().as_ref(), "cond" | "conditions") => {
                if let Some(condition) = conds.finish() {
                    cur_conditions.push(condition);
                }
            }
            Event::Start(e) if conds.is_open() => {
                match e.name().as_ref() {
                    // A `<player>` with an end tag of its own.
                    "player" => conds.push_leaf(item_cond::player_condition(&attr_pairs(&e))),
                    name => conds.open_group(name),
                }
            }
            Event::Empty(e) if conds.is_open() => {
                if e.name().as_ref() == "player" {
                    conds.push_leaf(item_cond::player_condition(&attr_pairs(&e)));
                }
            }
            Event::End(e) if conds.is_open() => {
                if e.name().as_ref() != "player" {
                    conds.close_group(e.name().as_ref());
                }
            }
            Event::End(e) if e.name().as_ref() == "item" => {
                if let Some(item_id) = cur_id.take() {
                    out.insert(
                        item_id,
                        make_template(
                            item_id,
                            std::mem::take(&mut cur_name),
                            cur_kind,
                            &attrs,
                            std::mem::take(&mut cur_capsules),
                            std::mem::take(&mut cur_item_skills),
                            std::mem::take(&mut cur_conditions),
                        ),
                    );
                    let stats = std::mem::take(&mut cur_stats);
                    if !stats.bonuses.is_empty()
                        || stats.atk_range.is_some()
                        || stats.random_damage.is_some()
                    {
                        stats_out.insert(item_id, stats);
                    }
                    // An armor without `armor_type` in the left hand is a shield.
                    let at = attrs
                        .get("armor_type")
                        .map(|s| ArmorType::from_name(s))
                        .unwrap_or(ArmorType::None);
                    let at = if at == ArmorType::None
                        && cur_kind == ItemKind::Armor
                        && attrs.get("bodypart").map(String::as_str) == Some("lhand")
                    {
                        ArmorType::Shield
                    } else {
                        at
                    };
                    if at != ArmorType::None {
                        armor_out.insert(item_id, at);
                    }
                    if let Some(wt) = attrs.get("weapon_type").map(|s| WeaponType::from_name(s))
                        && wt != WeaponType::None
                    {
                        weapon_out.insert(item_id, wt);
                    }
                    // Only a weapon with a count above 0 can be charged with that kind of
                    // shot.
                    let ss = attrs
                        .get("soulshots")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0);
                    let sps = attrs
                        .get("spiritshots")
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0);
                    if ss != 0 || sps != 0 {
                        weapon_shots_out.insert(item_id, (ss, sps));
                    }
                    let mut worn_skills = std::mem::take(&mut cur_worn_skills);
                    if let Some(delay) = attrs.get("equip_reuse_delay") {
                        worn_skills.equip_reuse_delay_seconds = delay.parse().unwrap_or(0);
                    }
                    if worn_skills != WornItemSkills::default() {
                        worn_skills_out.insert(item_id, worn_skills);
                    }
                    if let Some(icon) = attrs.get("icon") {
                        icons_out.insert(item_id, icon.clone());
                    }
                }
            }
            _ => {}
        }
    }
}

fn make_template(
    item_id: i32,
    name: String,
    kind: ItemKind,
    attrs: &HashMap<String, String>,
    capsuled_items: Vec<CapsuledItem>,
    item_skills: Vec<(i32, i32)>,
    pre_conditions: Vec<ItemCondition>,
) -> ItemTemplate {
    let weight = attrs
        .get("weight")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let is_stackable = attrs
        .get("is_stackable")
        .map(|v| v == "true")
        .unwrap_or(false);
    let is_quest_item = attrs
        .get("is_questitem")
        .map(|v| v == "true")
        .unwrap_or(false);
    let is_infinite = attrs
        .get("is_infinite")
        .map(|v| v == "true")
        .unwrap_or(false);
    let part = slot_mask(attrs.get("bodypart").map(|s| s.as_str()).unwrap_or("none"));

    let (type1, type2) = match kind {
        ItemKind::Weapon => (TYPE1_WEAPON_RING_EARRING_NECKLACE, TYPE2_WEAPON),
        ItemKind::Armor => {
            if part == SLOT_NECK
                || (part & SLOT_L_EAR) != 0
                || (part & SLOT_L_FINGER) != 0
                || (part & SLOT_R_BRACELET) != 0
                || (part & SLOT_L_BRACELET) != 0
            {
                (TYPE1_WEAPON_RING_EARRING_NECKLACE, TYPE2_ACCESSORY)
            } else {
                (TYPE1_SHIELD_ARMOR, TYPE2_SHIELD_ARMOR)
            }
        }
        ItemKind::Etc => {
            let type2 = if is_quest_item {
                TYPE2_QUEST
            } else if item_id == ADENA_ID || item_id == ANCIENT_ADENA_ID {
                TYPE2_MONEY
            } else {
                TYPE2_OTHER
            };
            (TYPE1_ITEM_QUESTITEM_ADENA, type2)
        }
    };

    let handler = match attrs.get("handler").map(|s| s.as_str()) {
        Some("ExtractableItems") => ItemHandler::ExtractableItems,
        Some("ItemSkills") | Some("ItemSkillsTemplate") => ItemHandler::ItemSkills,
        Some("CharmOfCourage") => ItemHandler::CharmOfCourage,
        Some("Seed") => ItemHandler::Seed,
        Some("SoulShots") => ItemHandler::SoulShots,
        Some("SpiritShot") => ItemHandler::SpiritShot,
        Some("BlessedSpiritShot") => ItemHandler::BlessedSpiritShot,
        Some("EnchantScrolls") => ItemHandler::EnchantScrolls,
        Some("Recipes") => ItemHandler::Recipes,
        Some("BeastSoulShot") => ItemHandler::BeastSoulShot,
        Some("BeastSpiritShot") => ItemHandler::BeastSpiritShot,
        Some("FishShots") => ItemHandler::FishShots,
        Some("SummonItems") => ItemHandler::SummonItems,
        Some("Book") => ItemHandler::Book,
        Some("RollingDice") => ItemHandler::RollingDice,
        Some("PetFood") => ItemHandler::PetFood,
        Some("MercTicket") => ItemHandler::MercTicket,
        Some("SevenSignsRecord") => ItemHandler::SevenSignsRecord,
        Some("Harvester") => ItemHandler::Harvester,
        Some("BeastSpice") => ItemHandler::BeastSpice,
        // An elixir cannot be used by a pet. That needs no check, because only a player's
        // own items come here.
        Some("Elixir") => ItemHandler::ItemSkills,
        _ => ItemHandler::None,
    };

    ItemTemplate {
        item_id,
        name,
        kind,
        crystal_type: CrystalType::from_name(attrs.get("crystal_type").map(|s| s.as_str())),
        attack_radius: damage_range_part(attrs.get("damage_range"), 2, 40),
        attack_angle: damage_range_part(attrs.get("damage_range"), 3, 0),
        mp_consume: attrs
            .get("mp_consume")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        reduced_mp_consume: attrs
            .get("reduced_mp_consume")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        reduced_mp_consume_chance: attrs
            .get("reduced_mp_consume_chance")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        reuse_delay: attrs
            .get("reuse_delay")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        crystal_count: attrs
            .get("crystal_count")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0),
        body_part: part,
        weight,
        is_stackable,
        is_infinite,
        type1,
        type2,
        is_quest_item,
        is_sellable: attrs
            .get("is_sellable")
            .map(|v| v == "true")
            .unwrap_or(true),
        is_freightable: attrs.get("is_freightable").map(|v| v == "true") == Some(true),
        trade_flags: TradeFlags {
            dropable: attrs
                .get("is_dropable")
                .map(|v| v == "true")
                .unwrap_or(true),
            tradable: attrs
                .get("is_tradable")
                .map(|v| v == "true")
                .unwrap_or(true),
            destroyable: attrs
                .get("is_destroyable")
                .map(|v| v == "true")
                .unwrap_or(true),
            // Quest items can never be put into a warehouse.
            depositable: !is_quest_item
                && attrs
                    .get("is_depositable")
                    .map(|v| v == "true")
                    .unwrap_or(true),
        },
        time: attrs.get("time").and_then(|v| v.parse().ok()).unwrap_or(-1),
        duration: attrs
            .get("duration")
            .and_then(|v| v.parse().ok())
            .unwrap_or(-1),
        price: attrs.get("price").and_then(|v| v.parse().ok()).unwrap_or(0),
        handler,
        capsuled_items,
        extractable_count_min: attrs
            .get("extractableCountMin")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        extractable_count_max: attrs
            .get("extractableCountMax")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        item_skills,
        etc_item_type: EtcItemType::from_name(attrs.get("etcitem_type").map(|s| s.as_str())),
        enchant_enabled: attrs
            .get("enchant_enabled")
            .map(|v| v == "true")
            .unwrap_or(false),
        is_magic_weapon: kind == ItemKind::Weapon
            && attrs
                .get("is_magic_weapon")
                .map(|v| v == "true")
                .unwrap_or(false),
        immediate_effect: attrs
            .get("immediate_effect")
            .map(|v| v == "true")
            .unwrap_or(false),
        ex_immediate_effect: attrs
            .get("ex_immediate_effect")
            .map(|v| v == "true")
            .unwrap_or(false),
        default_action: ActionType::from_name(attrs.get("default_action").map(|s| s.as_str())),
        pre_conditions,
        is_oly_restricted: attrs
            .get("is_oly_restricted")
            .map(|v| v == "true")
            .unwrap_or(false),
        is_event_restricted: attrs
            .get("is_event_restricted")
            .map(|v| v == "true")
            .unwrap_or(false),
        for_npc: attrs.get("for_npc").map(|v| v == "true").unwrap_or(false),
        change_weapon_id: attrs
            .get("change_weaponId")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
    }
}

/// The [`Stat`] for the name in the file. Returns `None` for names that the stats do not
/// know. The caller handles `pAtkRange` and `randomDamage`.
fn stat_from_xml(name: &str) -> Option<Stat> {
    Some(match name {
        "pAtk" => Stat::PhysicalAttack,
        "mAtk" => Stat::MagicalAttack,
        "pDef" => Stat::PhysicalDefence,
        "mDef" => Stat::MagicalDefence,
        "pAtkSpd" => Stat::PhysicalAttackSpeed,
        "mAtkSpd" => Stat::MagicAttackSpeed,
        // The files write either name.
        "critRate" | "rCrit" => Stat::CriticalRate,
        "mCritRate" => Stat::MagicCriticalRate,
        "accCombat" => Stat::AccuracyCombat,
        "accMagic" => Stat::AccuracyMagic,
        "rEvas" => Stat::EvasionRate,
        "mEvas" => Stat::MagicEvasionRate,
        "maxHp" => Stat::MaxHp,
        "maxMp" => Stat::MaxMp,
        _ => return None,
    })
}
