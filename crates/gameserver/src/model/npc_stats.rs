//! The stats of an NPC: its template, its passive skills, its buffs, and the factors for
//! champions and raid bosses.

use crate::data::GameData;

use crate::game_loop;

use super::components::skills::Buffs;
use super::components::stats::{CombatStats, Speeds, StatModifiers, Vitals};
use super::stat_finalize::{apply_modifier, finalize};
use super::stats::Stat;

/// The stat changes from the passive skills of an NPC, such as HP Increase (4408). Much of
/// a monster's real HP, attack and defense comes from them.
///
/// Effects that need a weapon look at the template's right hand. Effects that need armor
/// never apply, because an NPC wears none.
fn npc_passive_mods(data: &GameData, t: &crate::data::npc_data::NpcTemplate) -> StatModifiers {
    use crate::model::skill::effects::SkillEffect;
    use crate::model::skill::target::OperateType;
    let mut mods = StatModifiers::default();
    for &(skill_id, level) in &t.skill_list {
        let Some(skill) = data.skill_data.get(skill_id, level) else {
            continue;
        };
        if skill.operate_type != OperateType::Passive {
            continue;
        }
        for effect in &skill.effects {
            if let SkillEffect::StatModifier(m) = effect
                && m.armor_condition == 0
                && (m.weapon_condition == 0
                    || (t.rhand != 0
                        && m.weapon_condition & data.item_data.weapon_type(t.rhand).mask_bit()
                            != 0))
            {
                apply_modifier(&mut mods, m);
            }
        }
    }
    mods
}

/// Everything that raises or lowers an NPC's stats: its passive skills and its
/// active buffs. An NPC has no `StatModifiers` component.
pub(crate) fn npc_stat_modifiers(
    data: &GameData,
    t: &crate::data::npc_data::NpcTemplate,
    buffs: &Buffs,
) -> StatModifiers {
    let mut mods = npc_passive_mods(data, t);
    for buff in &buffs.0 {
        for effect in &buff.effects {
            apply_modifier(&mut mods, effect);
        }
    }
    mods
}

/// What makes a champion or a raid boss stronger. The default changes nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct NpcStatMods {
    /// `ChampionAtk`, for P. Atk. and M. Atk.
    pub atk: f64,
    /// `ChampionSpdAtk`, for attack speed and casting speed.
    pub spd_atk: f64,
    /// `RaidPAttackMultiplier` and `RaidMAttackMultiplier`. They come on top of the
    /// champion's.
    pub raid_p_atk: f64,
    pub raid_m_atk: f64,
    /// `RaidMDefenceMultiplier`. There is no such factor for P. Def.:
    /// `RaidPDefenceMultiplier` is not used.
    pub raid_m_def: f64,
}

impl Default for NpcStatMods {
    fn default() -> Self {
        Self {
            atk: 1.0,
            spd_atk: 1.0,
            raid_p_atk: 1.0,
            raid_m_atk: 1.0,
            raid_m_def: 1.0,
        }
    }
}

impl NpcStatMods {
    /// The factors for one NPC. A minion of a raid boss also counts as `is_raid`, and only
    /// the caller knows this. A raid minion can be a champion as well.
    pub(crate) fn of(cfg: &crate::config::CombatConfig, champion: bool, is_raid: bool) -> Self {
        let mut m = Self::default();
        if cfg.champion.enable && champion {
            m.atk = cfg.champion.atk;
            m.spd_atk = cfg.champion.spd_atk;
        }
        if is_raid {
            m.raid_p_atk = cfg.npc.raid_p_atk_multiplier;
            m.raid_m_atk = cfg.npc.raid_m_atk_multiplier;
            m.raid_m_def = cfg.npc.raid_m_def_multiplier;
        }
        m
    }
}

