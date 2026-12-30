//! Computes the combat stats and speeds of a player from the base stats, the equipment and
//! the buffs.

use crate::data::GameData;
use crate::data::player_template::PlayerTemplate;

use super::Player;
use super::components::stats::{BaseStats, CombatStats, Speeds, StatModifiers};
use super::inventory::Inventory;
use super::stat_finalize::finalize;
use super::stats::{BaseStat, Stat};

/// What the equipped items add to the stats. The weapon's values replace those of the
/// class, and `None` keeps the class value. All other values are added up over the equipped
/// items.
struct EquippedBonuses {
    weapon_p_atk: Option<f64>,
    weapon_m_atk: Option<f64>,
    weapon_p_atk_spd: Option<f64>,
    weapon_crit: Option<f64>,
    weapon_atk_range: Option<i32>,
    weapon_random_dmg: Option<i32>,
    p_def: f64,
    m_def: f64,
    accuracy: f64,
    evasion: f64,
    /// The defense the class has in the slots that are now covered. An armor piece replaces
    /// this part instead of adding to it.
    p_def_slot_sub: f64,
    m_def_slot_sub: f64,
    /// What enchanted items add beyond their normal values.
    enchant_p_atk: f64,
    enchant_m_atk: f64,
    enchant_p_def: f64,
    enchant_m_def: f64,
}

impl Default for EquippedBonuses {
    fn default() -> Self {
        Self {
            weapon_p_atk: None,
            weapon_m_atk: None,
            weapon_p_atk_spd: None,
            weapon_crit: None,
            weapon_atk_range: None,
            weapon_random_dmg: None,
            p_def: 0.0,
            m_def: 0.0,
            accuracy: 0.0,
            evasion: 0.0,
            p_def_slot_sub: 0.0,
            m_def_slot_sub: 0.0,
            enchant_p_atk: 0.0,
            enchant_m_atk: 0.0,
            enchant_p_def: 0.0,
            enchant_m_def: 0.0,
        }
    }
}

