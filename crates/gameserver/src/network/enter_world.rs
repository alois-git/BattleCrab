//! The packets sent when a player enters the world. Others of them are in
//! `server_packets.rs`, `game_loop::character::henna` and `game_loop::mail`.
//!
//! A packet starts with one byte for its number. For the extended ones this is `0xFE`,
//! followed by two bytes, the lower one first.

use commons::network::PacketWriter;

use crate::data::GameData;
use crate::data::item_data::template::ItemTemplate;
use crate::model::Player;
use crate::model::inventory::ItemInstance;
use crate::network::server_packets::opcodes;

const EX: u8 = 0xFE;

fn ex(sub: i16) -> PacketWriter {
    let mut w = PacketWriter::new();
    w.write_u8(EX);
    w.write_i16(sub);
    w
}

/// Writes one item, as in `ItemList`, `InventoryUpdate` and the other lists of items:
/// type1, object id, item id, count, type2, customType1, equipped, body part, enchant
/// level, customType2, augmentation and remaining mana.
pub(crate) fn write_item_entry(
    w: &mut PacketWriter,
    item: &ItemInstance,
    template: &ItemTemplate,
    equipped: bool,
) {
    w.write_i16(template.type1 as i16);
    w.write_i32(item.object_id);
    w.write_i32(item.item_id);
    w.write_i32(item.count.clamp(0, i32::MAX as i64) as i32);
    w.write_i16(template.type2 as i16);
    w.write_i16(item.custom_type1 as i16);
    w.write_i16(equipped as i16);
    w.write_i32(template.body_part);
    w.write_i16(item.enchant_level as i16);
    w.write_i16(item.custom_type2 as i16);
    w.write_i32(item_augmentation_id(item));
    w.write_i32(item.mana_left);
}

/// The augmentation of the item, or 0.
pub(crate) fn item_augmentation_id(item: &ItemInstance) -> i32 {
    item.augmentation_id
}

/// The items of an inventory with their templates. Items without a template are left out.
pub(crate) fn templated_items<'a>(
    inventory: &'a crate::model::inventory::Inventory,
    data: &'a GameData,
) -> impl Iterator<Item = (&'a ItemInstance, &'a ItemTemplate)> {
    inventory
        .items()
        .iter()
        .filter_map(|item| data.item_data.get(item.item_id).map(|t| (item, t)))
}

// ---- plain packets ----

/// All items of the player (0x1B), including quest items. `open` also opens the inventory
/// window. It is false when entering the world and true when the player asked for it.
pub fn item_list(
    inventory: &crate::model::inventory::Inventory,
    data: &GameData,
    open: bool,
) -> Vec<u8> {
    let entries: Vec<_> = templated_items(inventory, data).collect();
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ITEM_LIST);
    w.write_i16(i16::from(open)); // show window
    w.write_i16(entries.len() as i16);
    for (item, template) in &entries {
        let equipped = inventory.paperdoll_slot_of(item.object_id).is_some();
        write_item_entry(&mut w, item, template, equipped);
    }
    w.into_bytes()
}

/// Shows a GM the inventory of a player or pet (0x94): the owner's name, the size of the
/// inventory, a constant 1 and the items.
pub fn gm_view_item_list(
    name: &str,
    inventory: &crate::model::inventory::Inventory,
    data: &GameData,
    inventory_limit: i32,
) -> Vec<u8> {
    let entries: Vec<_> = templated_items(inventory, data).collect();
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::GM_VIEW_ITEM_LIST);
    w.write_string(name);
    w.write_i32(inventory_limit);
    w.write_i16(1); // "show window ??"
    w.write_i16(entries.len() as i16);
    for (item, template) in &entries {
        let equipped = inventory.paperdoll_slot_of(item.object_id).is_some();
        write_item_entry(&mut w, item, template, equipped);
    }
    w.into_bytes()
}

