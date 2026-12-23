//! Port of CT_0 `EnchantItemGroupsData` + `EnchantItemData`
//! (`data/EnchantItemGroups.xml`, `data/EnchantItemData.xml`): the enchant
//! scrolls and their success chances.
//!
//! The chance for an item under a scroll is resolved the way
//! `EnchantScroll.getChance` / `EnchantItemGroupsData.getItemGroup` do:
//!
//! 1. The scroll group is the scroll's `scrollGroupId` (default 0), or the
//!    `altScrollGroupId` of the scroll's `<item>` row for that item. CT_0
//!    ships one group, `0`.
//! 2. The group's `<enchantRate>` rows are walked in document order; the first
//!    whose `slot` mask intersects the item's body part, whose `magicWeapon`
//!    flag matches and (if given) whose `itemId` set contains the item wins
//!    (`EnchantRateItem.validate` + `EnchantScrollGroup.getRateGroup`).
//! 3. That row names an `<enchantRateGroup>`; its `<current enchant="min-max"
//!    chance=…>` ranges give the chance for the current enchant level
//!    (`EnchantItemGroup.getChance`).
//!
//! Every CT_0 scroll is listed in `EnchantItemData.xml` with its `targetGrade`
//! and, optionally, `maxEnchant` (default 65535) and `bonusRate`. There are no
//! support items, no safe levels and no random success step: a success is
//! always `+1`.

use std::collections::HashMap;

use quick_xml::events::Event;
use tracing::info;

use super::item_data::kinds::CrystalType;
use super::item_data::slot_mask;
use super::item_data::template::ItemTemplate;
use crate::data::xml;
use crate::data::xml::attr_str as attr;

pub const GROUPS_FILE: &str = "data/EnchantItemGroups.xml";
pub const ITEMS_FILE: &str = "data/EnchantItemData.xml";

/// One `<current enchant="min-max" chance=…>` row (Java `RangeChanceHolder`).
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct RangeChance {
    min: i32,
    max: i32,
    chance: f64,
}

/// An `<enchantRateGroup>`: a named ladder of per-enchant-level chances
/// (Java `EnchantItemGroup`).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
struct EnchantItemGroup {
    chances: Vec<RangeChance>,
}

impl EnchantItemGroup {
    /// `EnchantItemGroup.getChance(index)`: the first range containing `index`,
    /// else the last range's chance, else `-1` when the group is empty.
    fn chance(&self, index: i32) -> f64 {
        if let Some(h) = self.chances.iter().find(|h| h.min <= index && index <= h.max) {
            return h.chance;
        }
        self.chances.last().map_or(-1.0, |h| h.chance)
    }
}

/// One `<enchantRate group=…>` binding inside a scroll group (Java
/// `EnchantRateItem`): matches items by slot mask, magic-weapon flag and/or an
/// item-id set, and points at a named rate group.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
struct EnchantRateItem {
    group_name: String,
    /// OR of every `<item slot=…>` mask; `0` means "no slot restriction".
    slot: i32,
    /// `<item magicWeapon=…>`; `None` means "don't care".
    magic_weapon: Option<bool>,
    /// `<item itemId=…>` set; empty means "any item".
    item_ids: Vec<i32>,
}

impl EnchantRateItem {
    /// Java `EnchantRateItem.validate`.
    fn validate(&self, template: &ItemTemplate) -> bool {
        if !self.item_ids.is_empty() && !self.item_ids.contains(&template.item_id) {
            return false;
        }
        if self.slot != 0 && (template.body_part & self.slot) == 0 {
            return false;
        }
        self.magic_weapon.is_none_or(|m| m == template.is_magic_weapon)
    }
}

/// An `<enchantScrollGroup id=…>`: an ordered list of rate-item bindings
/// (Java `EnchantScrollGroup`).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
struct EnchantScrollGroup {
    rate_groups: Vec<EnchantRateItem>,
}

/// An `<enchant>` row (Java `EnchantScroll`). Its weapon / blessed / safe
/// flags come from the scroll item's `EtcItemType` at use time.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EnchantScroll {
    pub id: i32,
    /// `targetGrade`, matched against the item's `crystalTypePlus`.
    pub target_grade: CrystalType,
    /// `maxEnchant` (default 65535); `0` means no limit.
    pub max_enchant: i32,
    /// `bonusRate`: added to the group chance, capped at 100.
    pub bonus_rate: f64,
    /// `scrollGroupId` (default 0).
    pub scroll_group_id: i32,
    /// `<item id=… altScrollGroupId=…>` rows: the only items this scroll
    /// enchants when not empty, each with its scroll group.
    pub items: HashMap<i32, i32>,
}