impl EquippedBonuses {
    fn from_inventory(inventory: &Inventory, data: &GameData, t: &PlayerTemplate) -> Self {
        use crate::model::inventory::PaperdollSlot;
        let mut eq = EquippedBonuses::default();

        // Subtracts the class defense for every covered slot. A full armor also covers the
        // legs.
        let occupied = |slot: PaperdollSlot| inventory.paperdoll_item(slot).is_some();
        let chest_is_full_armor = inventory
            .paperdoll_item(PaperdollSlot::Chest)
            .and_then(|it| data.item_data.get(it.item_id))
            .map(|tpl| tpl.body_part == crate::data::item_data::SLOT_FULL_ARMOR)
            .unwrap_or(false);
        for slot in [
            PaperdollSlot::Chest,
            PaperdollSlot::Head,
            PaperdollSlot::Feet,
            PaperdollSlot::Gloves,
            PaperdollSlot::Under,
            PaperdollSlot::Cloak,
        ] {
            if occupied(slot) {
                eq.p_def_slot_sub += t.base_def_by_slot(slot as usize) as f64;
            }
        }
        if occupied(PaperdollSlot::Legs) || chest_is_full_armor {
            eq.p_def_slot_sub += t.base_def_by_slot(PaperdollSlot::Legs as usize) as f64;
        }
        for slot in [
            PaperdollSlot::LFinger,
            PaperdollSlot::RFinger,
            PaperdollSlot::LEar,
            PaperdollSlot::REar,
            PaperdollSlot::Neck,
        ] {
            if occupied(slot) {
                eq.m_def_slot_sub += t.base_def_by_slot(slot as usize) as f64;
            }
        }

        // An enchanted weapon adds to P. Atk. and M. Atk., a shield to shield defense, a
        // jewel to M. Def. and any other armor to P. Def.
        for item in inventory.equipped_items() {
            let enchant_level = inventory.stat_enchant_level(item);
            if enchant_level <= 0 {
                continue;
            }
            let Some(tpl) = data.item_data.get(item.item_id) else {
                continue;
            };
            use crate::data::item_data::kinds::{ArmorType, ItemKind};
            use crate::model::enchant_bonus::{
                enchant_def_bonus, enchant_m_atk_bonus, enchant_p_atk_bonus,
            };
            match tpl.kind {
                ItemKind::Armor => {
                    // A shield's share goes to sDef, finalized with the
                    // shield itself in `combat::shield_stats`.
                    if data.item_data.armor_type(item.item_id) == ArmorType::Shield {
                        continue;
                    }
                    let bonus = enchant_def_bonus(enchant_level);
                    if tpl.type1 == crate::data::item_data::TYPE1_WEAPON_RING_EARRING_NECKLACE
                        && tpl.type2 == crate::data::item_data::TYPE2_ACCESSORY
                    {
                        eq.enchant_m_def += bonus;
                    } else {
                        eq.enchant_p_def += bonus;
                    }
                }
                ItemKind::Weapon => {
                    eq.enchant_m_atk += enchant_m_atk_bonus(tpl.crystal_type, enchant_level);
                    eq.enchant_p_atk += enchant_p_atk_bonus(
                        tpl.crystal_type,
                        tpl.body_part,
                        data.item_data.weapon_type(item.item_id),
                        enchant_level,
                    );
                }
                _ => {}
            }
        }

        // A two-handed weapon is also in the right hand.
        if let Some(weapon) = inventory.paperdoll_item(PaperdollSlot::RHand)
            && let Some(stats) = data.item_data.item_stats(weapon.item_id)
        {
            for &(stat, val) in &stats.bonuses {
                match stat {
                    Stat::PhysicalAttack => eq.weapon_p_atk = Some(val),
                    Stat::MagicalAttack => eq.weapon_m_atk = Some(val),
                    Stat::PhysicalAttackSpeed => eq.weapon_p_atk_spd = Some(val),
                    Stat::CriticalRate => eq.weapon_crit = Some(val),
                    _ => {}
                }
            }
            eq.weapon_atk_range = stats.atk_range;
            eq.weapon_random_dmg = stats.random_damage;
        }

        // Added up over every equipped item, including the weapon, which can add accuracy.
        for item in inventory.equipped_items() {
            let Some(stats) = data.item_data.item_stats(item.item_id) else {
                continue;
            };
            for &(stat, val) in &stats.bonuses {
                match stat {
                    Stat::PhysicalDefence => eq.p_def += val,
                    Stat::MagicalDefence => eq.m_def += val,
                    Stat::AccuracyCombat => eq.accuracy += val,
                    Stat::EvasionRate => eq.evasion += val,
                    // `calc_max_hp` and `calc_max_mp` handle the HP and MP of items.
                    _ => {}
                }
            }
        }
        eq
    }
}

/// Rounds to the nearest whole number, halves up. Only for positive values.
pub(crate) fn java_round_half_up(value: f64) -> f64 {
    (value + 0.5).trunc()
}

/// aCis: a mount 5 levels above its rider gives half its attack, one 10 or more
/// levels above a quarter.
fn strider_attack_factor(levels_above_rider: i32) -> f64 {
    if levels_above_rider < 5 {
        1.0
    } else {
        0.5 - f64::from(levels_above_rider.min(10) - 5) * 0.05
    }
}

impl Player {
    /// The mount has less food than its hunger limit, for example 55 %.
    pub fn is_mount_hungry(&self, data: &GameData) -> bool {
        if !self.is_mounted() {
            return false;
        }
        data.pet_data.get(self.mount_npc_id).is_some_and(|mount| {
            mount.level_row(self.mount_level).is_some_and(|row| {
                f64::from(self.mount_feed)
                    < f64::from(mount.hungry_limit) / 100.0 * f64::from(row.max_meal)
            })
        })
    }