/// Changes to the inventory (0x27). Each has a type: 1 added, 2 changed, 3 removed. For 1
/// the client creates a new slot, and for 2 it updates the existing one, so the type must
/// be right.
///
/// `inventory` tells whether an item is equipped. Without one, items count as not equipped.
pub fn inventory_update_changes(
    data: &GameData,
    inventory: Option<&crate::model::inventory::Inventory>,
    changes: &[crate::model::inventory::ItemChange],
) -> Vec<u8> {
    use crate::model::inventory::ItemChange;
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::INVENTORY_UPDATE);
    w.write_i16(changes.len() as i16);
    for change in changes {
        let (kind, item) = match change {
            ItemChange::Added(item) => (1i16, item),
            ItemChange::Modified(item) => (2i16, item),
            ItemChange::Removed(item) => (3i16, item),
        };
        let Some(template) = data.item_data.get(item.item_id) else {
            continue;
        };
        let equipped = kind != 3
            && inventory.is_some_and(|inv| inv.paperdoll_slot_of(item.object_id).is_some());
        w.write_i16(kind);
        write_item_entry(&mut w, item, template, equipped);
    }
    w.into_bytes()
}

/// The skills of the player (0x58): for each whether it is passive, its level, its id and
/// whether it is disabled, which is never the case here.
pub fn skill_list(
    skills: &crate::model::components::skills::SkillBook,
    enchants: &crate::model::components::skills::SkillEnchants,
    clan_skills: &crate::model::components::skills::ClanSkills,
    option_skills: &crate::model::components::skills::OptionSkills,
    data: &GameData,
) -> Vec<u8> {
    // The list also contains the skills from the clan and from augmented weapons. If a
    // skill comes from several of them, the player's own level counts.
    let mut merged: std::collections::HashMap<i32, i32> = skills.0.clone();
    for (&id, &lvl) in &clan_skills.0 {
        merged.entry(id).or_insert(lvl);
    }
    for (&id, &lvl) in &option_skills.0 {
        merged.entry(id).or_insert(lvl);
    }
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SKILL_LIST);
    w.write_i32(merged.len() as i32);
    for (&skill_id, &level) in &merged {
        let skill = data.skill_data.get(skill_id, level);
        let passive = skill
            .is_some_and(|s| s.operate_type == crate::model::skill::target::OperateType::Passive);
        // An enchanted skill shows its enchant level instead: 101 to 130 for the first
        // route and 141 to 170 for the second.
        let shown_level = enchants
            .0
            .get(&skill_id)
            .copied()
            .filter(|&sub| sub > 0)
            .unwrap_or(level);
        w.write_i32(passive as i32);
        w.write_i32(shown_level);
        w.write_i32(skill_id);
        w.write_u8(0); // disabled
    }
    w.into_bytes()
}

/// Turns an effect of the map on or off (0xCF), such as that of a castle gate. For
/// `//event_trigger`.
pub fn event_trigger(emitter_id: i32, enabled: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EVENT_TRIGGER);
    w.write_i32(emitter_id);
    w.write_u8(enabled as u8);
    w.into_bytes()
}

/// What kind of skills `AcquireSkillList` has.
pub mod acquire_skill_type {
    pub const CLASS: i32 = 0;
    pub const FISHING: i32 = 1;
    pub const PLEDGE: i32 = 2;
}

/// One skill in `AcquireSkillList`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcquireSkillRow {
    pub id: i32,
    pub next_level: i32,
    pub max_level: i32,
    pub sp_cost: i32,
    /// 0 for class and fishing skills. For a clan skill it is the rank a member needs.
    pub requirements: i32,
}

