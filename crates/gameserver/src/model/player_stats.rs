//! `Player::recalculate_stats` — the per-recalc pass that turns base stats,
//! equipment and active modifiers into the cached `CombatStats`/`Speeds` —
//! plus the equipment bonus table it reads.

use crate::data::GameData;
use crate::data::player_template::PlayerTemplate;

use super::Player;
use super::components::stats::{BaseStats, CombatStats, Speeds, StatModifiers};
use super::inventory::Inventory;
use super::stat_finalize::finalize;
use super::stats::{BaseStat, Stat};

/// Equipped-gear contributions to the combat finalizers, summarized from the
/// paperdoll once per recompute — Java re-reads item `getStats(...)` inside
/// each finalizer, but the numbers are the same. Two families, matching the
/// Java stat finalizers (see [`crate::data::item_data::template::ItemStats`]):
///   * **weapon-replace** bases (`None` ⇒ fall back to the class template
///     base) — `calcWeaponBaseValue`, the equipped weapon only;
///   * **sum-add** contributions (0.0 when nothing equipped adds them) —
///     summed across every equipped piece.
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
    /// Sum of `getBaseDefBySlot` over the *occupied* pDef/mDef slots — the naked
    /// slot defenses the P/MDefenseFinalizer subtracts so worn gear replaces
    /// (not stacks on) the class base. See the finalizer loops in Java's
    /// `PDefenseFinalizer`/`MDefenseFinalizer`.
    p_def_slot_sub: f64,
    m_def_slot_sub: f64,
    /// `calcEnchantedItemBonus` per stat — the extra attack/defence an
    /// **enchanted** piece contributes on top of its own declared value. Java
    /// folds each into its finalizer *before* the stat bonus and level mod, so
    /// they are carried separately rather than merged into `p_def`/`weapon_p_atk`.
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

        // P/MDefenseFinalizer's slot loops: for every occupied armor slot,
        // subtract the class template's naked defense for that slot. The pDef
        // legs slot also counts when a full-armor chest covers the legs (its
        // `isPaperdollSlotEmpty(LEGS) || (CHEST is FULL_ARMOR)` guard).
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

        // CT_0 `IStatFunction.calcEnchantedItemBonus`, run once over the
        // paperdoll instead of once per finalizer. Unlike Classic there is no
        // "the item must declare the stat" gate: an enchanted shield adds to
        // sDef, an enchanted jewel to mDef, every other armor piece to pDef,
        // and a weapon to pAtk and mAtk.
        for item in inventory
            .equipped_items()
            .into_iter()
            .filter(|i| i.enchant_level > 0)
        {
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
                    let bonus = enchant_def_bonus(item.enchant_level);
                    if tpl.type1 == crate::data::item_data::TYPE1_WEAPON_RING_EARRING_NECKLACE
                        && tpl.type2 == crate::data::item_data::TYPE2_ACCESSORY
                    {
                        eq.enchant_m_def += bonus;
                    } else {
                        eq.enchant_p_def += bonus;
                    }
                }
                ItemKind::Weapon => {
                    eq.enchant_m_atk += enchant_m_atk_bonus(tpl.crystal_type, item.enchant_level);
                    eq.enchant_p_atk += enchant_p_atk_bonus(
                        tpl.crystal_type,
                        tpl.body_part,
                        data.item_data.weapon_type(item.item_id),
                        item.enchant_level,
                    );
                }
                _ => {}
            }
        }

        // Weapon-replace stats come from the right-hand slot only (Java
        // `calcWeaponBaseValue`); a two-handed weapon also lives in RHand.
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

        // Sum-add stats are summed across every equipped piece (Java's
        // finalizer paperdoll loop / `calcWeaponPlusBaseValue`). `accCombat`
        // lives on weapons too, so this deliberately includes the weapon.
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
                    // maxHp/maxMp item bonuses are folded in by
                    // `calc_max_hp`/`calc_max_mp` themselves
                    // (`equipped_stat_sum`) — adding them here would count
                    // them twice.
                    _ => {}
                }
            }
        }
        eq
    }
}

/// Java's `(int) (value + .5)` — `CreatureStat.getCriticalHit`'s rounding,
/// which truncates toward zero after the half is added.
pub(crate) fn java_round_half_up(value: f64) -> f64 {
    (value + 0.5).trunc()
}

