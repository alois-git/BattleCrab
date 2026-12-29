//! The enter-world packet burst (`EnterWorld.runImpl`). Inventory is real as
//! of G5, skills as of G6, shortcuts/macros as of G9.6, friends as of G10,
//! quest lists as of G11, hennas as of G16 and mail as of G30 (those builders
//! live in `server_packets.rs`, `game_loop::character::henna` and `game_loop::mail`);
//! stat/position/action/item packets carry real values.
//!
//! Opcodes: plain packets use a single-byte id; extended packets use `0xFE` +
//! a 2-byte little-endian sub-opcode.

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

/// CT_0 `AbstractItemPacket.writeItem`, shared by `ItemList`,
/// `InventoryUpdate` and the other item lists: type1, object id, display id,
/// count (int), type2, customType1, equipped, body-part mask, enchant,
/// customType2, augmentation id, mana.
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

/// CT_0 `ItemInfo.getAugmentationBonus`: the augmentation id, 0 when none.
pub(crate) fn item_augmentation_id(item: &ItemInstance) -> i32 {
    item.augmentation_id
}

/// Every inventory item paired with its template, dropping ids with no
/// template row. The four item-list packets (`ItemList`, `GMViewItemList`,
/// `ExQuestItemList`, `PetItemList`) all start here and differ only in the
/// quest-item filter they layer on top.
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

/// CT_0 `ItemList`. Interlude has no separate quest inventory packet, so every
/// item (quest items included) goes in the one list. `open` is Java's
/// `_showWindow`: the enter-world burst sends it false; a client
/// `RequestItemList` sends it true so the client pops the inventory window.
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

/// CT_0 `GMViewItemList` — the GM inventory dump of a player or pet: the
/// owner's name, its `getInventoryLimit()`, a constant 1 ("show window"), then
/// every inventory item as an `AbstractItemPacket.writeItem` row.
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
    w.write_i16(1); // "show window ??" (Java constant)
    w.write_i16(entries.len() as i16);
    for (item, template) in &entries {
        let equipped = inventory.paperdoll_slot_of(item.object_id).is_some();
        write_item_entry(&mut w, item, template, equipped);
    }
    w.into_bytes()
}

/// `InventoryUpdate` (0x21) from [`ItemChange`]s — the one builder every
/// inventory delta goes through. The change type is the variant (1 = added,
/// 2 = modified, 3 = removed), decided where the mutation happened; Java picks
/// the same way in `PlayerInventory.addItem`:
///
/// ```java
/// if (item.isStackable() && (item.getCount() > count)) playerIU.addModifiedItem(item);
/// else                                                 playerIU.addNewItem(item);
/// ```
///
/// and the add/modify distinction is load-bearing — type 1 tells the client to
/// create the inventory slot, type 2 only refreshes one it already has.
/// `inventory` supplies the equipped flag (an arrow stack still on the
/// paperdoll, an enchant landing on a worn piece); a `Removed` instance is by
/// definition off the paperdoll, and the entry falls back to unequipped when
/// the owner has no inventory at all.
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

/// `SkillList` (0x5F), one entry per known skill (Java `Player.sendSkillList`
/// via `SkillList.addSkill`): passive flag, level, sub-level, id, reuse-delay
/// group (`Skill.reuseDelayGroup`, -1 when ungrouped), disabled (clan
/// reputation gate — always false, no clans yet), enchanted (always false).
pub fn skill_list(
    skills: &crate::model::components::skills::SkillBook,
    enchants: &crate::model::components::skills::SkillEnchants,
    clan_skills: &crate::model::components::skills::ClanSkills,
    option_skills: &crate::model::components::skills::OptionSkills,
    data: &GameData,
) -> Vec<u8> {
    // Java `sendSkillList` writes the player's own skills *and* everything it
    // added transiently with `addSkill(…, false)` — clan skills and the augment
    // options' active skills — in one list. Merge so an id present in more than
    // one source isn't double-written; the player's own level wins.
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
        // CT_0 `Player.sendSkillList`: an enchanted skill is listed at its
        // sub-level (`subLevel > 0 ? subLevel : displayLevel`), which on CT_0's
        // data is already the Interlude enchant level (101–130 route 1,
        // 141–170 route 2).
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

/// `OnEventTrigger` (0xCF) — toggle a client-side emitter (bridges, castle
/// gates FX, …). `//event_trigger`'s payload.
pub fn event_trigger(emitter_id: i32, enabled: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EVENT_TRIGGER);
    w.write_i32(emitter_id);
    w.write_u8(enabled as u8);
    w.into_bytes()
}

/// CT_0 `AcquireSkillType` ordinals — the first field of `AcquireSkillList`.
pub mod acquire_skill_type {
    pub const CLASS: i32 = 0;
    pub const FISHING: i32 = 1;
    pub const PLEDGE: i32 = 2;
}

