use crate::game_loop::npc::npc_name_or_empty;
use crate::game_loop::npc::npc_template;
use crate::model::components::skills::Buffs;
use crate::model::components::stats::BaseStats;
use crate::model::skill::BuffSlot;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::world::World;

/// The caster's name for the damage messages: the name of the player, or that of the NPC.
pub(crate) fn caster_display_name(world: &World, oid: i32) -> String {
    let oid = super::credited_creature(world, oid);
    if let Some(p) = world.objects.get_component::<crate::model::Player>(&oid) {
        return p.name.clone();
    }
    npc_name_or_empty(world, oid)
}

/// The level of a player or an NPC. [`creature_level`] also knows cubics.
pub(crate) fn player_or_npc_level(world: &World, oid: i32) -> i32 {
    if let Some(p) = world.objects.get_component::<crate::model::Player>(&oid) {
        return p.level;
    }
    npc_template(world, oid).map(|t| t.level).unwrap_or(1)
}

/// A base stat, such as STR, of a player or an NPC.
pub(crate) fn base_stat(world: &World, oid: i32, stat: crate::model::stats::BaseStat) -> i32 {
    use crate::model::stats::BaseStat;
    if let Some(b) = world.objects.get_component::<BaseStats>(&oid) {
        return match stat {
            BaseStat::Str => b.str_,
            BaseStat::Dex => b.dex,
            BaseStat::Con => b.con,
            BaseStat::Int => b.int_,
            BaseStat::Wit => b.wit,
            BaseStat::Men => b.men,
        };
    }
    npc_template(world, oid)
        .map(|t| match stat {
            BaseStat::Str => t.base_str,
            BaseStat::Dex => t.base_dex,
            BaseStat::Con => t.base_con,
            BaseStat::Int => t.base_int,
            BaseStat::Wit => t.base_wit,
            BaseStat::Men => t.base_men,
        })
        .unwrap_or(0)
}

pub(crate) fn base_stat_bonus(world: &World, oid: i32, stat: crate::model::stats::BaseStat) -> f64 {
    world
        .data
        .stat_bonus
        .bonus(stat, base_stat(world, oid, stat))
}

pub(crate) fn caster_str_bonus(world: &World, oid: i32) -> f64 {
    base_stat_bonus(world, oid, crate::model::stats::BaseStat::Str)
}

/// The factor for the target's resistance to the trait of a skill, such as stun or poison.
/// An immune target gives 0.
///
/// - Group 3 holds the debuff traits, such as shock, sleep and poison. The factor is the
///   attacker's bonus minus the target's resistance. The damage formulas set
///   `ignore_resistance`, because a resistance to stun does not lower the damage of the
///   stun.
/// - Group 2 holds the weaknesses of monster kinds. They only count if the attacker has a
///   bonus against that kind and the target has the weakness.
/// - Everything else gives 1.
pub(crate) fn calc_general_trait_bonus(
    world: &World,
    attacker_oid: i32,
    target_oid: i32,
    trait_type: crate::model::skill::traits::TraitType,
    ignore_resistance: bool,
) -> f64 {
    use crate::model::components::stats::DefenceTraits;
    use crate::model::skill::traits::TraitType;
    if trait_type == TraitType::None {
        return 1.0;
    }
    // A target without this component has no resistances, but the attacker's bonus still
    // counts.
    let traits = world.objects.get_component::<DefenceTraits>(&target_oid);
    // Immunity counts for traits of every group.
    if traits.is_some_and(|t| t.invulnerable.contains(&trait_type)) {
        return 0.0;
    }
    match trait_type.group() {
        2 => {
            if !has_attack_trait(world, attacker_oid, trait_type)
                || !traits.is_some_and(|t| t.resist.contains_key(&trait_type))
            {
                return 1.0;
            }
        }
        3 => {
            if ignore_resistance {
                return 1.0;
            }
        }
        _ => return 1.0,
    }
    let defence = traits
        .and_then(|t| t.resist.get(&trait_type).copied())
        .unwrap_or(0.0);
    // A negative resistance is a weakness.
    (attack_trait(world, attacker_oid, trait_type) - defence).clamp(0.05, 2.0)
}

/// The attacker's factor for a trait, 1 without any bonus.
fn attack_trait(
    world: &World,
    oid: i32,
    trait_type: crate::model::skill::traits::TraitType,
) -> f64 {
    world
        .objects
        .get_component::<crate::model::components::stats::AttackTraits>(&oid)
        .and_then(|at| at.values.get(&trait_type).copied())
        .unwrap_or(1.0)
}