impl Player {
    /// Java `CreatureStat.recalculateStats` narrowed to the combat stats G6
    /// computes. Re-derives from the class template's base values (not from
    /// `self`, so it's idempotent) × `BaseStat` bonus × level mod, folds in the
    /// equipped gear's `<stats>` contributions, then `stats_add`/`stats_mul`
    /// (buffs). Call after any level/buff/gear change. Gear applies in two
    /// ways, matching the Java finalizers (see [`EquippedBonuses`]): the
    /// weapon's pAtk/mAtk/atk-speed/crit *replace* the naked class base before
    /// the STR/level multipliers; armor/jewel pDef/mDef/accuracy/evasion are
    /// *summed* on top. maxHp/maxMp gear bonuses are **not** missing: they are
    /// computed on a separate path, `calc_max_hp`/`calc_max_mp`, which folds the
    /// same `equipped_stat_sum` for `Stat::MaxHp`/`MaxMp`.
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
            // No template: `CreatureTemplate`'s constructor defaults for the
            // move speeds (`baseRunSpd` 120, `baseWalkSpd` 50, swim = land),
            // since CT_0 has no speed floor and no run boost to lift a zero.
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
        // Java's stat display getters (`getPAtk`/`getPDef`/…) return `(int)
        // getValue()` — a truncation toward zero, *not* a round. The engine
        // stores the finalized double and the packet layer truncates (`as i32`
        // in `user_info`), so nothing here rounds; the `as i32`/`.trunc()`
        // casts below match Java's display exactly.

        // Java `IStatFunction.calcWeaponBaseValue`: a transform's `<base>` block
        // stands in for the equipped weapon — but only for the forms the weapon
        // branch *excludes*. That `else if` fires when the player is
        // untransformed **or** the form is `COMBAT`/`MODE_CHANGE`, and it
        // overwrites whatever the transform contributed; so a COMBAT form keeps
        // swinging its real weapon, and every other form (NON_COMBAT,
        // RIDING_MODE, PURE_STAT, FLYING, CURSED) fights with the template's
        // numbers instead. `None` here means "weapon rules apply as usual".
        //
        // Live on both transforms a player can actually enter on this dist —
        // 105 (NON_COMBAT) and 20008 (RIDING_MODE); see the reachability census
        // in `data::transform_data`.
        let tf_base = (self.transform_id != 0)
            .then(|| data.transforms.get(self.transform_id))
            .flatten()
            .filter(|tf| !tf.kind.weapon_overrides_base())
            .and_then(|tf| tf.template(self.is_female).base.as_ref());
        // Each field falls back to the *class* template value, never to the
        // weapon's: Java's `getStats(stat, baseTemplateValue)` hands back the
        // template default for any key the transform doesn't set.
        let tf_or = |tf: Option<f64>, weapon: Option<f64>, class_base: f64| {
            if tf_base.is_some() { tf } else { weapon }.unwrap_or(class_base)
        };

        // PAttackFinalizer / MAttackFinalizer: the equipped weapon's pAtk/mAtk
        // replaces the naked base (`calcWeaponBaseValue`) before STR/level.
        let p_atk_base = tf_or(
            tf_base.and_then(|b| b.p_atk),
            eq.weapon_p_atk,
            t.base_p_atk as f64,
        );
        let m_atk_base = tf_or(
            tf_base.and_then(|b| b.m_atk),
            eq.weapon_m_atk,
            t.base_m_atk as f64,
        );
        let caps = &data.combat_caps;
        // CT_0 `validateValue` has no GM override: the finalizer bounds apply
        // to everyone. Only two getters skip their cap for a GM —
        // `PlayerStat.getPAtkSpd` and `getRunSpeed`/`getWalkSpeed`.
        let gm = self.is_gm(data);
        // `PAttackFinalizer`: (weapon base + enchant bonus) × STR × levelMod,
        // `validateValue(1, MAX_PATK)`.
        combat.p_atk = finalize(
            mods,
            Stat::PhysicalAttack,
            (p_atk_base + eq.enchant_p_atk) * str_bonus * level_mod,
        )
        .clamp(1.0, caps.max_p_atk);
        // `MAttackFinalizer`: `INT bonus² × levelMod²` (Classic raised the
        // product to 2.2072), `validateValue(1, MAX_MATK)`.
        combat.m_atk = finalize(
            mods,
            Stat::MagicalAttack,
            (m_atk_base + eq.enchant_m_atk) * (int_bonus * int_bonus) * (level_mod * level_mod),
        )
        .clamp(1.0, caps.max_m_atk);