/// The final stats, speeds and maximum HP and MP of an NPC: the template, then the passive
/// skills, then the active buffs.
pub(crate) fn npc_finalized_stats(
    data: &GameData,
    t: &crate::data::npc_data::NpcTemplate,
    buffs: &Buffs,
    mods_in: NpcStatMods,
) -> (CombatStats, Speeds, f64, f64) {
    let sb = &data.stat_bonus;
    let caps = &data.combat_caps;
    let mut base = game_loop::npc::npc_combat_stats(t, sb);
    // The factors go in before the buffs and before the limits below.
    base.p_atk *= mods_in.atk * mods_in.raid_p_atk;
    base.m_atk *= mods_in.atk * mods_in.raid_m_atk;
    let p_atk_spd = t.base_p_atk_spd as f64
        * mods_in.spd_atk
        * sb.bonus(crate::model::stats::BaseStat::Dex, t.base_dex);
    let m_atk_spd = t.base_m_atk_spd as f64
        * mods_in.spd_atk
        * sb.bonus(crate::model::stats::BaseStat::Wit, t.base_wit);
    // A champion hits harder but has no better defense.
    base.m_def *= mods_in.raid_m_def;
    // Template passive skills are the NPC's innate stat base; player-cast buffs
    // (buffs.0) stack on top through the same maps.
    let mods = npc_stat_modifiers(data, t, buffs);
    // P. Atk. and M. Atk. have the same limits as for players, and so do casting speed,
    // critical rate and evasion. Attack speed has no upper limit for an NPC.
    let combat = CombatStats {
        p_atk: finalize(&mods, Stat::PhysicalAttack, base.p_atk).clamp(1.0, caps.max_p_atk),
        m_atk: finalize(&mods, Stat::MagicalAttack, base.m_atk).clamp(1.0, caps.max_m_atk),
        p_def: finalize(&mods, Stat::PhysicalDefence, base.p_def).max(1.0),
        m_def: finalize(&mods, Stat::MagicalDefence, base.m_def).max(1.0),
        p_atk_spd: finalize(&mods, Stat::PhysicalAttackSpeed, p_atk_spd)
            .max(1.0)
            .round() as i32,
        m_atk_spd: finalize(&mods, Stat::MagicAttackSpeed, m_atk_spd)
            .max(1.0)
            .min(caps.max_m_atk_speed) as i32,
        crit_hit: super::player_stats::java_round_half_up(
            finalize(&mods, Stat::CriticalRate, base.crit_hit).min(caps.max_p_crit_rate),
        ),
        m_crit_hit: (finalize(&mods, Stat::MagicCriticalRate, base.m_crit_hit) as i32)
            .min(caps.max_m_crit_rate as i32) as f64,
        accuracy: finalize(&mods, Stat::AccuracyCombat, base.accuracy as f64).round() as i32,
        evasion: (finalize(&mods, Stat::EvasionRate, base.evasion as f64).round() as i32)
            .min(caps.max_evasion as i32),
        magic_evasion: 0,
        magic_accuracy: 0,
        // Buffs cannot change the range and the random damage of an NPC.
        atk_range: base.atk_range,
        random_dmg: base.random_dmg,
        shots_bonus_add: 0.0,
    };
    // Every creature moves at its base speed × DEX bonus on the official C4
    // server, raid bosses included.
    let dex_bonus = sb.bonus(crate::model::stats::BaseStat::Dex, t.base_dex);
    let speeds = Speeds {
        // No `RUN_SPD_BOOST` for NPCs (that's a player-only base add).
        run_spd: finalize(&mods, Stat::RunSpeed, t.base_run_spd * dex_bonus),
        walk_spd: finalize(&mods, Stat::WalkSpeed, t.base_walk_spd * dex_bonus),
        swim_run_spd: 0.0,
        swim_walk_spd: 0.0,
        move_multiplier: 1.0,
        base_run_spd: t.base_run_spd,
        base_walk_spd: t.base_walk_spd,
        // The templates have no swim speed, and NPCs never swim.
        base_swim_run_spd: 0.0,
        base_swim_walk_spd: 0.0,
        running: false,
        swimming: false,
        swamp_multiplier: 1.0,
    };
    // `Max{Hp,Mp}Finalizer`: `mul × (baseMax × {CON,MEN} bonus) + add`; the
    // bonus is skipped when the stat is 0 (`getX() > 0 ? bonus : 1`).
    let con_bonus = if t.base_con > 0 {
        sb.con_bonus(t.base_con)
    } else {
        1.0
    };
    let men_bonus = if t.base_men > 0 {
        sb.men_bonus(t.base_men)
    } else {
        1.0
    };
    let hp_mul = mods.mul.get(&Stat::MaxHp).copied().unwrap_or(1.0);
    let hp_add = mods.add.get(&Stat::MaxHp).copied().unwrap_or(0.0);
    let mp_mul = mods.mul.get(&Stat::MaxMp).copied().unwrap_or(1.0);
    let mp_add = mods.add.get(&Stat::MaxMp).copied().unwrap_or(0.0);
    let max_hp = hp_mul * (t.base_hp_max * con_bonus) + hp_add;
    let max_mp = mp_mul * (t.base_mp_max * men_bonus) + mp_add;
    (combat, speeds, max_hp, max_mp)
}

/// Computes the stats of an NPC again after a buff was added or removed. Current HP and MP
/// only change if they are above the new maximum.
pub(crate) fn recompute_npc_stats_from_buffs(
    data: &GameData,
    t: &crate::data::npc_data::NpcTemplate,
    buffs: &Buffs,
    mods_in: NpcStatMods,
    combat: &mut CombatStats,
    speeds: &mut Speeds,
    vitals: &mut Vitals,
) {
    let (new_combat, new_speeds, max_hp, max_mp) = npc_finalized_stats(data, t, buffs, mods_in);
    *combat = new_combat;
    // The NPC keeps running or walking. Only its speeds change.
    speeds.run_spd = new_speeds.run_spd;
    speeds.walk_spd = new_speeds.walk_spd;
    vitals.max_hp = max_hp as i32;
    vitals.max_mp = max_mp as i32;
    vitals.cur_hp = vitals.cur_hp.min(max_hp);
    vitals.cur_mp = vitals.cur_mp.min(max_mp);
}