/// Whether the attacker has any bonus for this trait.
fn has_attack_trait(
    world: &World,
    oid: i32,
    trait_type: crate::model::skill::traits::TraitType,
) -> bool {
    world
        .objects
        .get_component::<crate::model::components::stats::AttackTraits>(&oid)
        .is_some_and(|at| at.values.contains_key(&trait_type))
}

/// The factor for the target's resistance to the type of the attacker's weapon, for example
/// to bows. It is 1 without a resistance and has no lower limit.
pub(crate) fn calc_weapon_trait_bonus(world: &World, attacker_oid: i32, target_oid: i32) -> f64 {
    let weapon_trait = crate::model::skill::traits::TraitType::of_weapon(
        crate::game_loop::combat::ranged::equipped_weapon_type(world, attacker_oid)
            .unwrap_or_default(),
    );
    let defence = world
        .objects
        .get_component::<crate::model::components::stats::DefenceTraits>(&target_oid)
        .and_then(|d| d.resist.get(&weapon_trait).copied())
        .unwrap_or(0.0);
    1.0 - defence
}

/// The factor of a normal attack or a physical skill for the weapon type and for all
/// weaknesses of the target. It is between 0.05 and 2, or 0 if the target is immune.
pub(crate) fn calc_attack_trait_bonus(world: &World, attacker_oid: i32, target_oid: i32) -> f64 {
    let weapon = calc_weapon_trait_bonus(world, attacker_oid, target_oid);
    if weapon == 0.0 {
        return 0.0;
    }
    let mut weakness = 1.0;
    for t in crate::model::skill::traits::TraitType::ALL_WEAKNESS {
        weakness *= calc_general_trait_bonus(world, attacker_oid, target_oid, t, true);
        if weakness == 0.0 {
            return 0.0;
        }
    }
    (weapon * weakness).clamp(0.05, 2.0)
}

/// Adds a value to a total so that several values weaken each other: 60 % and 40 % give
/// 76 %, not 100 %.
fn stack(total: f64, value: f64) -> f64 {
    1.0 - (1.0 - total) * (1.0 - value)
}

/// Takes a value that [`stack`] added out of the total again.
fn unstack(total: f64, value: f64) -> f64 {
    1.0 - (1.0 - total) / (1.0 - value)
}

/// Adds the resistances of a buff to its bearer.
pub(crate) fn merge_defence_traits(
    world: &mut World,
    target_oid: i32,
    traits: &[(crate::model::skill::traits::TraitType, f64)],
) {
    use crate::model::components::stats::DefenceTraits;
    if traits.is_empty() {
        return;
    }
    if world
        .objects
        .get_component::<DefenceTraits>(&target_oid)
        .is_none()
    {
        world
            .objects
            .add_components(&target_oid, DefenceTraits::default());
    }
    if let Some(dt) = world
        .objects
        .get_component_mut::<DefenceTraits>(&target_oid)
    {
        for &(t, value) in traits {
            // 100 % or more means immunity.
            if value < 1.0 {
                let total = dt.resist.entry(t).or_insert(0.0);
                *total = stack(*total, value);
            } else {
                dt.invulnerable.insert(t);
            }
        }
    }
}

/// Adds the attack bonuses of a buff. A value of 30 in the data becomes a factor of 1.3.
pub(crate) fn merge_attack_traits(
    world: &mut World,
    target_oid: i32,
    traits: &[(crate::model::skill::traits::TraitType, f64)],
) {
    use crate::model::components::stats::AttackTraits;
    if traits.is_empty() {
        return;
    }
    if world
        .objects
        .get_component::<AttackTraits>(&target_oid)
        .is_none()
    {
        world
            .objects
            .add_components(&target_oid, AttackTraits::default());
    }
    if let Some(at) = world.objects.get_component_mut::<AttackTraits>(&target_oid) {
        for &(t, value) in traits {
            let factor = at.values.entry(t).or_insert(1.0);
            *factor = 1.0 + stack(*factor - 1.0, value);
        }
    }
}

