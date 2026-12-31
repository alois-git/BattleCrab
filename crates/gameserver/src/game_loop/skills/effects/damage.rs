use super::calc_general_trait_bonus;
use super::calc_weapon_trait_bonus;
use super::caster_display_name;
use super::creature_name;
use crate::game_loop::{helpers, npc, skills};
use crate::model::components;
use crate::model::components::stats::Vitals;

use crate::model::formulas;
use crate::model::skill::Skill;
use crate::model::skill::active_buff::ActiveBuff;
use crate::model::skill::effects::SkillEffect;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// The physical defence of the target. For a door it comes from its template.
pub(crate) fn target_p_def(world: &World, target_oid: i32) -> f64 {
    if let Some(cs) = world
        .objects
        .get_component::<components::stats::CombatStats>(&target_oid)
    {
        return cs.p_def;
    }
    world
        .objects
        .get_component::<crate::model::door::Door>(&target_oid)
        .and_then(|d| world.data.door_data.get(d.door_id))
        .map(|t| crate::game_loop::seven_signs::castles::gate_p_def(world, t.p_def as f64).max(1.0))
        .unwrap_or(1.0)
}

/// The elemental factor for the damage or the chance of a skill. It compares the attacker's
/// power in the element of the skill with the target's resistance to it.
///
/// A skill without an element uses the strongest element of the attacker. This is how Holy
/// Weapon makes other skills holy. Without any element the factor is 1.
pub(crate) fn attribute_mod(world: &World, caster_oid: i32, target_oid: i32, skill: &Skill) -> f64 {
    attribute_mod_of(
        world,
        caster_oid,
        target_oid,
        skill
            .attribute_type
            .map(|el| (el, skill.attribute_value as f64)),
    )
}

/// The elemental factor of a normal attack, with the strongest element of the attacker.
pub(crate) fn attribute_mod_no_skill(world: &World, caster_oid: i32, target_oid: i32) -> f64 {
    attribute_mod_of(world, caster_oid, target_oid, None)
}

fn attribute_mod_of(
    world: &World,
    caster_oid: i32,
    target_oid: i32,
    skill_element: Option<(crate::model::stats::Element, f64)>,
) -> f64 {
    use crate::model::stats::Element;
    let (attack, element) = match skill_element {
        Some((el, value)) => (element_stat(world, caster_oid, el, false) + value, el),
        None => {
            let mut best: Option<(Element, f64)> = None;
            for el in Element::ALL {
                let v = element_stat(world, caster_oid, el, false);
                if v > best.map_or(0.0, |(_, b)| b) {
                    best = Some((el, v));
                }
            }
            match best {
                Some((el, v)) => (v, el),
                None => return 1.0,
            }
        }
    };
    let defence = element_stat(world, target_oid, element, true);
    formulas::land_rate::calc_attribute_bonus(attack, defence)
}

/// The power or resistance of a creature in one element. Players have it in their
/// `StatModifiers`. For an NPC it is computed from its template and its buffs.
fn element_stat(
    world: &World,
    oid: i32,
    element: crate::model::stats::Element,
    defence: bool,
) -> f64 {
    let stat = element.attribute_stat(defence);
    let base = npc::npc_template(world, oid)
        .map(|t| {
            if defence {
                t.base_element_res[element.index()] as f64
            } else {
                match t.base_attack_element {
                    Some((el, v)) if el == element => v as f64,
                    _ => 0.0,
                }
            }
        })
        .unwrap_or(0.0);
    if let Some(mods) = world
        .objects
        .get_component::<components::stats::StatModifiers>(&oid)
    {
        return base * mods.mul.get(&stat).copied().unwrap_or(1.0)
            + mods.add.get(&stat).copied().unwrap_or(0.0);
    }
    let (mut add, mut mul) = (0.0, 1.0);
    if let Some(buffs) = world
        .objects
        .get_component::<components::skills::Buffs>(&oid)
    {
        for b in &buffs.0 {
            for m in &b.effects {
                if m.stat == stat {
                    match m.mode {
                        crate::model::stats::StatModifierType::Diff => add += m.amount,
                        crate::model::stats::StatModifierType::Per => mul *= 1.0 + m.amount / 100.0,
                    }
                }
            }
        }
    }
    base * mul + add
}

