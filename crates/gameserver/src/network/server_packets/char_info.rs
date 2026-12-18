//! `CharInfo` (how a player appears to others) and `DeleteObject`.

use commons::network::PacketWriter;

use super::opcodes;
use crate::model::inventory::PaperdollSlot;

/// Port of `serverpackets/DeleteObject` — removes an object from the client's
/// screen when it leaves the observer's known area.
pub fn delete_object(object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::DELETE_OBJECT);
    w.write_i32(object_id);
    w.write_u8(0); // c2
    w.into_bytes()
}

/// CT_0 `CharInfo` paperdoll display ids, in wire order (`RHand` repeats for
/// the two-handed slot; `Hair2` is the face accessory).
const CHAR_INFO_PAPERDOLL_ORDER: [PaperdollSlot; 12] = [
    PaperdollSlot::Under,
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

/// The per-player fields CT_0 reads off managers (or off components
/// `PlayerView` does not carry) inside the `UserInfo`/`CharInfo` ctors.
/// Built by `player_info::char_info_state`.
#[derive(Default, Clone)]
pub struct CharInfoState {
    /// Java `isInCombat()` — `AttackStanceTaskManager.hasAttackStanceTask`.
    pub in_combat: bool,
    /// Java `!isInOlympiadMode() && isAlikeDead()`.
    pub alike_dead: bool,
    /// Java `CursedWeaponsManager.getLevel(getCursedWeaponEquippedId())`; 0
    /// when none is equipped.
    pub cursed_weapon_level: u8,
    /// Java `getClanCrestLargeId()`.
    pub clan_crest_large_id: i32,
    /// Java `getFishX/Y/Z()` while `isFishing()`.
    pub fishing_bait: Option<(i32, i32, i32)>,
    /// Java `getAbnormalVisualEffects()` — the Interlude single int mask.
    pub abnormal_mask: u32,
    /// Java `getCubicList().getCubics().keySet()`.
    pub cubics: Vec<i32>,
    /// Java `isInvisible()` (GM `//hide`).
    pub invisible: bool,
    /// Java `getMaxLoad()` (UserInfo only).
    pub max_load: i32,
    /// Java `getCurrentLoad()` (UserInfo only).
    pub current_load: i32,
    /// Java `getInventoryLimit()` (UserInfo only).
    pub inventory_limit: i32,
    /// Java `getAttackSpeedMultiplier()`: `1.1 * pAtkSpd / template.basePAtkSpd`.
    pub atk_speed_multiplier: f64,
    /// Java `getVehicle()` + `getInVehiclePosition()`: the boat's object id
    /// and the deck position, while aboard.
    pub vehicle: Option<(i32, (i32, i32, i32))>,
}

/// Java `getPaperdollAugmentationId` — the Interlude single augmentation id,
/// `(option2 << 16) + option1`.
pub(crate) fn augmentation_id(
    inventory: &crate::model::inventory::Inventory,
    slot: PaperdollSlot,
) -> i32 {
    inventory
        .paperdoll_augmentation(slot)
        .map_or(0, |(o1, o2)| (o2 << 16) + o1)
}

/// Port of CT_0 `serverpackets/CharInfo` — how this player appears on *other*
/// players' clients. Hidden GMs are suppressed wholesale by the callers.
pub fn char_info(v: &crate::model::PlayerView, state: &CharInfoState) -> Vec<u8> {
    let crate::model::PlayerView {
        p,
        pos,
        pvitals,
        speeds,
        collision,
        combat,
        inventory,
        ..
    } = v;
    let mut w = PacketWriter::with_capacity(512);
    w.write_u8(opcodes::CHAR_INFO);
    // Aboard a boat the position is the deck spot, followed by the boat.
    let (x, y, z, vehicle_id) = match state.vehicle {
        Some((boat, (x, y, z))) => (x, y, z, boat),
        None => (pos.x, pos.y, pos.z, 0),
    };
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(vehicle_id);
    w.write_i32(p.object_id);
    w.write_string(&p.name);
    w.write_i32(p.race);
    w.write_i32(p.is_female as i32);
    w.write_i32(p.base_class_id);
    for slot in CHAR_INFO_PAPERDOLL_ORDER {
        w.write_i32(inventory.paperdoll_item_id(slot));
    }
    let augment = augmentation_id(inventory, PaperdollSlot::RHand);
    for _ in 0..4 {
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
    w.write_i32(v.pvp_flag as i32);
    w.write_i32(p.karma());
    w.write_i32(combat.m_atk_spd);
    w.write_i32(combat.p_atk_spd);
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
    // `appearance.getVisibleTitle()` / the pledge identity are blanked while a
    // cursed weapon is held (`visible_*`).
    w.write_string(&p.title);
    w.write_i32(p.visible_clan_id());
    w.write_i32(p.visible_clan_crest_id());
    w.write_i32(p.visible_ally_id());
    w.write_i32(p.visible_ally_crest_id());
    w.write_i32(0);
    w.write_u8(!p.sitting as u8);
    w.write_u8(speeds.running as u8);
    w.write_u8(state.in_combat as u8);
    w.write_u8(state.alike_dead as u8);
    w.write_u8(state.invisible as u8);
    w.write_u8(p.mount_type);
    w.write_u8(p.store_type);
    w.write_i16(state.cubics.len() as i16);
    for id in &state.cubics {
        w.write_i16(*id as i16);
    }
    w.write_u8(v.in_matching_room as u8);
    w.write_i32(state.abnormal_mask as i32);
    w.write_u8(p.rec_left as u8);
    w.write_i16(p.rec_have as i16);
    w.write_i32(p.class_id);
    w.write_i32(pvitals.max_cp);
    w.write_i32(pvitals.cur_cp as i32);
    w.write_u8(if p.is_mounted() {
        0
    } else {
        inventory.paperdoll_enchant_level(PaperdollSlot::RHand) as u8
    });
    w.write_u8(p.team);
    w.write_i32(if p.cursed_weapon_equipped_id != 0 {
        0
    } else {
        state.clan_crest_large_id
    });
    w.write_u8(p.is_noble as u8);
    w.write_u8(p.hero_aura as u8);
    let (bait_x, bait_y, bait_z) = state.fishing_bait.unwrap_or((0, 0, 0));
    w.write_u8(state.fishing_bait.is_some() as u8);
    w.write_i32(bait_x);
    w.write_i32(bait_y);
    w.write_i32(bait_z);
    w.write_i32(p.name_color);
    w.write_i32(pos.heading);
    w.write_i32(p.pledge_class as i32);
    w.write_i32(p.pledge_type);
    w.write_i32(p.title_color);
    w.write_i32(state.cursed_weapon_level as i32);
    w.into_bytes()
}

/// The eight speed ints `UserInfo`/`CharInfo` share: run, walk, swim run, swim
/// walk, then the fly pair twice (`isFlying() ? run/walk : 0`). Sent divided
/// by the move multiplier; the client multiplies it back.
pub(crate) fn write_speeds(
    w: &mut PacketWriter,
    p: &crate::model::Player,
    speeds: &crate::model::components::stats::Speeds,
) {
    let [run, walk, swim_run, swim_walk] = speeds.client_speed_fields();
    let (fly_run, fly_walk) = if p.is_flying() { (run, walk) } else { (0, 0) };
    for v in [
        run, walk, swim_run, swim_walk, fly_run, fly_walk, fly_run, fly_walk,
    ] {
        w.write_i32(v as i32);
    }
}