    /// Computes the combat stats and speeds from the class, the level, the equipped items
    /// and the buffs. Call it after any of them has changed. Maximum HP and MP are computed
    /// by `calc_max_hp` and `calc_max_mp`.
    pub fn recalculate_stats(
        &self,
        data: &GameData,
        base: &BaseStats,
        mods: &StatModifiers,
        inventory: &Inventory,
        speeds: &mut Speeds,
        combat: &mut CombatStats,
    ) {
        let t = data
            .player_templates
            .get_or_base(self.class_id, self.base_class_id)
            .cloned()
            // Without a class template, use speeds that at least let the character walk.
            .unwrap_or_else(|| crate::data::player_template::PlayerTemplate {
                base_run_spd: 120,
                base_walk_spd: 50,
                base_swim_run_spd: 120,
                base_swim_walk_spd: 50,
                ..Default::default()
            });
        let eq = EquippedBonuses::from_inventory(inventory, data, &t);
        let level_mod = (self.level as f64 + 89.0) / 100.0;
        let sb = &data.stat_bonus;
        let str_bonus = sb.bonus(BaseStat::Str, base.str_);
        let dex_bonus = sb.bonus(BaseStat::Dex, base.dex);
        let int_bonus = sb.bonus(BaseStat::Int, base.int_);
        let wit_bonus = sb.bonus(BaseStat::Wit, base.wit);
        // The exact values are kept. The packets cut off the decimals.

        let ride = if self.is_mounted() {
            data.pet_data
                .get(self.mount_npc_id)
                .and_then(|pet| pet.level_row(self.mount_level))
        } else {
            None
        };
        // C4 and aCis: a rider fights with the values of his strider, less when
        // it is 5 or more levels above him.
        let strider = ride.filter(|r| r.ride_p_atk > 0.0);
        let strider_level_factor = strider_attack_factor(self.mount_level - self.level);
        let hunger_factor = if self.is_mount_hungry(data) { 0.5 } else { 1.0 };
        let p_atk_base = strider.map_or(eq.weapon_p_atk.unwrap_or(t.base_p_atk as f64), |r| {
            r.ride_p_atk * strider_level_factor
        });
        let m_atk_base = strider.map_or(eq.weapon_m_atk.unwrap_or(t.base_m_atk as f64), |r| {
            r.ride_m_atk * strider_level_factor
        });
        let caps = &data.combat_caps;
        // A GM has no limit for attack speed and movement speed. All other limits apply to
        // everyone.
        let gm = self.is_gm(data);
        // `PAttackFinalizer`: (weapon base + enchant bonus) × STR × levelMod,
        // `validateValue(1, MAX_PATK)`.
        combat.p_atk = finalize(
            mods,
            Stat::PhysicalAttack,
            (p_atk_base + eq.enchant_p_atk) * str_bonus * level_mod,
        )
        .clamp(1.0, caps.max_p_atk);
        // base × INT bonus² × level modifier²
        combat.m_atk = finalize(
            mods,
            Stat::MagicalAttack,
            (m_atk_base + eq.enchant_m_atk) * (int_bonus * int_bonus) * (level_mod * level_mod),
        )
        .clamp(1.0, caps.max_m_atk);

        // (class + items − covered slots + enchant) × level modifier. M. Def. is also
        // multiplied by the MEN bonus.
        let p_def_pre =
            (t.base_p_def as f64 + eq.p_def - eq.p_def_slot_sub + eq.enchant_p_def) * level_mod;
        combat.p_def = finalize(mods, Stat::PhysicalDefence, p_def_pre).max(1.0);
        let men_bonus = sb.bonus(BaseStat::Men, base.men);
        let m_def_pre = (t.base_m_def as f64 + eq.m_def - eq.m_def_slot_sub + eq.enchant_m_def)
            * men_bonus
            * level_mod;
        combat.m_def = finalize(mods, Stat::MagicalDefence, m_def_pre).max(1.0);

        // The weapon's speed × DEX bonus. `MaxPAtkSpeed` limits it, except for a GM.
        let p_atk_spd_base = strider
            .map(|r| r.ride_p_atk_spd)
            .filter(|&speed| speed > 0.0)
            .or(eq.weapon_p_atk_spd)
            .unwrap_or(t.base_p_atk_spd as f64)
            * hunger_factor;
        let p_atk_spd = finalize(mods, Stat::PhysicalAttackSpeed, p_atk_spd_base * dex_bonus)
            .max(1.0)
            .round();
        combat.p_atk_spd = if gm {
            p_atk_spd
        } else {
            p_atk_spd.min(caps.max_p_atk_speed)
        } as i32;
        // Multiplied by the WIT bonus. `MaxMAtkSpeed` limits it for everyone.
        combat.m_atk_spd = finalize(
            mods,
            Stat::MagicAttackSpeed,
            t.base_m_atk_spd as f64 * wit_bonus * hunger_factor,
        )
        .max(1.0)
        .min(caps.max_m_atk_speed) as i32;

        // The weapon's rate × DEX bonus × 10, limited by `MaxPCritRate`.
        let crit_base = eq.weapon_crit.unwrap_or(t.base_crit_rate as f64);
        combat.crit_hit = java_round_half_up(
            finalize(mods, Stat::CriticalRate, crit_base * dex_bonus * 10.0)
                .min(caps.max_p_crit_rate),
        );
        let m_crit_base = super::formulas::magic::base_magic_crit_per_mille(wit_bonus);
        combat.m_crit_hit = (finalize(mods, Stat::MagicCriticalRate, m_crit_base) as i32)
            .min(caps.max_m_crit_rate as i32) as f64;

        // √DEX × 6 + level, plus the items. Above level 69 the level counts more.
        // `MaxEvasion` limits the evasion.
        let level = self.level as f64;
        let mut acc = (base.dex as f64).sqrt() * 6.0 + level + eq.accuracy;
        if self.level > 77 {
            acc += (self.level - 76) as f64;
        }
        if self.level > 69 {
            acc += (self.level - 69) as f64;
        }
        combat.accuracy = finalize(mods, Stat::AccuracyCombat, acc).round() as i32;
        let mut ev = (base.dex as f64).sqrt() * 6.0 + level + eq.evasion;
        if self.level >= 70 {
            let diff = (self.level - 69) as f64;
            ev += if self.level >= 78 { diff * 1.2 } else { diff };
        }
        combat.evasion =
            (finalize(mods, Stat::EvasionRate, ev).round() as i32).min(caps.max_evasion as i32);
        // Magic cannot miss or be evaded through these stats.
        combat.magic_accuracy = 0;
        combat.magic_evasion = 0;

        // The weapon's range, or the class range without a weapon. Skills like Long Shot
        // (113) add to it.
        combat.atk_range = finalize(
            mods,
            Stat::PhysicalAttackRange,
            eq.weapon_atk_range
                .map(|r| r as f64)
                .unwrap_or(t.base_atk_range as f64),
        ) as i32;
        // How much the damage varies, in percent. Without a weapon it is 5 + √level.
        combat.random_dmg = match eq.weapon_random_dmg.map(|d| d as f64).unwrap_or(-1.0) {
            r if r >= 0.0 => r as i32,
            _ => 5 + (self.level as f64).sqrt() as i32,
        };
        // A soulshot always doubles the damage, so nothing is added here.
        combat.shots_bonus_add = 0.0;

        // base × DEX bonus, then the buffs. On land, `RunSpeedBoost` is added after that
        // and `MaxRunSpeed` limits the result, except for a GM.
        //
        // A mount uses its own speed for its level. It is halved if the mount is 10 or more
        // levels above the rider, and halved again if the mount is hungry.
        let level_factor = if self.mount_level - self.level >= 10 {
            0.5
        } else {
            1.0
        };
        let mount_speed_factor = level_factor * hunger_factor;
        let speed_cap = if gm { f64::MAX } else { caps.max_run_speed };
        let swamp = speeds.swamp_multiplier;
        let land_speed = |stat: Stat, ride_spd: Option<f64>, class_base: f64| match ride_spd {
            Some(r) => (r + caps.run_spd_boost).min(speed_cap) * mount_speed_factor,
            None => (finalize(mods, stat, class_base * dex_bonus) * swamp + caps.run_spd_boost)
                .min(speed_cap),
        };
        speeds.run_spd = land_speed(
            Stat::RunSpeed,
            ride.map(|r| r.ride_run_spd),
            t.base_run_spd as f64,
        );
        speeds.walk_spd = land_speed(
            Stat::WalkSpeed,
            ride.map(|r| r.ride_walk_spd),
            t.base_walk_spd as f64,
        );
        speeds.swim_run_spd = finalize(
            mods,
            Stat::SwimRunSpeed,
            ride.map_or(t.base_swim_run_spd as f64, |r| r.ride_fast_swim_spd) * dex_bonus,
        );
        speeds.swim_walk_spd = finalize(
            mods,
            Stat::SwimWalkSpeed,
            ride.map_or(t.base_swim_walk_spd as f64, |r| r.ride_slow_swim_spd) * dex_bonus,
        );

        for spd in [
            &mut speeds.run_spd,
            &mut speeds.walk_spd,
            &mut speeds.swim_run_spd,
            &mut speeds.swim_walk_spd,
        ] {
            *spd = spd.max(0.0);
        }
    }
}
