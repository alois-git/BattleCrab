//! Reads `data/stats/items/*.xml` into [`super::ItemTemplate`]s.

use super::kinds::{
    ActionType, ArmorType, CrystalType, EtcItemType, ItemHandler, ItemKind, WeaponType,
};
use super::template::{ItemStats, ItemTemplate, MagicProcSkill, TradeFlags, WornItemSkills};
use super::{
    ADENA_ID, ANCIENT_ADENA_ID, SLOT_L_EAR, SLOT_L_FINGER, SLOT_NECK, TYPE1_ITEM_QUESTITEM_ADENA,
    TYPE1_SHIELD_ARMOR, TYPE1_WEAPON_RING_EARRING_NECKLACE, TYPE2_ACCESSORY, TYPE2_MONEY,
    TYPE2_OTHER, TYPE2_QUEST, TYPE2_SHIELD_ARMOR, TYPE2_WEAPON, slot_mask,
};
use crate::data::item_cond::{self, CondBuilder, ItemCondition};
use crate::data::xml;
use crate::data::xml::{attr_f64, attr_i32, attr_pairs, attr_str};
use crate::model::stats::Stat;
use quick_xml::events::{BytesEnd, BytesStart, Event};
use std::collections::HashMap;

/// Everything read from the item files, by item id. All maps except `templates` only list the
/// items that have such a value.
#[derive(Default)]
pub(super) struct ParsedItems {
    pub(super) templates: HashMap<i32, ItemTemplate>,
    pub(super) stats: HashMap<i32, ItemStats>,
    pub(super) armor_types: HashMap<i32, ArmorType>,
    pub(super) weapon_types: HashMap<i32, WeaponType>,
    pub(super) weapon_shots: HashMap<i32, (i32, i32)>,
    pub(super) icons: HashMap<i32, String>,
    pub(super) worn_skills: HashMap<i32, WornItemSkills>,
}

pub(super) fn parse_file(path: &std::path::Path, out: &mut ParsedItems) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };
    let mut reader = ItemFileReader::default();
    for event in xml::events(&content) {
        match event {
            Event::Start(e) => reader.open_tag(&e),
            Event::Empty(e) => reader.read_empty_tag(&e),
            Event::Text(text) => reader.read_stat_value(text.trim()),
            Event::End(e) => {
                if let Some(item) = reader.close_tag(&e) {
                    out.add(item);
                }
            }
            _ => {}
        }
    }
}

/// An `<item>` whose end tag has not come yet.
#[derive(Default)]
struct OpenItem {
    id: i32,
    name: String,
    kind: ItemKind,
    settings: ItemSettings,
    skills: Vec<(i32, i32)>,
    worn_skills: WornItemSkills,
    stats: ItemStats,
    conditions: Vec<ItemCondition>,
}

/// The `<set name="…" val="…"/>` rows of an item.
#[derive(Default)]
struct ItemSettings(HashMap<String, String>);