/// One `AcquireSkillList` row: CT_0 `AcquireSkillList.Skill`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcquireSkillRow {
    pub id: i32,
    pub next_level: i32,
    pub max_level: i32,
    pub sp_cost: i32,
    /// CT_0 `requirements`: `0` for class/fishing; the pledge rows carry
    /// `SkillLearn.getSocialClass().ordinal()`.
    pub requirements: i32,
}

/// CT_0 `AcquireSkillList` (0x8A). Java's `writeImpl` writes nothing at all
/// when the list is empty, so an empty list is `None`: nothing to send.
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

/// CT_0 `Folk.showSkillList`'s list half: the class skills the player can
/// learn now (`SkillTreeData.getAvailableSkills`), each as
/// `addSkill(id, level, level, sp, 0)`.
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

/// `EtcStatusUpdate` (0xF9). `death_penalty_level` is CT_0's
/// `DeathPenalty.getLevel()` (skill 5076); `charges` (G19, `Player.charges` — the Force resource), the
/// weight penalty (`refresh_weight_penalty`) and the weapon/armor grade-penalty
/// bytes (`refresh_expertise_penalty`) all carry real state.
pub fn etc_status_update(
    charges: i32,
    weight_penalty: i32,
    weapon_grade_penalty: i32,
    armor_grade_penalty: i32,
    message_refusal: bool,
    has_charm_of_courage: bool,
    death_penalty_level: i32,
) -> Vec<u8> {
    // CT_0 `EtcStatusUpdate`: seven ints — charges, weight penalty, chat
    // block, danger area, grade penalty (any), charm of courage, death penalty.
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

/// CT_0 `QuestList`: every started quest as `(id, cond-or-step-flags)`. No
/// completed-quest mask on this chronicle.
pub fn quest_list(
    quests: &crate::model::components::social::Quests,
    registry: &crate::game_loop::quests::QuestRegistry,
) -> Vec<u8> {
    let mut active: Vec<(i32, i32)> = Vec::new();
    for (name, qs) in &quests.0 {
        let Some(quest_id) = registry.quest_id(name) else {
            continue;
        };
        if quest_id <= 0 {
            continue;
        }
        if qs.is_started() {
            active.push((quest_id, qs.cond_bit_set()));
        }
    }
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::QUEST_LIST);
    w.write_i16(active.len() as i16);
    for (id, cond) in active {
        w.write_i32(id);
        w.write_i32(cond);
    }
    w.into_bytes()
}

/// CT_0 `Skill.isHealingPotionSkill`: an `HP_RECOVER` buff shows as the short
/// buff icon, not in the abnormal list.
pub fn is_short_buff(buff: &crate::model::skill::active_buff::ActiveBuff) -> bool {
    buff.abnormal_type == "HP_RECOVER"
}

/// CT_0 `AbnormalStatusUpdate`: one entry per shown buff — display id (int),
/// display level (short), remaining seconds (int, `-1` infinite). `now_tick`
/// is `world.tick` (10 ticks/s).
pub fn abnormal_status_update(
    buffs: &crate::model::components::skills::Buffs,
    now_tick: u64,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ABNORMAL_STATUS_UPDATE);
    // Passive stand-ins (grade penalties) drive stats but never show as an
    // abnormal icon; `displayed` is Java's `isDisplayedForEffected()`. A
    // healing potion (`HP_RECOVER`) goes to `ShortBuffStatusUpdate` instead
    // (CT_0 `EffectList.updateEffectIcons`).
    let shown = buffs
        .0
        .iter()
        .filter(|b| !b.passive && b.displayed && !is_short_buff(b));
    w.write_i16(shown.clone().count() as i16);
    for buff in shown {
        let remaining_secs = if buff.expires_at_tick == u64::MAX {
            -1
        } else {
            (buff.expires_at_tick.saturating_sub(now_tick) / 10) as i32
        };
        w.write_i32(buff.skill_id);
        w.write_i16(buff.skill_level as i16);
        w.write_i32(remaining_secs);
    }
    w.into_bytes()
}

/// `MoveToLocation` (0x2F): destination == current position (Java sends this on
/// enter so the client fixes the character's position).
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

/// CT_0 `ExStorageMaxCount`: inventory, warehouse, clan warehouse, private
/// sell, private buy, dwarven recipes, common recipes, extra inventory slots.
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
    // `getStat().getValue(Stat.INV_LIM, 0)` — the bonus alone.
    w.write_i32(f(Stat::InventoryNormal, 0));
    w.into_bytes()
}

/// CT_0 `ExAutoSoulShot`: item id, enabled.
pub fn ex_auto_soul_shot(item_id: i32, enable: bool) -> Vec<u8> {
    let mut w = ex(opcodes::EX_AUTO_SOUL_SHOT);
    w.write_i32(item_id);
    w.write_i32(enable as i32);
    w.into_bytes()
}
