//! Port of CT_0 `serverpackets/UserInfo` — the flat Interlude packet that tells
//! the client everything about its own character.

use commons::network::PacketWriter;

use crate::data::GameData;
use crate::model::inventory::PaperdollSlot;
use crate::network::server_packets::{CharInfoState, augmentation_id, write_speeds};

pub(crate) const OPCODE_USER_INFO: u8 = 0x04;

/// Crystallize: CT_0 writes `getSkillLevel(248) > 0` as the crystallize-button
/// byte.
const CRYSTALLIZE_SKILL_ID: i32 = 248;

/// CT_0 `UserInfo` paperdoll order (object ids, then display ids). `RHand`
/// repeats for the two-handed slot; the last is `PAPERDOLL_FACE`, which CT_0
/// never fills — the face accessory lives in `Hair2`, so that is what goes here.
const USER_INFO_PAPERDOLL_ORDER: [PaperdollSlot; 17] = [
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

/// CT_0 `UserInfo._relation`: clan leader `0x40`, siege attacker `0x180`,
/// siege defender `0x80`.
pub(crate) fn user_info_relation(p: &crate::model::Player) -> i32 {
    let mut relation = if p.clan_leader { 0x40 } else { 0 };
    match p.siege_state {
        1 => relation |= 0x180,
        2 => relation |= 0x80,
        _ => {}
    }
    relation
}

pub fn user_info(v: &crate::model::PlayerView, data: &GameData, state: &CharInfoState) -> Vec<u8> {
    let crate::model::PlayerView {
        skills,
        p,
        pos,
        vitals,
        pvitals,
        base,
        speeds,
        collision,
        combat,
        inventory,
        ..
    } = v;
    let mut w = PacketWriter::with_capacity(640);
    w.write_u8(OPCODE_USER_INFO);
    w.write_i32(pos.x);
    w.write_i32(pos.y);
    w.write_i32(pos.z);
    w.write_i32(state.vehicle.map_or(0, |(boat, _)| boat));
    w.write_i32(p.object_id);
    w.write_string(&p.name);
    w.write_i32(p.race);
    w.write_i32(p.is_female as i32);
    w.write_i32(p.base_class_id);
    w.write_i32(p.level);
    w.write_i64(p.exp);
    w.write_i32(base.str_);
    w.write_i32(base.dex);
    w.write_i32(base.con);
    w.write_i32(base.int_);
    w.write_i32(base.wit);
    w.write_i32(base.men);
    w.write_i32(vitals.max_hp);
    w.write_i32(vitals.cur_hp.round() as i32);
    w.write_i32(vitals.max_mp);
    w.write_i32(vitals.cur_mp.round() as i32);
    w.write_i32(p.sp as i32);
    w.write_i32(state.current_load);
    w.write_i32(state.max_load);
    let armed = inventory.paperdoll_item_id(PaperdollSlot::RHand) != 0;
    w.write_i32(if armed { 40 } else { 20 });

    for slot in USER_INFO_PAPERDOLL_ORDER {
        w.write_i32(inventory.paperdoll_object_id(slot));
    }
    for slot in USER_INFO_PAPERDOLL_ORDER {
        w.write_i32(inventory.paperdoll_item_id(slot));
    }

    // "c6 new h's" — zero shorts around the weapon's augmentation id, twice.
    let augment = augmentation_id(inventory, PaperdollSlot::RHand);
    for _ in 0..14 {
        w.write_i16(0);
    }
    w.write_i32(augment);
    for _ in 0..12 {
        w.write_i16(0);
    }
    w.write_i32(augment);
    for _ in 0..4 {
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
    w.write_i32(combat.p_atk_spd);
    w.write_i32(combat.m_def as i32);
    w.write_i32(v.pvp_flag as i32);
    w.write_i32(p.karma());
    write_speeds(&mut w, p, speeds);
    w.write_f64(speeds.client_move_multiplier());
    w.write_f64(state.atk_speed_multiplier);
    w.write_f64(collision.radius);
    w.write_f64(collision.height);
    w.write_i32(p.hair_style);
    w.write_i32(p.hair_color);
    w.write_i32(p.face);
    w.write_i32(p.is_gm(data) as i32); // builder level
    let title = if p.is_gm(data) && state.invisible {
        "[Invisible]"
    } else {
        p.title.as_str()
    };
    w.write_string(title);
    w.write_i32(p.clan_id);
    w.write_i32(p.clan_crest_id);
    w.write_i32(p.ally_id);
    w.write_i32(p.ally_crest_id);
    w.write_i32(user_info_relation(p));
    w.write_u8(p.mount_type);
    w.write_u8(p.store_type);
    let can_crystallize = skills
        .0
        .get(&CRYSTALLIZE_SKILL_ID)
        .is_some_and(|&lvl| lvl > 0);
    w.write_u8(can_crystallize as u8);
    w.write_i32(p.pk_kills);
    w.write_i32(p.pvp_kills);
    w.write_i16(state.cubics.len() as i16);
    for id in &state.cubics {
        w.write_i16(*id as i16);
    }
    w.write_u8(v.in_matching_room as u8);
    let mut abnormal = state.abnormal_mask;
    if state.invisible {
        abnormal |= crate::model::skill::abnormal::STEALTH_MASK;
    }
    w.write_i32(abnormal as i32);
    w.write_u8(v.in_water as u8);
    w.write_i32(p.clan_privs);
    w.write_i16(p.rec_left as i16);
    w.write_i16(p.rec_have as i16);
    w.write_i32(if p.mount_npc_id > 0 {
        p.mount_npc_id + 1_000_000
    } else {
        0
    });
    w.write_i16(state.inventory_limit as i16);
    w.write_i32(p.class_id);
    w.write_i32(0); // special effects
    w.write_i32(pvitals.max_cp);
    w.write_i32(pvitals.cur_cp as i32);
    w.write_u8(if p.is_mounted() {
        0
    } else {
        inventory.paperdoll_enchant_level(PaperdollSlot::RHand) as u8
    });
    w.write_u8(p.team);
    w.write_i32(state.clan_crest_large_id);
    w.write_u8(p.is_noble as u8);
    w.write_u8(p.hero_aura as u8);
    let (bait_x, bait_y, bait_z) = state.fishing_bait.unwrap_or((0, 0, 0));
    w.write_u8(state.fishing_bait.is_some() as u8);
    w.write_i32(bait_x);
    w.write_i32(bait_y);
    w.write_i32(bait_z);
    w.write_i32(p.name_color);
    w.write_u8(speeds.running as u8);
    w.write_i32(p.pledge_class as i32);
    w.write_i32(p.pledge_type);
    w.write_i32(p.title_color);
    w.write_i32(state.cursed_weapon_level as i32);
    w.into_bytes()
}

/// Read the abnormal-visual mask back out of a `UserInfo` (tests and tools):
/// it sits after the variable-length name, title and cubic list, so this walks
/// the packet rather than using a fixed offset.
pub fn abnormal_mask_of(pkt: &[u8]) -> u32 {
    let mut r = commons::network::PacketReader::new(&pkt[1..]);
    let skip = |r: &mut commons::network::PacketReader, n: usize| {
        for _ in 0..n {
            r.read_u8();
        }
    };
    skip(&mut r, 20);
    r.read_string();
    // race..exp (3 ints + int + long), stats (6), hp..load (8), range (1)
    skip(&mut r, 4 * 4 + 8 + 6 * 4 + 7 * 4 + 4);
    skip(&mut r, 17 * 4 * 2 + 14 * 2 + 4 + 12 * 2 + 4 + 4 * 2);
    skip(&mut r, 12 * 4 + 8 * 4 + 4 * 8 + 3 * 4 + 4);
    r.read_string();
    skip(&mut r, 5 * 4 + 3 + 2 * 4);
    let cubics = r.read_i16().unwrap_or(0).max(0) as usize;
    skip(&mut r, cubics * 2 + 1);
    r.read_i32().unwrap_or(0) as u32
}