/// The caster's magic attack, or 0 if the caster has left the world.
pub(crate) fn caster_m_atk(world: &World, caster_oid: i32) -> f64 {
    world
        .objects
        .get_component::<components::stats::CombatStats>(&caster_oid)
        .map(|c| c.m_atk)
        .unwrap_or(0.0)
}

pub(crate) fn target_m_def(world: &World, target_oid: i32) -> f64 {
    if let Some(cs) = world
        .objects
        .get_component::<components::stats::CombatStats>(&target_oid)
    {
        // Worked out when the creature appears and when its stats change.
        return cs.m_def;
    }
    // The magic defence of a siege door is a fixed value of its template.
    if let Some(m_def) = world
        .objects
        .get_component::<crate::model::door::Door>(&target_oid)
        .and_then(|d| world.data.door_data.get(d.door_id))
        .map(|t| crate::game_loop::seven_signs::castles::gate_m_def(world, t.m_def as f64).max(1.0))
    {
        return m_def;
    }
    1.0
}

fn crit_message(is_magic: bool, _caster_name: &str) -> Vec<u8> {
    use server_packets::sm_ids;
    if is_magic {
        server_packets::system_message_with(sm_ids::MAGIC_CRITICAL_HIT, &[])
    } else {
        server_packets::system_message_with(sm_ids::CRITICAL_HIT, &[])
    }
}

/// Shield of Revenge (439) and Counterattack (447) give the target a chance to hit back at
/// a physical skill.
///
/// Only melee skills can be countered, not damage over time. The damage is `873 * target's
/// P. Atk. / attacker's P. Def.`. It is multiplied by the bonuses for the weapon, the trait
/// and the element, which are those of the attacker against the target, although the target
/// strikes.
pub(crate) fn calc_counter_attack(
    world: &mut World,
    attacker_oid: i32,
    target_oid: i32,
    skill_id: i32,
    is_dot: bool,
) {
    const MELEE_ATTACK_RANGE: i32 = 40;
    if is_dot {
        return;
    }
    let Some(skill) = skills::skill_by_id(world, skill_id, 1) else {
        return;
    };
    if skill.magic_type == 1 || skill.cast_range > MELEE_ATTACK_RANGE {
        return;
    }
    if helpers::is_dead(world, target_oid) {
        return;
    }
    let chance = helpers::stat_add(
        world,
        target_oid,
        crate::model::stats::Stat::VengeanceSkillPhysicalDamage,
    );
    if chance <= 0.0 || (world.roll(100) as f64) >= chance {
        return;
    }
    let (target_p_atk, attacker_p_def) = (
        world
            .objects
            .get_component::<components::stats::CombatStats>(&target_oid)
            .map(|c| c.p_atk)
            .unwrap_or(0.0),
        world
            .objects
            .get_component::<components::stats::CombatStats>(&attacker_oid)
            .map(|c| c.p_def)
            .unwrap_or(0.0)
            .max(1.0),
    );
    let counter = (target_p_atk * 873.0 / attacker_p_def)
        * calc_weapon_trait_bonus(world, attacker_oid, target_oid)
        * calc_general_trait_bonus(world, attacker_oid, target_oid, skill.trait_type, true)
        * attribute_mod(world, attacker_oid, target_oid, &skill);
    if counter <= 0.0 {
        return;
    }
    let (attacker_name, target_name) = (
        creature_name(world, attacker_oid),
        creature_name(world, target_oid),
    );
    helpers::send_sm_to_player(
        world,
        target_oid,
        server_packets::sm_ids::YOU_COUNTER_ATTACK_S1_S_ATTACK,
        &[server_packets::SmParam::Text(attacker_name)],
    );
    helpers::send_sm_to_player(
        world,
        attacker_oid,
        server_packets::sm_ids::S1_IS_PERFORMING_A_COUNTER_ATTACK,
        &[server_packets::SmParam::Text(target_name)],
    );
    crate::game_loop::combat::apply_physical_damage(
        world,
        target_oid,
        attacker_oid,
        counter,
        false,
        true,
    );
}

/// One hit of a skill, for [`apply_skill_damage`].
#[derive(Default)]
pub(crate) struct SkillHit<'a> {
    /// Damage before the receiver's own reductions.
    pub damage: f64,
    pub crit: bool,
    pub is_magic: bool,
    pub caster_name: &'a str,
    /// The skill can overhit a monster.
    pub over_hit: bool,
    /// Damage over time also hurts a target whose HP are protected.
    pub is_dot: bool,
    /// A player loses HP and keeps the CP.
    pub directly_to_hp: bool,
    /// Quest scripts use it to tell a skill from a normal attack.
    pub skill_id: i32,
}