/// Removes the attack bonuses of a buff.
pub(crate) fn remove_attack_traits(
    world: &mut World,
    target_oid: i32,
    traits: &[(crate::model::skill::traits::TraitType, f64)],
) {
    use crate::model::components::stats::AttackTraits;
    let Some(at) = world.objects.get_component_mut::<AttackTraits>(&target_oid) else {
        return;
    };
    for &(t, value) in traits {
        if let Some(cur) = at.values.get_mut(&t) {
            *cur = 1.0 + unstack(*cur - 1.0, value);
            if (*cur - 1.0).abs() < 1e-9 {
                at.values.remove(&t);
            }
        }
    }
}

/// Removes the resistances of a buff.
pub(crate) fn remove_defence_traits(
    world: &mut World,
    target_oid: i32,
    traits: &[(crate::model::skill::traits::TraitType, f64)],
) {
    use crate::model::components::stats::DefenceTraits;
    let Some(dt) = world
        .objects
        .get_component_mut::<DefenceTraits>(&target_oid)
    else {
        return;
    };
    for &(t, value) in traits {
        if value < 1.0 {
            if let Some(cur) = dt.resist.get_mut(&t) {
                *cur = unstack(*cur, value);
                // Calculating with floats can leave a tiny rest, which would stay as a
                // resistance.
                if cur.abs() < 1e-9 {
                    dt.resist.remove(&t);
                }
            }
        } else {
            dt.invulnerable.remove(&t);
        }
    }
}

/// Adds the changes of a buff to MP costs and cooldowns. Several such buffs multiply.
pub(crate) fn merge_skill_rates(world: &mut World, target_oid: i32, skill: &Skill) {
    use crate::model::components::stats::SkillRateStats;
    let rates = skill_rate_factors(skill);
    if rates.is_empty() {
        return;
    }
    if world
        .objects
        .get_component::<SkillRateStats>(&target_oid)
        .is_none()
    {
        world
            .objects
            .add_components(&target_oid, SkillRateStats::default());
    }
    if let Some(rs) = world
        .objects
        .get_component_mut::<SkillRateStats>(&target_oid)
    {
        for (kind, magic_type, factor) in rates {
            let table = match kind {
                RateKind::MpConsume => &mut rs.mp_consume,
                RateKind::Reuse => &mut rs.reuse,
            };
            *table.entry(magic_type).or_insert(1.0) *= factor;
        }
    }
}

/// Computes the changes to MP costs and cooldowns that come from passive skills, such as
/// Inner Rhythm (428) and Quick Recovery (164). It starts from nothing each time, so it can
/// be called as often as needed.
pub(crate) fn refresh_passive_skill_rates(world: &mut World, object_id: i32) {
    use crate::model::components::skills::SkillBook;
    use crate::model::components::stats::SkillRateStats;
    use crate::model::skill::target::OperateType;

    let Some(book) = world.objects.get_component::<SkillBook>(&object_id) else {
        return;
    };
    let Some(inventory) = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&object_id)
    else {
        return;
    };
    let mut mp: std::collections::HashMap<i32, f64> = std::collections::HashMap::new();
    let mut reuse: std::collections::HashMap<i32, f64> = std::collections::HashMap::new();
    for (&skill_id, &level) in &book.0 {
        let Some(skill) = world.data.skill_data.get(skill_id, level) else {
            continue;
        };
        if skill.operate_type != OperateType::Passive {
            continue;
        }
        if !crate::game_loop::skills::conditions::passive_stat_gate(
            skill,
            inventory,
            &world.data.item_data,
        ) {
            continue;
        }
        for (kind, magic_type, factor) in skill_rate_factors(skill) {
            let table = match kind {
                RateKind::MpConsume => &mut mp,
                RateKind::Reuse => &mut reuse,
            };
            *table.entry(magic_type).or_insert(1.0) *= factor;
        }
    }
    if mp.is_empty()
        && reuse.is_empty()
        && world
            .objects
            .get_component::<SkillRateStats>(&object_id)
            .is_none()
    {
        return;
    }
    if world
        .objects
        .get_component::<SkillRateStats>(&object_id)
        .is_none()
    {
        world
            .objects
            .add_components(&object_id, SkillRateStats::default());
    }
    if let Some(rs) = world
        .objects
        .get_component_mut::<SkillRateStats>(&object_id)
    {
        rs.passive_mp_consume = mp;
        rs.passive_reuse = reuse;
    }
}