/// The skills that can be learned from a trainer (0x8A). Returns `None` for an empty list,
/// which is not sent.
pub fn acquire_skill_list(skill_type: i32, rows: &[AcquireSkillRow]) -> Option<Vec<u8>> {
    if rows.is_empty() {
        return None;
    }
    let mut w = PacketWriter::new();
    w.write_u8(crate::network::server_packets::opcodes::ACQUIRE_SKILL_LIST);
    w.write_i32(skill_type);
    w.write_i32(rows.len() as i32);
    for r in rows {
        w.write_i32(r.id);
        w.write_i32(r.next_level);
        w.write_i32(r.max_level);
        w.write_i32(r.sp_cost);
        w.write_i32(r.requirements);
    }
    Some(w.into_bytes())
}

/// The class skills that the player can learn now.
pub fn class_acquire_skill_list(
    p: &Player,
    skills: &crate::model::components::skills::SkillBook,
    data: &GameData,
) -> Option<Vec<u8>> {
    let rows: Vec<AcquireSkillRow> = data
        .skill_trees
        .available_skills(p.class_id, p.level, &skills.0)
        .iter()
        .map(|s| AcquireSkillRow {
            id: s.skill_id,
            next_level: s.skill_level,
            max_level: s.skill_level,
            sp_cost: s.level_up_sp.min(i32::MAX as i64) as i32,
            requirements: 0,
        })
        .collect();
    acquire_skill_list(acquire_skill_type::CLASS, &rows)
}

/// The icons for the player's state (0xF3): charges, the penalties for weight and for the
/// grade of items, and the level of the Death Penalty (skill 5076).
pub fn etc_status_update(
    charges: i32,
    weight_penalty: i32,
    weapon_grade_penalty: i32,
    armor_grade_penalty: i32,
    message_refusal: bool,
    has_charm_of_courage: bool,
    death_penalty_level: i32,
) -> Vec<u8> {
    // Seven numbers: charges, weight penalty, chat ban, danger area, grade penalty, Charm
    // of Courage and Death Penalty.
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ETC_STATUS_UPDATE);
    w.write_i32(charges);
    w.write_i32(weight_penalty);
    w.write_i32(message_refusal as i32);
    w.write_i32(0); // danger area
    w.write_i32((weapon_grade_penalty > 0 || armor_grade_penalty > 0) as i32);
    w.write_i32(has_charm_of_courage as i32);
    w.write_i32(death_penalty_level);
    w.into_bytes()
}

/// One bit for each quest id from 0 to 1023.
const COMPLETED_QUESTS_BYTES: usize = 128;

/// The quests that the player has started, with their progress (0x80), and a bit for each
/// completed quest.
pub fn quest_list(
    quests: &crate::model::components::social::Quests,
    registry: &crate::game_loop::quests::QuestRegistry,
) -> Vec<u8> {
    let mut active: Vec<(i32, i32)> = Vec::new();
    let mut completed = [0u8; COMPLETED_QUESTS_BYTES];
    for (name, qs) in &quests.0 {
        let Some(quest_id) = registry.quest_id(name) else {
            continue;
        };
        if quest_id <= 0 {
            continue;
        }
        if qs.is_started() {
            active.push((quest_id, qs.cond_bit_set()));
        } else if qs.is_completed()
            && let Some(byte) = completed.get_mut(quest_id as usize / 8)
        {
            *byte |= 1 << (quest_id % 8);
        }
    }
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::QUEST_LIST);
    w.write_i16(active.len() as i16);
    for (id, cond) in active {
        w.write_i32(id);
        w.write_i32(cond);
    }
    w.write_bytes(&completed);
    w.into_bytes()
}

/// Whether the buff is a healing potion. These have a short icon of their own.
pub fn is_short_buff(buff: &crate::model::skill::active_buff::ActiveBuff) -> bool {
    buff.abnormal_type == "HP_RECOVER"
}

/// The player's buffs and debuffs (0x7F): for each the skill, its level and the remaining
/// seconds, or -1 if it lasts for ever. `now_tick` is `world.tick`, with 10 ticks per
/// second.
pub fn abnormal_status_update(
    buffs: &crate::model::components::skills::Buffs,
    now_tick: u64,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ABNORMAL_STATUS_UPDATE);
    let shown = buffs_with_icon(buffs, now_tick);
    w.write_i16(shown.len() as i16);
    for (skill_id, level, remaining_secs) in shown {
        w.write_i32(skill_id);
        w.write_i16(level as i16);
        w.write_i32(remaining_secs);
    }
    w.into_bytes()
}