pub(crate) fn apply_skill_damage(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    hit: SkillHit<'_>,
) {
    let SkillHit {
        damage,
        crit,
        is_magic,
        caster_name,
        over_hit,
        is_dot,
        directly_to_hp,
        skill_id,
    } = hit;
    let caster_oid = super::credited_creature(world, caster_oid);
    record_overhit(world, caster_oid, target_oid, damage, over_hit);
    use server_packets::{SmParam, sm_ids};

    // The counterattack comes before the damage.
    calc_counter_attack(world, caster_oid, target_oid, skill_id, is_dot);

    // A siege door only loses HP. There is no CP and no monster to react.
    if world
        .objects
        .has_component::<crate::model::door::Door>(&target_oid)
    {
        if !crate::game_loop::siege::can_damage_door(world, caster_oid, target_oid) {
            return;
        }
        if crit {
            helpers::send_to_player(world, caster_oid, crit_message(is_magic, caster_name));
        }
        helpers::send_sm_to_player(
            world,
            caster_oid,
            sm_ids::YOU_HIT_FOR_S1_DAMAGE,
            &[SmParam::Int(damage as i32)],
        );
        crate::game_loop::combat::summon_messages::tell_owner_of_hit_given(
            world,
            caster_oid,
            target_oid,
            damage as i32,
            crit,
        );
        crate::game_loop::combat::apply_door_damage(world, caster_oid, target_oid, damage as i32);
        return;
    }

    let target_param = if let Some(p) = world
        .objects
        .get_component::<crate::model::Player>(&target_oid)
    {
        SmParam::PlayerName(p.name.clone())
    } else if let Some(t) = npc::npc_template(world, target_oid) {
        SmParam::NpcName(t.id)
    } else {
        return;
    };
    let damage = if is_dot {
        damage
    } else {
        damage * crate::game_loop::combat::pvp::noble_damage_factor(world, caster_oid, target_oid)
    };
    let dmg_int = damage as i32;

    if crit {
        helpers::send_to_player(world, caster_oid, crit_message(is_magic, caster_name));
    }
    let _ = target_param;
    if caster_oid != target_oid {
        helpers::send_sm_to_player(
            world,
            caster_oid,
            sm_ids::YOU_HIT_FOR_S1_DAMAGE,
            &[SmParam::Int(dmg_int)],
        );
    }
    if !is_dot {
        crate::game_loop::combat::summon_messages::tell_owner_of_hit_given(
            world, caster_oid, target_oid, dmg_int, crit,
        );
    }

    // The victim's side of the hit is the same as for a normal attack. The skill id is kept
    // in the world meanwhile, so that quest scripts can read it.
    world.quest_attack_skill = Some(skill_id);
    crate::game_loop::combat::apply_attack_damage_ex(
        world,
        caster_oid,
        target_oid,
        damage,
        is_dot,
        Some(is_magic),
        directly_to_hp,
    );
    world.quest_attack_skill = None;
}

/// Puts a buff on an NPC and computes its stats again. Whoever has the NPC as a target sees
/// the new buff. Returns false if a stronger buff refuses it.
pub(crate) fn apply_buff_to_npc(world: &mut World, target_oid: i32, buff: ActiveBuff) -> bool {
    let Some(buffs) = world
        .objects
        .get_component_mut::<components::skills::Buffs>(&target_oid)
    else {
        return false;
    };
    if !buffs.make_room_for(&buff) {
        return false;
    }
    buffs.0.push(buff);
    recompute_npc_buffed_stats(world, target_oid);
    refresh_summon_info(world, target_oid);
    true
}

/// Shows the owner the changed stats of a pet or servitor, for example its speed after
/// Servitor Haste.
pub(crate) fn refresh_summon_info(world: &mut World, target_oid: i32) {
    let Some(owner) = crate::game_loop::servitor::owner_of(world, target_oid) else {
        return;
    };
    crate::game_loop::servitor::send_pet_info(
        world,
        owner,
        target_oid,
        crate::game_loop::servitor::PetInfoKind::Default,
    );
    crate::game_loop::servitor::broadcast_summon_info(world, target_oid, false);
}

