//! The `RequestGMCommand` (0x6E) answer packets — a GM inspecting a player's
//! stats, clan, skills, quests, inventory or warehouse.
//!
//! CT_0 has seven; two live elsewhere (`GMViewItemList` in `enter_world`,
//! `GMViewPledgeInfo` in `clan`), and the five here complete the set. They are
//! read-only dumps: nothing in this file changes state, and the GM's own client
//! renders whichever window it asked for.

use commons::network::PacketWriter;

use super::{CharInfoState, opcodes, write_speeds};
use crate::data::GameData;
use crate::model::PlayerView;
use crate::model::inventory::{ItemInstance, PaperdollSlot};

/// CT_0 `GMViewCharacterInfo` paperdoll order (object ids, then item ids):
/// the `UserInfo` order, `RHand` repeated for the two-handed slot and the face
/// slot last (CT_0's `PAPERDOLL_FACE` is the port's `Hair2`).
const GM_VIEW_PAPERDOLL_ORDER: [PaperdollSlot; 17] = [
    PaperdollSlot::Under,
    PaperdollSlot::REar,
    PaperdollSlot::LEar,
    PaperdollSlot::Neck,
    PaperdollSlot::RFinger,
    PaperdollSlot::LFinger,
    PaperdollSlot::Head,
    PaperdollSlot::RHand,
    PaperdollSlot::LHand,
    PaperdollSlot::Gloves,
    PaperdollSlot::Chest,
    PaperdollSlot::Legs,
    PaperdollSlot::Feet,
    PaperdollSlot::Cloak,
    PaperdollSlot::RHand,
    PaperdollSlot::Hair,
    PaperdollSlot::Hair2,
];

/// Java `CommonSkill.CREATE_DWARVEN` — `hasDwarvenCraft()`.
const CREATE_DWARVEN_SKILL_ID: i32 = 172;