/// `(skill id, level, remaining seconds)` of each buff with an icon in the buff list.
///
/// Passive effects such as the grade penalty have no icon. Healing potions are sent with
/// `ShortBuffStatusUpdate` instead.
pub fn buffs_with_icon(
    buffs: &crate::model::components::skills::Buffs,
    now_tick: u64,
) -> Vec<(i32, i32, i32)> {
    buffs
        .0
        .iter()
        .filter(|b| !b.passive && b.displayed && !is_short_buff(b))
        .map(|buff| {
            let remaining_secs = if buff.expires_at_tick == u64::MAX {
                -1
            } else {
                (buff.expires_at_tick.saturating_sub(now_tick) / 10) as i32
            };
            (buff.skill_id, buff.skill_level, remaining_secs)
        })
        .collect()
}

/// Tells the client that the character stands where it is (0x01). The target equals the
/// current position.
pub fn move_to_location(
    object_id: i32,
    pos: &crate::model::components::space::Position,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::CHAR_MOVE_TO_LOCATION);
    w.write_i32(object_id);
    w.write_i32(pos.x);
    w.write_i32(pos.y);
    w.write_i32(pos.z);
    w.write_i32(pos.x);
    w.write_i32(pos.y);
    w.write_i32(pos.z);
    w.into_bytes()
}

/// `SystemMessage` with no parameters (e.g. the welcome message id 34).
pub fn system_message(message_id: i16) -> Vec<u8> {
    crate::network::server_packets::system_message_with(message_id, &[])
}

/// System message id `WELCOME_TO_THE_WORLD_OF_LINEAGE_II`.
pub const SM_WELCOME: i16 = 34;

// ---- extended packets ----

/// The limits of the player's inventory, warehouse, clan warehouse, private stores and
/// recipe books, and the extra inventory slots (0xFE 0x2E).
pub fn ex_storage_max_count(
    race: i32,
    is_gm: bool,
    cfg: &crate::config::CharacterConfig,
    mods: &crate::model::components::stats::StatModifiers,
) -> Vec<u8> {
    use crate::model::stats::Stat;
    let is_dwarf = race == crate::enums::Race::Dwarf as i32;
    let f = |stat: Stat, base: i32| {
        crate::model::stat_finalize::finalize(mods, stat, base as f64) as i32
    };
    let mut w = ex(opcodes::EX_STORAGE_MAX_COUNT);
    w.write_i32(f(
        Stat::InventoryNormal,
        cfg.inventory_limit_for(race, is_gm),
    ));
    w.write_i32(f(Stat::StoragePrivate, if is_dwarf { 120 } else { 100 }));
    w.write_i32(150); // `WAREHOUSE_SLOTS_CLAN`
    w.write_i32(f(Stat::TradeSell, if is_dwarf { 4 } else { 3 }));
    w.write_i32(f(Stat::TradeBuy, if is_dwarf { 5 } else { 4 }));
    w.write_i32(f(Stat::RecipeDwarven, cfg.dwarf_recipe_limit));
    w.write_i32(f(Stat::RecipeCommon, cfg.common_recipe_limit));
    // Only the bonus.
    w.write_i32(f(Stat::InventoryNormal, 0));
    w.into_bytes()
}

/// Turns the automatic use of a shot on or off (0xFE 0x12).
pub fn ex_auto_soul_shot(item_id: i32, enable: bool) -> Vec<u8> {
    let mut w = ex(opcodes::EX_AUTO_SOUL_SHOT);
    w.write_i32(item_id);
    w.write_i32(enable as i32);
    w.into_bytes()
}