impl EnchantScroll {
    /// The scroll group used for `item_id` (`_items.getOrDefault(id,
    /// _scrollGroupId)`).
    fn scroll_group_for(&self, item_id: i32) -> i32 {
        self.items.get(&item_id).copied().unwrap_or(self.scroll_group_id)
    }
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct EnchantData {
    item_groups: HashMap<String, EnchantItemGroup>,
    scroll_groups: HashMap<i32, EnchantScrollGroup>,
    scrolls: HashMap<i32, EnchantScroll>,
    /// `EnchantItemGroupsData._maxWeaponEnchant` / `_maxArmorEnchant` /
    /// `_maxAccessoryEnchant`: the ceilings `OverEnchantProtection` measures
    /// against. Java infers them from each `<enchantRateGroup>`'s **name**,
    /// taking the highest `enchant` range with a non-zero chance from every
    /// group whose name contains `WEAPON`, or one of
    /// `ACCESSORIES`/`RING`/`EARRING`/`NECK`, or neither (armour), then falls
    /// the accessory ceiling back to the armour one and adds one to each
    /// ([`Self::finish_max_enchants`]). 16 / 16 / 16 on CT_0's groups.
    pub max_weapon_enchant: i32,
    pub max_armor_enchant: i32,
    pub max_accessory_enchant: i32,
}

impl EnchantData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let mut data = Self::default();
        if let Ok(content) = std::fs::read_to_string(format!("{file_path}{GROUPS_FILE}")) {
            data.parse_groups(&content);
            data.finish_max_enchants();
        }
        if let Ok(content) = std::fs::read_to_string(format!("{file_path}{ITEMS_FILE}")) {
            data.parse_scrolls(&content);
        }
        info!(
            "EnchantData: Loaded {} rate groups, {} scroll groups, {} scrolls.",
            data.item_groups.len(),
            data.scroll_groups.len(),
            data.scrolls.len(),
        );
        data
    }

    pub fn empty() -> Self {
        Self::default()
    }

    /// Every scroll id in the file, sorted.
    #[cfg(test)]
    pub fn scroll_ids(&self) -> Vec<i32> {
        let mut v: Vec<i32> = self.scrolls.keys().copied().collect();
        v.sort_unstable();
        v
    }

    /// `EnchantItemData.getEnchantScroll`: the scroll row for `item_id`.
    pub fn scroll(&self, item_id: i32) -> Option<&EnchantScroll> {
        self.scrolls.get(&item_id)
    }

    /// `EnchantScroll.getChance`: the group chance for `target` at
    /// `current_enchant`, without the bonus rate. `-1` when the scroll group
    /// does not exist or no rate row matches the item (Java's two warning
    /// paths).
    pub fn chance(&self, scroll: &EnchantScroll, target: &ItemTemplate, current_enchant: i32) -> f64 {
        let Some(group) = self.scroll_groups.get(&scroll.scroll_group_for(target.item_id)) else {
            tracing::warn!("EnchantData: unknown enchant scroll group for scroll {}", scroll.id);
            return -1.0;
        };
        let Some(item_group) = group
            .rate_groups
            .iter()
            .find(|r| r.validate(target))
            .and_then(|r| self.item_groups.get(&r.group_name))
        else {
            tracing::warn!("EnchantData: no enchant item group for scroll {} and item {}", scroll.id, target.item_id);
            return -1.0;
        };
        item_group.chance(current_enchant)
    }

    /// `EnchantScroll.isValid` + `AbstractEnchantItem.isValid`:
    ///
    /// - a scroll with `<item>` rows enchants only those items; a scroll
    ///   without them refuses an item another scroll lists;
    /// - the target must be enchantable (`enchant_enabled` and not on
    ///   `EnchantBlackList`, which the caller resolves into `blacklisted`);
    /// - a weapon scroll fits weapons, an armour scroll armour and accessories;
    /// - the target must be below `maxEnchant` (when not 0);
    /// - the scroll's `targetGrade` must equal the target's `crystalTypePlus`.
    ///
    /// `scroll_is_weapon` is the scroll item's `EtcItemType::is_enchant_weapon`.
    pub fn is_valid(
        &self,
        scroll: &EnchantScroll,
        scroll_is_weapon: bool,
        target: &ItemTemplate,
        target_enchant: i32,
        blacklisted: bool,
    ) -> bool {
        if !scroll.items.is_empty() {
            if !scroll.items.contains_key(&target.item_id) {
                return false;
            }
        } else if self
            .scrolls
            .values()
            .any(|s| s.id != scroll.id && s.items.contains_key(&target.item_id))
        {
            return false;
        }
        if blacklisted || !target.is_enchantable() {
            return false;
        }
        let type_ok = match target.type2 {
            super::item_data::TYPE2_WEAPON => scroll_is_weapon,
            super::item_data::TYPE2_SHIELD_ARMOR | super::item_data::TYPE2_ACCESSORY => {
                !scroll_is_weapon
            }
            _ => false,
        };
        if !type_ok {
            return false;
        }
        if scroll.max_enchant != 0 && target_enchant >= scroll.max_enchant {
            return false;
        }
        scroll.target_grade == target.crystal_type.plus()
    }

    /// The `OverEnchantProtection` ceiling for an item, by `type2` (Java
    /// `getMaxWeaponEnchant` / `getMaxArmorEnchant` / `getMaxAccessoryEnchant`,
    /// compared with `enchantLevel > ceiling` in `EnterWorld`). `None` for a
    /// `type2` with no ceiling, and for a ceiling of 0, only possible when
    /// `EnchantItemGroups.xml` was never loaded (`EnchantData::empty`), since
    /// a load always ends with `+ 1`.
    pub fn max_enchant_for_type2(&self, type2: i32) -> Option<i32> {
        let ceiling = match type2 {
            crate::data::item_data::TYPE2_WEAPON => self.max_weapon_enchant,
            crate::data::item_data::TYPE2_ACCESSORY => self.max_accessory_enchant,
            crate::data::item_data::TYPE2_SHIELD_ARMOR => self.max_armor_enchant,
            _ => return None,
        };
        (ceiling > 0).then_some(ceiling)
    }

    // ---- parsing -------------------------------------------------------

    /// The tail of CT_0 `EnchantItemGroupsData.parseDocument`: with no
    /// accessory-named group the accessory ceiling takes the armour one, then
    /// every ceiling is raised by one ("max enchant values are set to current
    /// max enchant + 1"). On CT_0's groups (`*_WEAPON_GROUP` /
    /// `*ARMOR_GROUP`, highest non-zero row `3-15`) that is 16 / 16 / 16.
    fn finish_max_enchants(&mut self) {
        if self.max_accessory_enchant == 0 {
            self.max_accessory_enchant = self.max_armor_enchant;
        }
        self.max_weapon_enchant += 1;
        self.max_armor_enchant += 1;
        self.max_accessory_enchant += 1;
    }

    fn parse_groups(&mut self, content: &str) {
        // Which top-level block we're inside, plus the accumulator for it.
        let mut cur_group_name: Option<String> = None;
        let mut cur_group = EnchantItemGroup::default();
        let mut cur_scroll_id: Option<i32> = None;
        let mut cur_scroll = EnchantScrollGroup::default();
        let mut cur_rate: Option<EnchantRateItem> = None;

        for event in xml::events(content) {
            match event {
                Event::Start(e) | Event::Empty(e) => match e.name().as_ref() {
                    "enchantRateGroup" => {
                        cur_group_name = attr(&e, "name");
                        cur_group = EnchantItemGroup::default();
                    }
                    "current" => {
                        if let (Some(range), Some(chance)) = (
                            attr(&e, "enchant"),
                            attr(&e, "chance").and_then(|s| s.parse::<f64>().ok()),
                        ) && let Some((min, max)) = parse_range(&range)
                        {
                            cur_group.chances.push(RangeChance { min, max, chance });
                        }
                    }
                    "enchantScrollGroup" => {
                        cur_scroll_id = attr(&e, "id").and_then(|s| s.parse().ok());
                        cur_scroll = EnchantScrollGroup::default();
                    }
                    "enchantRate" => {
                        let mut r = EnchantRateItem::default();
                        r.group_name = attr(&e, "group").unwrap_or_default();
                        cur_rate = Some(r);
                    }
                    "item" => {
                        if let Some(r) = cur_rate.as_mut() {
                            if let Some(slot) = attr(&e, "slot") {
                                r.slot |= slot_mask(&slot);
                            }
                            if let Some(m) = attr(&e, "magicWeapon") {
                                r.magic_weapon = Some(m == "true");
                            }
                            if let Some(id) = attr(&e, "itemId").and_then(|s| s.parse().ok()) {
                                r.item_ids.push(id);
                            }
                        }
                    }
                    _ => {}
                },
                Event::End(e) => match e.name().as_ref() {
                    "enchantRateGroup" => {
                        if let Some(name) = cur_group_name.take() {
                            // Java's "Try to get a generic max value" block,
                            // which runs per `<current>` row; folded to the
                            // group's own maximum here, which is the same
                            // number.
                            let group_max = cur_group
                                .chances
                                .iter()
                                .filter(|c| c.chance > 0.0)
                                .map(|c| c.max)
                                .max()
                                .unwrap_or(0);
                            let upper = name.to_ascii_uppercase();
                            let slot = if upper.contains("WEAPON") {
                                &mut self.max_weapon_enchant
                            } else if ["ACCESSORIES", "RING", "EARRING", "NECK"]
                                .iter()
                                .any(|k| upper.contains(k))
                            {
                                &mut self.max_accessory_enchant
                            } else {
                                &mut self.max_armor_enchant
                            };
                            *slot = (*slot).max(group_max);
                            self.item_groups
                                .insert(name, std::mem::take(&mut cur_group));
                        }
                    }
                    "enchantRate" => {
                        if let Some(r) = cur_rate.take() {
                            cur_scroll.rate_groups.push(r);
                        }
                    }
                    "enchantScrollGroup" => {
                        if let Some(id) = cur_scroll_id.take() {
                            self.scroll_groups
                                .insert(id, std::mem::take(&mut cur_scroll));
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn parse_scrolls(&mut self, content: &str) {
        let mut cur: Option<EnchantScroll> = None;
        for event in xml::events(content) {
            match event {
                Event::Empty(e) if e.name().as_ref() == "enchant" => {
                    if let Some(s) = build_scroll(&e) {
                        self.scrolls.insert(s.id, s);
                    }
                }
                Event::Start(e) if e.name().as_ref() == "enchant" => {
                    cur = build_scroll(&e);
                }
                // `addItem(id, altScrollGroupId)`: a negative (or missing)
                // alternative group means the scroll's own group.
                Event::Start(e) | Event::Empty(e) if e.name().as_ref() == "item" => {
                    if let (Some(c), Some(id)) =
                        (cur.as_mut(), attr(&e, "id").and_then(|s| s.parse().ok()))
                    {
                        let alt: i32 = attr(&e, "altScrollGroupId")
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(-1);
                        let group = if alt > -1 { alt } else { c.scroll_group_id };
                        c.items.insert(id, group);
                    }
                }
                Event::End(e) if e.name().as_ref() == "enchant" => {
                    if let Some(c) = cur.take() {
                        self.scrolls.insert(c.id, c);
                    }
                }
                _ => {}
            }
        }
    }
}

fn build_scroll(e: &quick_xml::events::BytesStart) -> Option<EnchantScroll> {
    let int = |name: &str, default: i32| attr(e, name).and_then(|s| s.parse().ok()).unwrap_or(default);
    Some(EnchantScroll {
        id: attr(e, "id").and_then(|s| s.parse().ok())?,
        target_grade: CrystalType::from_name(attr(e, "targetGrade").as_deref()),
        max_enchant: int("maxEnchant", 65535),
        bonus_rate: attr(e, "bonusRate")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0),
        scroll_group_id: int("scrollGroupId", 0),
        items: HashMap::new(),
    })
}

/// `"0-2"` → `(0, 2)`, `"30-65535"` → `(30, 65535)`, `"5"` → `(5, 5)`.
fn parse_range(range: &str) -> Option<(i32, i32)> {
    if let Some((a, b)) = range.split_once('-') {
        Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
    } else {
        let n = range.trim().parse().ok()?;
        Some((n, n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::item_data::kinds::ItemKind;
    use crate::data::item_data::{
        SLOT_FULL_ARMOR, SLOT_HEAD, SLOT_R_HAND, TYPE2_SHIELD_ARMOR, TYPE2_WEAPON,
    };

    const DIST: &str = crate::data::DIST_GAME;

    /// Minimal template carrying only the fields the enchant resolver reads
    /// (item id, body part, type2, grade).
    fn template(item_id: i32, body_part: i32, type2: i32) -> ItemTemplate {
        ItemTemplate {
            trade_flags: Default::default(),
            pre_conditions: Vec::new(),
            is_oly_restricted: false,
            is_event_restricted: false,
            for_npc: false,
            change_weapon_id: 0,
            time: -1,
            duration: -1,
            immediate_effect: false,
            ex_immediate_effect: false,
            default_action: crate::data::item_data::kinds::ActionType::Other,
            item_id,
            name: String::new(),
            kind: if type2 == TYPE2_WEAPON {
                ItemKind::Weapon
            } else {
                ItemKind::Armor
            },
            crystal_type: CrystalType::D,
            crystal_count: 0,
            attack_radius: 40,
            attack_angle: 0,
            mp_consume: 0,
            reduced_mp_consume: 0,
            reduced_mp_consume_chance: 0,
            reuse_delay: 0,
            body_part,
            weight: 0,
            is_stackable: false,
            is_infinite: false,
            type1: 0,
            type2,
            is_quest_item: false,
            is_sellable: true,
            is_freightable: false,
            price: 0,
            handler: Default::default(),
            capsuled_items: Vec::new(),
            extractable_count_min: 0,
            extractable_count_max: 0,
            item_skills: Vec::new(),
            etc_item_type: crate::data::item_data::kinds::EtcItemType::Other,
            enchant_enabled: false,
            is_magic_weapon: false,
        }
    }

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.001
    }

    fn scroll(d: &EnchantData, id: i32) -> EnchantScroll {
        d.scroll(id).cloned().expect("scroll loaded")
    }

    // CT_0 `EnchantItemGroups.xml`: ARMOR / FIGHTER_WEAPON / MAGE_WEAPON
    // 0-2 => 100, 3-15 => 66, 16+ => 0; FULL_ARMOR 0-3 => 100, 4-15 => 66,
    // 16+ => 0.
    #[test]
    fn armor_group_chance_ladder() {
        let d = EnchantData::load_from(DIST);
        let s = scroll(&d, 956);
        let helm = template(100, SLOT_HEAD, TYPE2_SHIELD_ARMOR);
        for (enchant, want) in [
            (0, 100.0),
            (2, 100.0),
            (3, 66.0),
            (15, 66.0),
            (16, 0.0),
            (30, 0.0),
        ] {
            let got = d.chance(&s, &helm, enchant);
            assert!(
                approx(got, want),
                "helm @+{enchant}: got {got}, want {want}"
            );
        }
    }

    #[test]
    fn full_armor_group_is_distinct_from_armor() {
        let d = EnchantData::load_from(DIST);
        let s = scroll(&d, 956);
        // At +3 the two groups diverge: FULL_ARMOR still 100, ARMOR already 66.
        let full = template(101, SLOT_FULL_ARMOR, TYPE2_SHIELD_ARMOR);
        let chest = template(102, crate::data::item_data::SLOT_CHEST, TYPE2_SHIELD_ARMOR);
        assert!(approx(d.chance(&s, &full, 3), 100.0));
        assert!(approx(d.chance(&s, &chest, 3), 66.0));
        assert!(approx(d.chance(&s, &full, 4), 66.0));
    }

    #[test]
    fn weapon_group_chance() {
        let d = EnchantData::load_from(DIST);
        let s = scroll(&d, 955);
        let mut sword = template(103, SLOT_R_HAND, TYPE2_WEAPON);
        // Fighter/mage weapon groups share the same ladder.
        assert!(approx(d.chance(&s, &sword, 0), 100.0));
        assert!(approx(d.chance(&s, &sword, 5), 66.0));
        sword.is_magic_weapon = true;
        assert!(approx(d.chance(&s, &sword, 0), 100.0));
        assert!(approx(d.chance(&s, &sword, 16), 0.0));
    }

    /// CT_0 `EnchantItemGroupsData`: the highest non-zero row is `3-15` in
    /// every group (`4-15` for FULL_ARMOR), no group is accessory-named so
    /// the accessory ceiling takes the armour one, and each gets `+ 1`.
    #[test]
    fn over_enchant_ceilings_follow_java() {
        use crate::data::item_data::{TYPE2_ACCESSORY, TYPE2_MONEY};
        let d = EnchantData::load_from(DIST);
        assert_eq!(
            (
                d.max_weapon_enchant,
                d.max_armor_enchant,
                d.max_accessory_enchant
            ),
            (16, 16, 16)
        );
        assert_eq!(d.max_enchant_for_type2(TYPE2_WEAPON), Some(16));
        assert_eq!(d.max_enchant_for_type2(TYPE2_SHIELD_ARMOR), Some(16));
        assert_eq!(d.max_enchant_for_type2(TYPE2_ACCESSORY), Some(16));
        assert_eq!(d.max_enchant_for_type2(TYPE2_MONEY), None);
        // Nothing loaded: no ceiling at all, rather than Java's `0 + 1`.
        assert_eq!(
            EnchantData::empty().max_enchant_for_type2(TYPE2_WEAPON),
            None
        );
    }

    #[test]
    fn unknown_scroll_group_returns_error_sentinel() {
        let d = EnchantData::load_from(DIST);
        let mut s = scroll(&d, 956);
        s.scroll_group_id = 999;
        let helm = template(106, SLOT_HEAD, TYPE2_SHIELD_ARMOR);
        assert_eq!(d.chance(&s, &helm, 0), -1.0);
    }

    /// `altScrollGroupId` picks the group for one listed item; the scroll's
    /// own group stays the default.
    #[test]
    fn item_rows_carry_their_scroll_group() {
        let mut d = EnchantData::empty();
        d.parse_scrolls(
            r#"<list><enchant id="1" targetGrade="D" scrollGroupId="3"><item id="10" altScrollGroupId="7"/><item id="11"/></enchant></list>"#,
        );
        let s = scroll(&d, 1);
        assert_eq!(s.scroll_group_for(10), 7);
        assert_eq!(s.scroll_group_for(11), 3);
        assert_eq!(s.scroll_group_for(12), 3);
    }

    #[test]
    fn scrolls_parsed_from_item_data() {
        let d = EnchantData::load_from(DIST);
        // CT_0 `EnchantItemData.xml`: 30 `<enchant>` rows, no `<item>` rows.
        assert_eq!(d.scroll_ids().len(), 30);
        assert!(d.scrolls.values().all(|s| s.items.is_empty()));
        // Crystal Scroll: Enchant Weapon (Grade A): A grade, +100 bonus
        // rate, and no `maxEnchant`, so CT_0's default 65535.
        let s = scroll(&d, 731);
        assert_eq!(s.target_grade, CrystalType::A);
        assert_eq!(s.max_enchant, 65535);
        assert!(approx(s.bonus_rate, 100.0));
        // Blessed Scroll: Enchant Weapon (Grade A): capped at +16.
        let blessed = scroll(&d, 6569);
        assert_eq!(blessed.max_enchant, 16);
        assert!(approx(blessed.bonus_rate, 0.0));
        // The one explicit `scrollGroupId` (956) is the default group.
        assert_eq!(scroll(&d, 956).scroll_group_id, 0);
    }

    /// `AbstractEnchantItem.isValid`: grade, weapon/armour kind and the
    /// `maxEnchant` cap.
    #[test]
    fn validity_checks_grade_kind_and_cap() {
        let d = EnchantData::load_from(DIST);
        let weapon_d = scroll(&d, 955);
        let mut sword = template(103, SLOT_R_HAND, TYPE2_WEAPON);
        sword.enchant_enabled = true;
        assert!(d.is_valid(&weapon_d, true, &sword, 0, false));
        assert!(!d.is_valid(&weapon_d, true, &sword, 0, true), "blacklisted");
        assert!(!d.is_valid(&weapon_d, false, &sword, 0, false), "armour scroll on a weapon");
        assert!(!d.is_valid(&weapon_d, true, &sword, 16, false), "at maxEnchant 16");
        assert!(d.is_valid(&weapon_d, true, &sword, 15, false));
        let weapon_c = scroll(&d, 951);
        assert!(!d.is_valid(&weapon_c, true, &sword, 0, false), "grade");
        sword.enchant_enabled = false;
        assert!(!d.is_valid(&weapon_d, true, &sword, 0, false), "not enchantable");
    }
}