/// Computes the combat stats of an NPC from its template and its buffs.
///
/// Players nearby are told when its speed changes. Otherwise their clients would show the
/// NPC in the wrong place.
pub(crate) fn recompute_npc_buffed_stats(world: &mut World, target_oid: i32) {
    // A pet's stats come from its own level and from what it wears.
    if world
        .objects
        .has_component::<components::summons::PetOf>(&target_oid)
    {
        crate::game_loop::servitor::recalculate_pet_stats(world, target_oid);
        return;
    }
    let Some(npc_id) = npc::npc_id_of(world, target_oid) else {
        return;
    };
    let Some(t) = world.data.npc_data.get(npc_id) else {
        return;
    };
    // Champions, raid bosses and the minions of raid bosses keep their multipliers.
    let champion_mods = crate::model::npc_stats::NpcStatMods::of(
        &world.cfg,
        world
            .objects
            .get_component::<crate::model::npc::Npc>(&target_oid)
            .is_some_and(|n| n.champion),
        t.is_raid() || crate::game_loop::npc::minions::is_raid_minion(world, target_oid),
    );
    let run_and_walk_speed = |world: &World| {
        world
            .objects
            .get_component::<components::stats::Speeds>(&target_oid)
            .map(|speeds| (speeds.run_spd, speeds.walk_spd))
    };
    let previous_speeds = run_and_walk_speed(world);
    crate::game_loop::npc::recompute_npc_stats(
        &mut world.objects,
        &world.data,
        target_oid,
        t,
        champion_mods,
    );
    let speed_changed = run_and_walk_speed(world) != previous_speeds;
    if speed_changed && crate::game_loop::servitor::owner_of(world, target_oid).is_none() {
        npc::introduce_npc(world, target_oid);
    }
}

/// Gives a player the HP, MP and CP they had when they logged out. This must come after
/// everything that raises the maximum.
pub(crate) fn restore_saved_points(world: &mut World, oid: i32, saved: crate::model::SavedPoints) {
    let Some((mut vitals, mut player_vitals)) = world.objects.get_many_mut::<(
        &mut components::stats::Vitals,
        &mut components::stats::PlayerVitals,
    )>(&oid) else {
        return;
    };
    vitals.cur_hp = saved.hp.min(f64::from(vitals.max_hp));
    vitals.cur_mp = saved.mp.min(f64::from(vitals.max_mp));
    player_vitals.cur_cp = saved.cp.min(f64::from(player_vitals.max_cp));
    crate::game_loop::character::player_info::send_user_info(world, oid);
}

/// Computes a player's maximum HP, MP and CP from the base values, CON, MEN, equipment and
/// buffs. Call it whenever a buff comes or goes. The current values only change if they are
/// above the new maximum.
pub(crate) fn recompute_max_vitals(world: &mut World, oid: i32) {
    use crate::model::components::stats::{BaseStats, PlayerVitals, StatModifiers, Vitals};
    use crate::model::inventory::Inventory;
    let Some(p) = world.objects.get_component::<crate::model::Player>(&oid) else {
        return;
    };
    let (level, class_id, base_class_id) = (p.level, p.class_id, p.base_class_id);
    let t = world
        .data
        .player_templates
        .get_or_base(class_id, base_class_id)
        .cloned()
        .unwrap_or_default();
    let (max_hp, max_mp, max_cp) = {
        let Some(mods) = world.objects.get_component::<StatModifiers>(&oid) else {
            return;
        };
        let Some(base) = world.objects.get_component::<BaseStats>(&oid) else {
            return;
        };
        let inv = world.objects.get_component::<Inventory>(&oid);
        (
            crate::model::max_vitals::calc_max_hp(&world.data, &t, base, level, mods),
            crate::model::max_vitals::calc_max_mp(&world.data, &t, base, level, inv, mods),
            crate::model::max_vitals::calc_max_cp(&world.data, &t, base, level, mods),
        )
    };
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&oid) {
        v.max_hp = max_hp as i32;
        v.max_mp = max_mp as i32;
        if v.cur_hp > max_hp {
            v.cur_hp = max_hp;
        }
        if v.cur_mp > max_mp {
            v.cur_mp = max_mp;
        }
    }
    if let Some(pv) = world.objects.get_component_mut::<PlayerVitals>(&oid) {
        pv.max_cp = max_cp as i32;
        if pv.cur_cp > max_cp {
            pv.cur_cp = max_cp;
        }
    }
}