        // P/MDefenseFinalizer: (naked base + summed gear def − the naked defense
        // of every occupied slot + enchant bonus) × levelMod (mDef also × MEN
        // bonus), then `defaultValue` and `validateValue(1, MAX)`. CT_0 has
        // neither Classic's 0.5 floor on the multiplier nor the `base × 0.2`
        // floor on the result.
        let p_def_pre =
            (t.base_p_def as f64 + eq.p_def - eq.p_def_slot_sub + eq.enchant_p_def) * level_mod;
        combat.p_def = finalize(mods, Stat::PhysicalDefence, p_def_pre).max(1.0);
        let men_bonus = sb.bonus(BaseStat::Men, base.men);
        let m_def_pre = (t.base_m_def as f64 + eq.m_def - eq.m_def_slot_sub + eq.enchant_m_def)
            * men_bonus
            * level_mod;
        combat.m_def = finalize(mods, Stat::MagicalDefence, m_def_pre).max(1.0);

        // `PAttackSpeedFinalizer`: weapon replaces base, × DEX bonus, plain
        // `defaultValue` (no Classic 0.7 floor on the multiplier), at least 1.
        // `CreatureStat.getPAtkSpd` rounds it and `PlayerStat.getPAtkSpd` caps
        // it at `MaxPAtkSpeed` for anyone but a GM.
        // `<base attackSpeed=…>` feeds `Stat.PHYSICAL_ATTACK_SPEED` only —
        // no transform block sets a magic attack speed, so `m_atk_spd` below
        // keeps the class base under every form.
        let p_atk_spd_base = tf_or(
            tf_base.and_then(|b| b.attack_speed),
            eq.weapon_p_atk_spd,
            t.base_p_atk_spd as f64,
        );
        let p_atk_spd = finalize(mods, Stat::PhysicalAttackSpeed, p_atk_spd_base * dex_bonus)
            .max(1.0)
            .round();
        combat.p_atk_spd = if gm {
            p_atk_spd
        } else {
            p_atk_spd.min(caps.max_p_atk_speed)
        } as i32;
        // `MAttackSpeedFinalizer` (× WIT bonus, at least 1); `getMAtkSpd` is
        // `(int) min(value, MaxMAtkSpeed)` for everyone.
        combat.m_atk_spd = finalize(
            mods,
            Stat::MagicAttackSpeed,
            t.base_m_atk_spd as f64 * wit_bonus,
        )
        .max(1.0)
        .min(caps.max_m_atk_speed) as i32;

        // `PCriticalRateFinalizer`: weapon replaces base, × DEX bonus × 10;
        // `getCriticalHit` is `(int) (min(value, MaxPCritRate) + .5)`.
        let crit_base = tf_or(
            tf_base.and_then(|b| b.crit_rate),
            eq.weapon_crit,
            t.base_crit_rate as f64,
        );
        combat.crit_hit = java_round_half_up(
            finalize(mods, Stat::CriticalRate, crit_base * dex_bonus * 10.0)
                .min(caps.max_p_crit_rate),
        );
        // `MCritRateFinalizer`: no template or weapon base at all — a base of
        // 1, × WIT bonus × 10 only while a weapon is equipped (a bare-handed
        // player keeps the 1). `getMCriticalHit` truncates and caps.
        let m_crit_base = if inventory
            .paperdoll_item(crate::model::inventory::PaperdollSlot::RHand)
            .is_some()
        {
            wit_bonus * 10.0
        } else {
            1.0
        };
        combat.m_crit_hit = (finalize(mods, Stat::MagicCriticalRate, m_crit_base) as i32)
            .min(caps.max_m_crit_rate as i32) as f64;