/// Brings the attack and defence traits in line with the passive skills the
/// player knows now, such as the resistances of a worn boss jewel or of the clan.
pub(crate) fn refresh_passive_traits(world: &mut World, object_id: i32) {
    use crate::model::components::skills::{ClanSkills, SkillBook};
    use crate::model::components::stats::PassiveTraitSkills;
    use crate::model::skill::target::OperateType;

    let (Some(book), Some(inventory)) = (
        world.objects.get_component::<SkillBook>(&object_id),
        world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&object_id),
    ) else {
        return;
    };
    let clan_skills = world.objects.get_component::<ClanSkills>(&object_id);
    let mut wanted: Vec<(i32, i32)> = book
        .0
        .iter()
        .chain(clan_skills.into_iter().flat_map(|skills| &skills.0))
        .map(|(&id, &level)| (id, level))
        .filter(|&(id, level)| {
            world.data.skill_data.get(id, level).is_some_and(|skill| {
                skill.operate_type == OperateType::Passive
                    && skill.effects.iter().any(has_traits)
                    && crate::game_loop::skills::conditions::passive_stat_gate(
                        skill,
                        inventory,
                        &world.data.item_data,
                    )
            })
        })
        .collect();
    wanted.sort_unstable();
    let current = world
        .objects
        .get_component::<PassiveTraitSkills>(&object_id)
        .map(|p| p.0.clone())
        .unwrap_or_default();
    if current == wanted {
        return;
    }
    for skill in current.iter().filter(|s| !wanted.contains(s)) {
        for effect in effects_of(world, *skill) {
            match effect {
                SkillEffect::AttackTrait { traits } => {
                    remove_attack_traits(world, object_id, &traits);
                }
                SkillEffect::DefenceTrait { traits } => {
                    remove_defence_traits(world, object_id, &traits);
                }
                _ => {}
            }
        }
    }
    for skill in wanted.iter().filter(|s| !current.contains(s)) {
        for effect in effects_of(world, *skill) {
            match effect {
                SkillEffect::AttackTrait { traits } => {
                    merge_attack_traits(world, object_id, &traits);
                }
                SkillEffect::DefenceTrait { traits } => {
                    merge_defence_traits(world, object_id, &traits);
                }
                _ => {}
            }
        }
    }
    world
        .objects
        .add_components(&object_id, PassiveTraitSkills(wanted));
}

/// Gives a new NPC the resistances and weaknesses of its passive skills, such as Resist Full
/// Magic Attack of a raid boss. They last as long as the NPC.
pub(crate) fn give_npc_passive_traits(world: &mut World, object_id: i32, npc_id: i32) {
    use crate::model::skill::target::OperateType;

    let Some(template) = world.data.npc_data.get(npc_id) else {
        return;
    };
    let effects: Vec<SkillEffect> = template
        .skill_list
        .iter()
        .filter_map(|&(id, level)| world.data.skill_data.get(id, level))
        .filter(|skill| skill.operate_type == OperateType::Passive)
        .flat_map(|skill| skill.effects.iter().filter(|e| has_traits(e)).cloned())
        .collect();
    for effect in effects {
        match effect {
            SkillEffect::AttackTrait { traits } => merge_attack_traits(world, object_id, &traits),
            SkillEffect::DefenceTrait { traits } => merge_defence_traits(world, object_id, &traits),
            _ => {}
        }
    }
}

fn has_traits(effect: &SkillEffect) -> bool {
    matches!(
        effect,
        SkillEffect::AttackTrait { .. } | SkillEffect::DefenceTrait { .. }
    )
}

fn effects_of(world: &World, (skill_id, level): (i32, i32)) -> Vec<SkillEffect> {
    world
        .data
        .skill_data
        .get(skill_id, level)
        .map(|s| s.effects.clone())
        .unwrap_or_default()
}