/// The time between two ticks, in game ticks of 100 ms, or 0 if the effect does not tick.
/// The first tick comes after the same time.
pub(crate) fn dot_interval_ticks(ticks: i32, ratio_ms: i64) -> u64 {
    if ticks <= 0 || ratio_ms <= 0 {
        return 0;
    }
    (ticks as u64 * ratio_ms as u64) / crate::game_loop::TICK.as_millis() as u64
}

/// The damage of one tick. Example: Curse Poison level 1 has power 11 and 5 ticks, which
/// gives `11 * 5 * 666 / 1000 = 36.6` damage every 3330 ms.
pub(crate) fn dot_tick_damage(power: f64, ticks: i32, ratio_ms: i64) -> f64 {
    power * (ticks as f64 * ratio_ms as f64) / 1000.0
}

/// Schedules the first tick of a skill with a lasting damage or heal effect. The ticks go
/// on as long as the buff `buff_instance_id`, so the buff must exist already. The first
/// such effect sets the pace for all of them.
pub(crate) fn schedule_dam_over_time(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    buff_instance_id: u64,
) {
    let interval = skill
        .effects
        .iter()
        .find_map(|e| match e {
            SkillEffect::DamOverTime { ticks, .. }
            | SkillEffect::HealOverTime { ticks, .. }
            | SkillEffect::ManaDamOverTime { ticks, .. }
            | SkillEffect::MpConsumePerLevel { ticks, .. }
            | SkillEffect::Relax { ticks, .. }
            | SkillEffect::ChameleonRest { ticks, .. }
            | SkillEffect::ManaHealOverTime { ticks, .. }
            | SkillEffect::Fear { ticks }
            | SkillEffect::FakeDeath { ticks, .. }
                if *ticks > 0 =>
            {
                Some(dot_interval_ticks(
                    *ticks,
                    world.cfg.character.effect_tick_ratio_ms,
                ))
            }
            _ => None,
        })
        .unwrap_or(0);
    if interval == 0 {
        return;
    }
    let caster_oid = super::credited_creature(world, caster_oid);
    world.scheduler.schedule(
        world.tick + interval,
        ScheduledTask::DamOverTimeTick {
            caster: caster_oid,
            target: target_oid,
            skill_id: skill.id,
            skill_level: skill.level,
            buff_instance_id,
        },
    );
}

pub(crate) fn broadcast_vitals(world: &World, target_oid: i32) {
    if let Some(v) = world
        .objects
        .get_component::<components::stats::Vitals>(&target_oid)
        .copied()
    {
        helpers::send_to_player(
            world,
            target_oid,
            server_packets::status_update(
                target_oid,
                &[
                    (server_packets::status_update_type::CUR_HP, v.cur_hp as i32),
                    (server_packets::status_update_type::CUR_MP, v.cur_mp as i32),
                ],
            ),
        );
    }
    crate::game_loop::party::notify_party_vitals(world, target_oid);
}

/// One hit of a physical skill, before the damage is worked out.
pub(crate) struct PhysSkillHit<'a> {
    pub skill: &'a Skill,
    pub power: f64,
    pub shield: u8,
    pub crit: bool,
    pub soulshot_mul: f64,
    pub has_random_spread: bool,
}

/// What a charged soulshot multiplies for this attacker, 1 when none is charged.
pub(crate) fn soulshot_multiplier(world: &World, caster_oid: i32, ss: bool) -> f64 {
    use crate::data::item_data::kinds::WeaponType;
    use formulas::physical_skill::{DUAL_WEAPON_SOULSHOT_MUL, SOULSHOT_MUL};
    if !ss {
        return 1.0;
    }
    let is_player = world
        .objects
        .has_component::<crate::model::Player>(&caster_oid);
    let weapon = crate::game_loop::combat::ranged::equipped_weapon_type(world, caster_oid);
    match weapon {
        Some(WeaponType::Dual | WeaponType::DualFist) if is_player => DUAL_WEAPON_SOULSHOT_MUL,
        _ => SOULSHOT_MUL,
    }
}