impl ItemSettings {
    fn text(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    /// The default also replaces a value that is not a number.
    fn number<T: std::str::FromStr>(&self, name: &str, default: T) -> T {
        self.text(name)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    fn flag(&self, name: &str, default: bool) -> bool {
        self.text(name).map_or(default, |v| v == "true")
    }

    /// Reads one part of `damage_range`, which is `a;b;radius;angle`. Without four valid
    /// parts it returns `fallback`.
    fn damage_range_part(&self, index: usize, fallback: i32) -> i32 {
        let Some(raw) = self.text("damage_range") else {
            return fallback;
        };
        let parts: Vec<&str> = raw.split(';').collect();
        if parts.len() < 4 {
            return fallback;
        }
        parts
            .get(index)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(fallback)
    }
}

#[derive(Default)]
struct ItemFileReader {
    item: Option<OpenItem>,
    in_skills: bool,
    in_stats: bool,
    /// The `type` of the open `<stat>`. Its value is the text of the tag.
    stat_type: Option<String>,
    conditions: CondBuilder,
}

impl ItemFileReader {
    fn open_tag(&mut self, e: &BytesStart) {
        match e.name().as_ref() {
            "item" => self.item = open_item(e),
            "stats" => self.in_stats = true,
            "stat" if self.in_stats => self.stat_type = attr_str(e, "type"),
            "skills" => self.in_skills = true,
            // `<conditions msgId="113" addName="1"><and><player …/></and></conditions>`.
            // The message belongs to the block, and [`CondBuilder`] collects the
            // conditions.
            "cond" | "conditions" => self.conditions.begin(item_cond::message_from(
                attr_str(e, "msg"),
                attr_str(e, "msgId").as_deref(),
                attr_str(e, "addName").as_deref(),
            )),
            // A `<player>` with an end tag of its own.
            "player" if self.conditions.is_open() => self
                .conditions
                .push_leaf(item_cond::player_condition(&attr_pairs(e))),
            group if self.conditions.is_open() => self.conditions.open_group(group),
            _ => {}
        }
    }

    fn read_empty_tag(&mut self, e: &BytesStart) {
        match e.name().as_ref() {
            "set" => {
                if let (Some(item), Some(name), Some(val)) =
                    (self.item.as_mut(), attr_str(e, "name"), attr_str(e, "val"))
                {
                    item.settings.0.insert(name, val);
                }
            }
            "skill" if self.in_skills => {
                if let Some(item) = self.item.as_mut() {
                    read_skill(item, e);
                }
            }
            "player" if self.conditions.is_open() => self
                .conditions
                .push_leaf(item_cond::player_condition(&attr_pairs(e))),
            _ => {}
        }
    }

    fn read_stat_value(&mut self, text: &str) {
        let (Some(item), Some(stat_type), Ok(value)) = (
            self.item.as_mut(),
            self.stat_type.as_deref().filter(|_| self.in_stats),
            text.parse::<f64>(),
        ) else {
            return;
        };
        match stat_type {
            "pAtkRange" => item.stats.atk_range = Some(value as i32),
            "randomDamage" => item.stats.random_damage = Some(value as i32),
            "sDef" => item.stats.shield_def = Some(value as i32),
            "rShld" => item.stats.shield_rate = Some(value as i32),
            _ => {
                if let Some(stat) = stat_from_xml(stat_type) {
                    item.stats.bonuses.push((stat, value));
                }
            }
        }
    }

    /// Returns the item if this was its end tag.
    fn close_tag(&mut self, e: &BytesEnd) -> Option<OpenItem> {
        match e.name().as_ref() {
            "item" => return self.item.take(),
            "stats" => self.in_stats = false,
            "stat" if self.in_stats => self.stat_type = None,
            "skills" => self.in_skills = false,
            "cond" | "conditions" => {
                if let (Some(condition), Some(item)) =
                    (self.conditions.finish(), self.item.as_mut())
                {
                    item.conditions.push(condition);
                }
            }
            group if self.conditions.is_open() => self.conditions.close_group(group),
            _ => {}
        }
        None
    }
}

fn open_item(e: &BytesStart) -> Option<OpenItem> {
    Some(OpenItem {
        id: attr_i32(e, "id")?,
        name: attr_str(e, "name").unwrap_or_default(),
        kind: match attr_str(e, "type").as_deref() {
            Some("Weapon") => ItemKind::Weapon,
            Some("Armor") => ItemKind::Armor,
            _ => ItemKind::Etc,
        },
        ..OpenItem::default()
    })
}

fn read_skill(item: &mut OpenItem, e: &BytesStart) {
    let (Some(id), Some(level)) = (attr_i32(e, "id"), attr_i32(e, "level")) else {
        return;
    };
    match attr_str(e, "type").as_deref() {
        Some("ON_ENCHANT_4") => item.worn_skills.on_enchant_4 = Some((id, level)),
        Some("ON_CRITICAL_SKILL") => item.worn_skills.on_critical = Some((id, level)),
        Some("ON_MAGIC_SKILL") => {
            item.worn_skills.on_magic = Some(MagicProcSkill {
                skill_id: id,
                skill_level: level,
                chance_percent: attr_f64(e, "type_chance").unwrap_or(100.0),
            });
        }
        _ => item.skills.push((id, level)),
    }
}

impl ParsedItems {
    fn add(&mut self, mut item: OpenItem) {
        let id = item.id;
        let settings = &item.settings;

        let armor_type = armor_type(item.kind, settings);
        if armor_type != ArmorType::None {
            self.armor_types.insert(id, armor_type);
        }
        let weapon_type = settings
            .text("weapon_type")
            .map_or(WeaponType::None, WeaponType::from_name);
        if weapon_type != WeaponType::None {
            self.weapon_types.insert(id, weapon_type);
        }
        // Only a weapon with a count above 0 can be charged with that kind of shot.
        let shots = (
            settings.number("soulshots", 0),
            settings.number("spiritshots", 0),
        );
        if shots != (0, 0) {
            self.weapon_shots.insert(id, shots);
        }
        if let Some(icon) = settings.text("icon") {
            self.icons.insert(id, icon.to_string());
        }

        item.worn_skills.equip_reuse_delay_seconds = settings.number("equip_reuse_delay", 0);
        if item.worn_skills != WornItemSkills::default() {
            self.worn_skills
                .insert(id, std::mem::take(&mut item.worn_skills));
        }
        let stats = std::mem::take(&mut item.stats);
        if !stats.bonuses.is_empty() || stats.atk_range.is_some() || stats.random_damage.is_some() {
            self.stats.insert(id, stats);
        }
        self.templates.insert(id, make_template(item));
    }
}

/// An armor without `armor_type` in the left hand is a shield.
fn armor_type(kind: ItemKind, settings: &ItemSettings) -> ArmorType {
    let named_type = settings
        .text("armor_type")
        .map_or(ArmorType::None, ArmorType::from_name);
    let is_shield = named_type == ArmorType::None
        && kind == ItemKind::Armor
        && settings.text("bodypart") == Some("lhand");
    if is_shield {
        ArmorType::Shield
    } else {
        named_type
    }
}

fn make_template(item: OpenItem) -> ItemTemplate {
    let settings = &item.settings;
    let is_quest_item = settings.flag("is_questitem", false);
    let body_part = slot_mask(settings.text("bodypart").unwrap_or("none"));
    let (type1, type2) = client_types(&item, body_part, is_quest_item);

    ItemTemplate {
        item_id: item.id,
        kind: item.kind,
        crystal_type: CrystalType::from_name(settings.text("crystal_type")),
        crystal_count: settings.number("crystal_count", 0),
        attack_radius: settings.damage_range_part(2, 40),
        attack_angle: settings.damage_range_part(3, 0),
        mp_consume: settings.number("mp_consume", 0),
        reduced_mp_consume: settings.number("reduced_mp_consume", 0),
        reduced_mp_consume_chance: settings.number("reduced_mp_consume_chance", 0),
        reuse_delay: settings.number("reuse_delay", 0),
        body_part,
        weight: settings.number("weight", 0),
        is_stackable: settings.flag("is_stackable", false),
        type1,
        type2,
        is_quest_item,
        is_sellable: settings.flag("is_sellable", true),
        trade_flags: TradeFlags {
            dropable: settings.flag("is_dropable", true),
            tradable: settings.flag("is_tradable", true),
            destroyable: settings.flag("is_destroyable", true),
            // Quest items can never be put into a warehouse.
            depositable: !is_quest_item && settings.flag("is_depositable", true),
        },
        duration: settings.number("duration", -1),
        price: settings.number("price", 0),
        handler: item_handler(settings.text("handler")),
        etc_item_type: EtcItemType::from_name(settings.text("etcitem_type")),
        enchant_enabled: settings.flag("enchant_enabled", false),
        is_magic_weapon: item.kind == ItemKind::Weapon && settings.flag("is_magic_weapon", false),
        immediate_effect: settings.flag("immediate_effect", false),
        ex_immediate_effect: settings.flag("ex_immediate_effect", false),
        default_action: ActionType::from_name(settings.text("default_action")),
        is_oly_restricted: settings.flag("is_oly_restricted", false),
        for_npc: settings.flag("for_npc", false),
        name: item.name,
        item_skills: item.skills,
        pre_conditions: item.conditions,
    }
}

/// The two item types that the client gets in its item packets.
fn client_types(item: &OpenItem, body_part: i32, is_quest_item: bool) -> (i32, i32) {
    match item.kind {
        ItemKind::Weapon => (TYPE1_WEAPON_RING_EARRING_NECKLACE, TYPE2_WEAPON),
        ItemKind::Armor => {
            let is_jewel = body_part == SLOT_NECK
                || (body_part & SLOT_L_EAR) != 0
                || (body_part & SLOT_L_FINGER) != 0;
            if is_jewel {
                (TYPE1_WEAPON_RING_EARRING_NECKLACE, TYPE2_ACCESSORY)
            } else {
                (TYPE1_SHIELD_ARMOR, TYPE2_SHIELD_ARMOR)
            }
        }
        ItemKind::Etc => {
            let type2 = if is_quest_item {
                TYPE2_QUEST
            } else if item.id == ADENA_ID || item.id == ANCIENT_ADENA_ID {
                TYPE2_MONEY
            } else {
                TYPE2_OTHER
            };
            (TYPE1_ITEM_QUESTITEM_ADENA, type2)
        }
    }
}

fn item_handler(name: Option<&str>) -> ItemHandler {
    match name {
        Some("ItemSkills") | Some("ItemSkillsTemplate") => ItemHandler::ItemSkills,
        Some("CharmOfCourage") => ItemHandler::CharmOfCourage,
        Some("Seed") => ItemHandler::Seed,
        Some("SoulShots") => ItemHandler::SoulShots,
        Some("SpiritShot") => ItemHandler::SpiritShot,
        Some("BlessedSpiritShot") => ItemHandler::BlessedSpiritShot,
        Some("EnchantScrolls") => ItemHandler::EnchantScrolls,
        Some("Recipes") => ItemHandler::Recipes,
        Some("StrategyGuide") => ItemHandler::StrategyGuide,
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