/// Port of CT_0 `serverpackets/GMViewCharacterInfo` — the GM's read-only twin
/// of `UserInfo`. `state` supplies the load and attack-speed multiplier the
/// `UserInfo` path already computes.
pub fn gm_view_character_info(v: &PlayerView, state: &CharInfoState, is_gm: bool) -> Vec<u8> {
    let PlayerView {
        p,
        pos,
        vitals,
        pvitals,
        base,
        speeds,
        collision,
        combat,
        inventory,
        skills,
        ..
    } = v;
    let mut w = PacketWriter::with_capacity(512);
    w.write_u8(opcodes::GM_VIEW_CHARACTER_INFO);
    w.write_i32(pos.x);
    w.write_i32(pos.y);
    w.write_i32(pos.z);
    w.write_i32(pos.heading);
    w.write_i32(p.object_id);
    w.write_string(&p.name);
    w.write_i32(p.race);
    w.write_i32(i32::from(p.is_female));
    w.write_i32(p.class_id);
    w.write_i32(p.level);
    w.write_i64(p.exp);
    w.write_i32(base.str_);
    w.write_i32(base.dex);
    w.write_i32(base.con);
    w.write_i32(base.int_);
    w.write_i32(base.wit);
    w.write_i32(base.men);
    w.write_i32(vitals.max_hp);
    w.write_i32(vitals.cur_hp as i32);
    w.write_i32(vitals.max_mp);
    w.write_i32(vitals.cur_mp as i32);
    w.write_i32(p.sp as i32);
    w.write_i32(state.current_load);
    w.write_i32(state.max_load);
    w.write_i32(p.pk_kills);
    for slot in GM_VIEW_PAPERDOLL_ORDER {
        w.write_i32(inventory.paperdoll_object_id(slot));
    }
    for slot in GM_VIEW_PAPERDOLL_ORDER {
        w.write_i32(inventory.paperdoll_item_id(slot));
    }
    // "c6 new h's" — 34 zero shorts.
    for _ in 0..34 {
        w.write_i16(0);
    }
    w.write_i32(combat.p_atk as i32);
    w.write_i32(combat.p_atk_spd);
    w.write_i32(combat.p_def as i32);
    w.write_i32(combat.evasion);
    w.write_i32(combat.accuracy);
    w.write_i32(combat.crit_hit as i32);
    w.write_i32(combat.m_atk as i32);
    w.write_i32(combat.m_atk_spd);
    w.write_i32(combat.p_atk_spd); // CT_0 writes the physical speed again here
    w.write_i32(combat.m_def as i32);
    w.write_i32(i32::from(v.pvp_flag));
    w.write_i32(p.karma());
    write_speeds(&mut w, p, speeds);
    w.write_f64(speeds.client_move_multiplier());
    w.write_f64(state.atk_speed_multiplier);
    w.write_f64(collision.radius);
    w.write_f64(collision.height);
    w.write_i32(p.hair_style);
    w.write_i32(p.hair_color);
    w.write_i32(p.face);
    w.write_i32(i32::from(is_gm)); // "builder level"
    w.write_string(&p.title);
    w.write_i32(p.clan_id);
    w.write_i32(p.clan_crest_id);
    w.write_i32(p.ally_id);
    w.write_u8(p.mount_type);
    w.write_u8(p.store_type);
    w.write_u8(u8::from(
        skills
            .0
            .get(&CREATE_DWARVEN_SKILL_ID)
            .is_some_and(|&lvl| lvl >= 1),
    ));
    w.write_i32(p.pk_kills);
    w.write_i32(p.pvp_kills);
    w.write_i16(p.rec_left as i16);
    w.write_i16(p.rec_have as i16);
    w.write_i32(p.class_id);
    w.write_i32(0); // "special effects? circles around player..."
    w.write_i32(pvitals.max_cp);
    w.write_i32(pvitals.cur_cp as i32);
    w.write_u8(u8::from(speeds.running));
    w.write_u8(321u32 as u8); // CT_0's literal 321, truncated to a byte
    w.write_i32(i32::from(p.pledge_class));
    w.write_u8(u8::from(p.is_noble));
    w.write_u8(u8::from(p.is_hero));
    w.write_i32(p.name_color);
    w.write_i32(p.title_color);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/GMHennaInfo` — the target's dye totals (bytes,
/// in `INT, STR, CON, MEN, DEX, WIT` order), the class's henna slot count and
/// the worn dye ids.
pub fn gm_henna_info(values: [i32; 6], max_slots: i32, dye_ids: &[i32]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::GM_VIEW_HENNA_INFO);
    for v in values {
        w.write_u8(v as u8);
    }
    w.write_i32(max_slots);
    w.write_i32(dye_ids.len() as i32);
    for &id in dye_ids {
        w.write_i32(id);
        w.write_i32(1);
    }
    w.into_bytes()
}

/// One row of [`gm_view_skill_info`].
pub struct GmSkillRow {
    pub id: i32,
    pub level: i32,
    pub passive: bool,
    pub clan_skill: bool,
    pub enchantable: bool,
}

/// Port of CT_0 `serverpackets/GMViewSkillInfo`.
///
/// `clan_disabled` is Java's `clan != null && clan.getReputationScore() < 0`,
/// computed once for the whole list and applied only to clan skills — a clan
/// in reputation debt has its granted skills greyed out.
pub fn gm_view_skill_info(name: &str, skills: &[GmSkillRow], clan_disabled: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::GM_VIEW_SKILL_INFO);
    w.write_string(name);
    w.write_i32(skills.len() as i32);
    for s in skills {
        w.write_i32(i32::from(s.passive));
        w.write_i32(s.level);
        w.write_i32(s.id);
        w.write_u8(u8::from(clan_disabled && s.clan_skill));
        w.write_u8(u8::from(s.enchantable));
    }
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/GmViewQuestInfo` — every started quest and its
/// condition, then the target's quest items (object id, item id, count,
/// body-part mask).
pub fn gm_view_quest_info(
    name: &str,
    quests: &[(i32, i32)],
    quest_items: &[ItemInstance],
    data: &GameData,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::GM_VIEW_QUEST_LIST);
    w.write_string(name);
    w.write_i16(quests.len() as i16);
    for &(id, cond) in quests {
        w.write_i32(id);
        w.write_i32(cond);
    }
    w.write_i16(quest_items.len() as i16);
    for item in quest_items {
        w.write_i32(item.object_id);
        w.write_i32(item.item_id);
        w.write_i32(item.count.clamp(0, i32::MAX as i64) as i32);
        w.write_i32(data.item_data.get(item.item_id).map_or(0, |t| t.body_part));
    }
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/GMViewWarehouseWithdrawList` — the target's (or
/// clan's) warehouse in CT_0's own item layout: equipables carry their body
/// part, enchant and — for weapons — shot counts and augmentation halves.
pub fn gm_view_warehouse_withdraw_list(
    name: &str,
    adena: i64,
    items: &[ItemInstance],
    data: &GameData,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::GM_VIEW_WAREHOUSE_WITHDRAW_LIST);
    w.write_string(name);
    w.write_i32(adena.clamp(0, i32::MAX as i64) as i32);
    let listed: Vec<_> = items
        .iter()
        .filter_map(|i| data.item_data.get(i.item_id).map(|t| (i, t)))
        .collect();
    w.write_i16(listed.len() as i16);
    for (item, t) in listed {
        w.write_i16(t.type1 as i16);
        w.write_i32(item.object_id);
        w.write_i32(item.item_id);
        w.write_i32(item.count.clamp(0, i32::MAX as i64) as i32);
        w.write_i16(t.type2 as i16);
        w.write_i16(item.custom_type1 as i16);
        if t.is_equipable() {
            w.write_i32(t.body_part);
            w.write_i16(item.enchant_level as i16);
            if t.kind == crate::data::item_data::kinds::ItemKind::Weapon {
                w.write_i16(data.item_data.soulshot_count(item.item_id) as i16);
                w.write_i16(data.item_data.spiritshot_count(item.item_id) as i16);
                // `0x0000FFFF & augmentationId`, `augmentationId >> 16`.
                let [stat12, stat34] = item.augment_options();
                w.write_i32(stat12);
                w.write_i32(stat34);
            } else {
                w.write_i16(0);
                w.write_i16(0);
                w.write_i32(0);
                w.write_i32(0);
            }
        }
        w.write_i32(0);
    }
    w.into_bytes()
}