        // `PAccuracyFinalizer` / `PEvasionRateFinalizer`: `sqrt(DEX)·6 + level`
        // plus gear (`calcWeaponPlusBaseValue`). Accuracy adds `level − 76`
        // past 77 and `level − 69` past 69; a player's evasion adds
        // `(level − 69)`, ×1.2 from 78. `getAccuracy`/`getEvasionRate` round,
        // and evasion is capped at `MaxEvasion` for everyone.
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
        // CT_0 has no magic accuracy or magic evasion stat; nothing reads them.
        combat.magic_accuracy = 0;
        combat.magic_evasion = 0;

        // `PRangeFinalizer`: the weapon's range while one is equipped, the
        // class template's `baseAttackRange` bare-handed.
        // Archery 431/Long Shot 113/Rapid Fire 413/Snipe 972 (`PhysicalAttackRange`,
        // all `<weaponType>BOW</weaponType>`-conditioned) land here.
        combat.atk_range = finalize(
            mods,
            Stat::PhysicalAttackRange,
            tf_or(
                tf_base.and_then(|b| b.attack_range),
                eq.weapon_atk_range.map(|r| r as f64),
                t.base_atk_range as f64,
            ),
        ) as i32;
        // CT_0 `getRandomDamageMultiplier`: armed → `getValue(RANDOM_DAMAGE, 0)`
        // (the weapon's own `randomDamage`; no skill pumps it), bare-handed →
        // `5 + (int) sqrt(level)`.
        combat.random_dmg = match tf_or(
            tf_base.and_then(|b| b.random_damage),
            eq.weapon_random_dmg.map(|d| d as f64),
            -1.0,
        ) {
            r if r >= 0.0 => r as i32,
            _ => 5 + (self.level as f64).sqrt() as i32,
        };
        // CT_0 has no `SHOTS_BONUS` stat: a soulshot is a flat ×2.
        combat.shots_bonus_add = 0.0;

        // CT_0 movement speed. `SpeedFinalizer` is `base × DEX bonus`, then
        // `defaultValue` (one `MOVE_SPEED` stat pumps all four; the skill
        // parser fans `runSpd` out to them). `PlayableStat.getRunSpeed`
        // scales a swamp on top, and `PlayerStat.getRunSpeed`/`getWalkSpeed`
        // add `RUN_SPD_BOOST` *after* the finalizer and cap at
        // `MaxRunSpeed` for anyone but a GM. The swim speeds are the bare
        // finalizer (`CreatureStat.getSwimRunSpeed`).
        //
        // A mount on land skips the finalizer: its `speed_on_ride` row (at
        // the *mount's* level) plus the boost, capped, then halved when the
        // mount is 10+ levels above the rider. Java halves again on
        // `player.isHungry()`, which is **inert** for a rider — the predicate
        // requires `hasPet()` and `mount()` unsummons the pet a line after
        // starting the feed, so it can never be true. See
        // `game_loop::admin::mounts::is_hungry`.
        let ride = if self.is_mounted() {
            data.pet_data
                .get(self.mount_npc_id)
                .and_then(|pet| pet.level_row(self.mount_level))
        } else {
            None
        };
        let mount_penalty = if self.mount_level - self.level >= 10 {
            0.5
        } else {
            1.0
        };
        let speed_cap = if gm { f64::MAX } else { caps.max_run_speed };
        let swamp = speeds.swamp_multiplier;
        let land_speed = |stat: Stat, ride_spd: Option<f64>, class_base: f64| match ride_spd {
            Some(r) => (r + caps.run_spd_boost).min(speed_cap) * mount_penalty,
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

        // A transform replaces the class base run/walk with the template's
        // `<moving>` values (Java's transform move-speed override), still folding
        // the buff modifiers on top. Absolute template speeds — the class
        // `RUN_SPD_BOOST` is not re-added (the transform values are self-tuned).
        if self.transform_id != 0
            && let Some(tf) = data.transforms.get(self.transform_id)
        {
            let tmpl = tf.template(self.is_female);
            if let Some(run) = tmpl.run_spd {
                speeds.run_spd = finalize(mods, Stat::RunSpeed, run);
            }
            if let Some(walk) = tmpl.walk_spd {
                speeds.walk_spd = finalize(mods, Stat::WalkSpeed, walk);
            }
        }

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