/// The damage of a physical skill on this target, by the formula of aCis
/// ([`calc_phys_skill_dam`](formulas::physical_skill::calc_phys_skill_dam)).
pub(crate) fn phys_skill_damage(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    hit: &PhysSkillHit,
) -> f64 {
    use crate::game_loop::combat;
    use crate::model::stats::Stat;
    if hit.shield == formulas::physical::SHIELD_PERFECT {
        return 1.0;
    }
    let p_atk = world
        .objects
        .get_component::<components::stats::CombatStats>(&caster_oid)
        .map_or(0.0, |c| c.p_atk);
    let mut defence = super::target_p_def(world, target_oid);
    if hit.shield == formulas::physical::SHIELD_SUCCEED {
        defence += combat::shield_stats(world, target_oid).0;
    }
    let random_mul = if hit.has_random_spread {
        super::random_damage_multiplier_of(world, caster_oid)
    } else {
        1.0
    };
    let other_mul = super::calc_attack_trait_bonus(world, caster_oid, target_oid)
        * super::calc_general_trait_bonus(
            world,
            caster_oid,
            target_oid,
            hit.skill.trait_type,
            true,
        )
        * super::attribute_mod(world, caster_oid, target_oid, hit.skill)
        * combat::pvp_dmg(world, caster_oid, target_oid, Stat::PvpPhysicalSkillDamage);
    formulas::physical_skill::calc_phys_skill_dam(&formulas::physical_skill::PhysSkillDam {
        p_atk,
        power: hit.power,
        defence,
        soulshot_mul: hit.soulshot_mul,
        crit: hit.crit,
        random_mul,
        other_mul,
    })
}

/// A physical skill hits its target.
///
/// `hp_link` is for Fatal Counter (314). Its whole damage grows with the caster's missing
/// HP, and a soulshot does not multiply its power.
#[allow(clippy::too_many_arguments)]
pub(crate) fn physical_attack(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    skill: &Skill,
    ss: bool,
    power: f64,
    _p_atk_mod: f64,
    _p_def_mod: f64,
    critical_chance: f64,
    ignore_shield_defence: bool,
    hp_link: bool,
) {
    let caster_name = caster_display_name(world, caster_oid);
    let shield = crate::game_loop::combat::roll_shield(
        world,
        caster_oid,
        target_oid,
        ignore_shield_defence,
        crate::model::formulas::physical::ShieldAttack::Skill,
    );
    let crit = critical_chance > 0.0
        && crate::game_loop::combat::roll_crit(
            world,
            caster_oid,
            target_oid,
            Some(critical_chance),
        );
    let soulshot_mul = soulshot_multiplier(world, caster_oid, ss);
    let mut hit = PhysSkillHit {
        skill,
        power,
        shield,
        crit,
        soulshot_mul,
        has_random_spread: true,
    };
    let mut hp_multiplier = 1.0;
    if hp_link {
        hit.power = power / soulshot_mul;
        let is_perfect_block = shield == formulas::physical::SHIELD_PERFECT;
        if let Some(v) = world.objects.get_component::<Vitals>(&caster_oid)
            && !is_perfect_block
        {
            hp_multiplier = formulas::physical::hp_link_multiplier(v.cur_hp, f64::from(v.max_hp));
        }
    }
    let damage = phys_skill_damage(world, caster_oid, target_oid, &hit);
    let damage = (damage * hp_multiplier).trunc();
    apply_skill_damage(
        world,
        caster_oid,
        target_oid,
        SkillHit {
            damage,
            crit,
            caster_name: &caster_name,
            over_hit: skill.over_hit,
            skill_id: skill.id,
            ..Default::default()
        },
    );
}

/// Remembers the overhit of a killing blow, for the bonus XP. The overhit is the damage
/// beyond the HP that the monster had left. A blow that does not kill, or a skill that
/// cannot overhit, clears it.
pub(crate) fn record_overhit(
    world: &mut World,
    caster_oid: i32,
    target_oid: i32,
    damage: f64,
    over_hit: bool,
) {
    use crate::model::components::combat::Overhit;
    if damage <= 0.0 {
        return;
    }
    let cur_hp = world
        .objects
        .get_component::<Vitals>(&target_oid)
        .map(|v| v.cur_hp)
        .unwrap_or(0.0);
    let excess = damage - cur_hp;
    if !over_hit || excess < 0.0 {
        world.objects.remove_component::<Overhit>(&target_oid);
        return;
    }
    world.objects.add_components(
        &target_oid,
        Overhit {
            damage: excess,
            attacker: caster_oid,
        },
    );
}