/// Removes the changes of a buff to MP costs and cooldowns.
pub(crate) fn remove_skill_rates(world: &mut World, target_oid: i32, skill: &Skill) {
    use crate::model::components::stats::SkillRateStats;
    let rates = skill_rate_factors(skill);
    if rates.is_empty() {
        return;
    }
    let Some(rs) = world
        .objects
        .get_component_mut::<SkillRateStats>(&target_oid)
    else {
        return;
    };
    for (kind, magic_type, factor) in rates {
        let table = match kind {
            RateKind::MpConsume => &mut rs.mp_consume,
            RateKind::Reuse => &mut rs.reuse,
        };
        if let Some(cur) = table.get_mut(&magic_type) {
            *cur /= factor;
            // Back at 1 the entry is removed, which also avoids a rounding error such as
            // 0.999999.
            if (*cur - 1.0).abs() < 1e-9 {
                table.remove(&magic_type);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RateKind {
    MpConsume,
    Reuse,
}

/// The changes of a skill to MP costs and cooldowns, as `(table, magic type, factor)`. An
/// amount of -30 is a factor of 0.7.
fn skill_rate_factors(skill: &Skill) -> Vec<(RateKind, i32, f64)> {
    skill
        .effects
        .iter()
        .filter_map(|e| match e {
            SkillEffect::MagicMpCost { magic_type, amount } => {
                Some((RateKind::MpConsume, *magic_type, amount / 100.0 + 1.0))
            }
            SkillEffect::Reuse { magic_type, amount } => {
                Some((RateKind::Reuse, *magic_type, amount / 100.0 + 1.0))
            }
            _ => None,
        })
        .filter(|(_, _, factor)| (factor - 1.0).abs() > 1e-9)
        .collect()
}

/// What the skill costs this caster in MP, rounded down. With `DanceConsumeAdditionalMP`
/// every active song or dance makes the next one more expensive by half of its cost,
/// rounded up.
pub(crate) fn mp_consume_for(world: &World, caster_oid: i32, skill: &Skill) -> i32 {
    let mut mp_consume = skill.mp_consume as f64;
    if skill.is_dance() && world.cfg.character.dance_consume_additional_mp {
        let dances = world
            .objects
            .get_component::<Buffs>(&caster_oid)
            .map(|b| b.0.iter().filter(|x| x.slot == BuffSlot::Dance).count())
            .unwrap_or(0);
        if dances > 0 {
            mp_consume += dances as f64 * (skill.mp_consume as f64 / 2.0).ceil();
        }
    }
    let mut rate = skill_rate(world, caster_oid, skill.magic_type, RateKind::MpConsume);
    // Static skills use the rate of the physical skills.
    if skill.magic_type == 2 {
        rate *= skill_rate(world, caster_oid, 0, RateKind::MpConsume);
    }
    (mp_consume * rate) as i32
}

/// The skill's cooldown in ms, changed by the caster's reuse rate and speed as on official
/// C4 and in aCis. Static skills, such as potions, keep their fixed cooldown.
pub(crate) fn reuse_time_for(world: &World, caster_oid: i32, skill: &Skill) -> i32 {
    if skill.static_reuse || skill.is_static() {
        return skill.reuse_delay;
    }
    let rate = skill_rate(world, caster_oid, skill.magic_type, RateKind::Reuse);
    (skill.reuse_delay as f64 * rate * reuse_speed_factor(world, caster_oid, skill)) as i32
}

/// Magic skills use the casting speed. All others, dances and songs included, use the
/// attack speed.
fn reuse_speed_factor(world: &World, caster_oid: i32, skill: &Skill) -> f64 {
    const REFERENCE_SPEED: f64 = 333.0;
    let Some(combat) = world
        .objects
        .get_component::<crate::model::components::stats::CombatStats>(&caster_oid)
    else {
        return 1.0;
    };
    let speed = if skill.magic_type == 1 {
        combat.m_atk_spd
    } else {
        combat.p_atk_spd
    };
    REFERENCE_SPEED / speed.max(1) as f64
}

fn skill_rate(world: &World, caster_oid: i32, magic_type: i32, kind: RateKind) -> f64 {
    world
        .objects
        .get_component::<crate::model::components::stats::SkillRateStats>(&caster_oid)
        .map(|rs| {
            let (buffs, passives) = match kind {
                RateKind::MpConsume => (&rs.mp_consume, &rs.passive_mp_consume),
                RateKind::Reuse => (&rs.reuse, &rs.passive_reuse),
            };
            // Passives and buffs multiply.
            buffs.get(&magic_type).copied().unwrap_or(1.0)
                * passives.get(&magic_type).copied().unwrap_or(1.0)
        })
        .unwrap_or(1.0)
}

/// The level at which an active buff was cast. The amount to take back depends on it.
pub(crate) fn buff_level(world: &World, object_id: i32, skill_id: i32) -> i32 {
    maybe_buff_level(world, object_id, skill_id).unwrap_or(1)
}
pub(crate) fn maybe_buff_level(world: &World, object_id: i32, skill_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<Buffs>(&object_id)
        .and_then(|b| {
            b.0.iter()
                .find(|x| x.skill_id == skill_id)
                .map(|x| x.skill_level)
        })
}
