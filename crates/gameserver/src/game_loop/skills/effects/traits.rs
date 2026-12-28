use crate::game_loop::npc::npc_name_or_empty;
use crate::game_loop::npc::npc_template;
use crate::model::components::skills::Buffs;
use crate::model::components::stats::BaseStats;
use crate::model::skill::BuffSlot;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::world::World;

/// The caster's name for the damage system messages. NPCs cast skills as of
/// G21, so this can't `expect` a `Player` — a monster resolves to its template
/// name. These strings only ever reach the *caster's own* client, which an NPC
/// doesn't have, so the value is cosmetic for the NPC path; the helper exists
/// so the shared effect code stops panicking on a non-player caster.
pub(crate) fn caster_display_name(world: &World, oid: i32) -> String {
    if let Some(p) = world.objects.get_component::<crate::model::Player>(&oid) {
        return p.name.clone();
    }
    npc_name_or_empty(world, oid)
}

/// A creature's level (Java `Creature.getLevel()`, which both players and NPCs
/// implement) — the caster's `levelMod` in the physical-skill damage formula
/// and the target's level in the recharge penalty.
///
/// Distinct from [`creature_level`], which additionally resolves a cubic to its
/// owner; the two agree on every non-cubic object.
pub(crate) fn player_or_npc_level(world: &World, oid: i32) -> i32 {
    if let Some(p) = world.objects.get_component::<crate::model::Player>(&oid) {
        return p.level;
    }
    npc_template(world, oid).map(|t| t.level).unwrap_or(1)
}

/// Java `getSTR()`/`getDEX()`/… — a creature's composed base stat: a
/// player's `BaseStats`, an NPC's template value.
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

/// Java `BaseStat.X.calcBonus(creature)` for any creature.
pub(crate) fn base_stat_bonus(world: &World, oid: i32, stat: crate::model::stats::BaseStat) -> f64 {
    world
        .data
        .stat_bonus
        .bonus(stat, base_stat(world, oid, stat))
}

/// The caster's STR bonus (`BaseStat.STR.calcBonus`).
pub(crate) fn caster_str_bonus(world: &World, oid: i32) -> f64 {
    base_stat_bonus(world, oid, crate::model::stats::BaseStat::Str)
}

/// Java `Formulas.calcGeneralTraitBonus(attacker, target, traitType, false)` —
/// how much a debuff's landing chance is scaled by the target's resistance to
/// its trait. **The clause order is Java's and is load-bearing:** `NONE` first,
/// then *invulnerability* — which applies to every group, not just the
/// resistable one — and only then the group gate.
///
/// - **group 3** (the resistable debuff traits: SHOCK, HOLD, SLEEP, POISON,
///   DERANGEMENT, PARALYZE, BLEED, …) is what the dist's `<trait>` tags almost
///   entirely declare, and what the learnable resistances defend.
/// - **group 2** (`*_WEAKNESS`, declared by 5 skills here) additionally needs
///   the *attacker* to carry a matching `AttackTrait` — the "Detect &lt;Category&gt;
///   Weakness" line and the Eye of Hunter/Slayer pair grant those, and the
///   effect is parsed and merged (`merge_attack_traits`), so the branch is
///   live rather than the no-op an older comment here claimed.
/// - **group 1** (weapon types, plus `ETC`) and `NONE` are never scaled here.
///
/// **Both sides are read, and a target with no `DefenceTraits` at all is not a
/// short circuit.** Java's tables default to `1.0` attack / `0.0` defence
/// (`CreatureStat` fills them in its constructor), so the last line is
/// `max(attackTrait − 0, 0.05)` for an untraited target — which is the
/// attacker's own bonus, not 1.0. The port used to bail out to 1.0 whenever the
/// target carried no defence traits, and since most targets carry none that
/// silently threw away every group-3 attack trait in the game: the four
/// augment options (3952–3955), the boss-jewel line and the two Dual - Trait
/// Increase skills all merge one.
///
/// `ignore_resistance` is Java's fourth argument: the **damage** formulas pass
/// `true` (group 3 short-circuits to 1.0 — a stun resistance does not soften
/// the stun's damage), the landing roll passes `false`.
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
    // An absent component is an empty table, **not** an early return: Java's
    // arrays are always there, initialised to 1.0 attack / 0.0 defence.
    let traits = world.objects.get_component::<DefenceTraits>(&target_oid);
    // Java tests invulnerability *before* the group switch, so a weapon- or
    // weakness-trait immunity zeroes the chance too.
    if traits.is_some_and(|t| t.invulnerable.contains(&trait_type)) {
        return 0.0;
    }
    match trait_type.group() {
        // The `*_WEAKNESS` family needs **both** sides: the attacker's
        // `AttackTrait` and the target's `DefenceTrait`.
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
    // CT_0 keeps the defence table at 1-based values (`(attack − defence) + 1`);
    // the engine stores defence 0-based, so this is `attack − defence`. A
    // negative defence trait is a vulnerability (4416's -15) — CT_0 clamps
    // the result to [0.05, 2.0].
    (attack_trait(world, attacker_oid, trait_type) - defence).clamp(0.05, 2.0)
}

/// Java `getAttackTrait` — **1.0** for anyone without a matching `AttackTrait`
/// buff (the table's identity), which is what makes the group-3 case read as
/// the plain `1 − defence`.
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

/// Java `hasAttackTrait` — membership, which is a *different* question from the
/// value: an unbuffed attacker's value is 1.0 but `hasAttackTrait` is false, and
/// the group-2 branch gates on the latter.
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

/// CT_0 `Formulas.calcWeaponTraitBonus` — `1 − (defenceTrait(weaponType) − 1)`
/// on CT_0's 1-based table, i.e. `1 − defence` on the engine's 0-based one,
/// with **no floor** (Classic's `max(0.22, …)` is gone).
///
/// The attacker's *weapon type* is itself a `TraitType` (SWORD, DAGGER, BOW …),
/// and the dist's armour buffs grant those defence traits. There is no
/// `hasDefenceTrait` gate — an absent entry is a clean 1.0.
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

/// CT_0 `Formulas.calcAttackTraitBonus` — the weapon bonus times every
/// group-2 weakness, clamped to [0.05, 2.0] (0 when either factor is 0).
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

/// `DefenceTrait.onStart` — merge this buff's resistances into the bearer.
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
            // Java: `< 1.0` merges a resistance, otherwise it is outright
            // invulnerability — a 100 in the XML is not "100 % resist".
            if value < 1.0 {
                *dt.resist.entry(t).or_insert(0.0) += value;
            } else {
                dt.invulnerable.insert(t);
            }
        }
    }
}

/// `AttackTrait.onStart` — `mergeAttackTrait(trait, value)` onto a table whose
/// identity is **1.0**, so a `<BEAST_WEAKNESS>30</BEAST_WEAKNESS>` reads as
/// 1.30.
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
            *at.values.entry(t).or_insert(1.0) += value;
        }
    }
}

/// `AttackTrait.onExit`. Java's `removeAttackTrait` drops the trait from the
/// *set* once the value is back to 1 — i.e. `hasAttackTrait` goes false again —
/// which is exactly what removing the map entry does here.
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
            *cur -= value;
            if (*cur - 1.0).abs() < 1e-9 {
                at.values.remove(&t);
            }
        }
    }
}

/// `DefenceTrait.onExit` — unmerge them again.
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
                *cur -= value;
                // Float subtraction can leave a hair above zero; drop the entry
                // rather than leaving a phantom 1e-17 resistance behind.
                if *cur <= 1e-9 {
                    dt.resist.remove(&t);
                }
            }
        } else {
            dt.invulnerable.remove(&t);
        }
    }
}

/// `MagicMpCost.onStart` / `Reuse.onStart` — merge this buff's rates into the
/// bearer's per-`magicType` tables. Java merges with `mul`, so overlapping
/// songs compound rather than add.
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

/// Rebuild the **passive** halves of the rate tables from the skill book.
///
/// Java applies a passive skill's effects when it is learned and re-checks
/// them on every stat recompute, so `MagicMpCost`/`Reuse` on a passive are
/// live stats like any other. The port used to drop them entirely:
/// `conditioned_passive_buffs` keeps only `StatModifier` effects, so a passive
/// whose *only* effect is a rate produced no buff and reached no table. That
/// left Inner Rhythm (428), Quick Recovery (164), Summon Lore (435), Divine
/// Lore (436), Holy Squad (615), Magician's Will (945) and Expert Casting
/// (1527) doing nothing at all, plus the Clarity/Apella/boss-jewel item
/// skills.
///
/// Wholesale rather than incremental, and therefore idempotent — see
/// `SkillRateStats::passive_mp_consume` for why passives cannot share the
/// buff tables' merge/un-merge discipline.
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
        // The same `checkConditions(PASSIVE, …)` gate the stat half runs.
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
/// player knows now, such as the resistances of a worn boss jewel.
pub(crate) fn refresh_passive_traits(world: &mut World, object_id: i32) {
    use crate::model::components::skills::SkillBook;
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
    let mut wanted: Vec<(i32, i32)> = book
        .0
        .iter()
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

/// `MagicMpCost.onExit` / `Reuse.onExit` — Java's `div`, the exact inverse of
/// the `mul` above, so unmerging out of order still lands back on 1.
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
            // Back to the identity → drop the entry, so a bearer with no live
            // rate buff reads as "no component state" rather than 0.999999.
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

/// The `(table, magicType, factor)` triples a skill's effects contribute.
/// Java's factor is `amount / 100 + 1`, so −30 → 0.70 and +200 → 3.0. A factor
/// of exactly 1 (Holy Squad 615's first two levels carry `amount` 0) is dropped
/// — merging it would be a no-op that still forces the component into
/// existence.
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

/// Java `CreatureStat.getMpConsume(skill)` — the skill's raw cost scaled by the
/// caster's rate for that skill's own `magicType`, **truncated** to an int as
/// Java's `(int)` cast does.
///
/// The dance-stacking surcharge is the other half of Java's method: each dance
/// already running adds `ceil(mpConsume / 2)`, gated on
/// `DanceConsumeAdditionalMP` (CT_0: **True**).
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
    // CT_0 then applies DANCE/MAGICAL/PHYSICAL_MP_CONSUME_RATE (engine buckets
    // 3/1/0): a static skill (magicType 2) falls in the physical one.
    if skill.magic_type == 2 {
        rate *= skill_rate(world, caster_oid, 0, RateKind::MpConsume);
    }
    (mp_consume * rate) as i32
}

/// The skill's cooldown in ms: the raw delay scaled by the caster's reuse rate
/// for that skill's `magicType`, then by its speed (official C4
/// `CSkillAction2::OnStart`, aCis `doCast`). **Static and static-reuse skills
/// return unscaled**, which is what keeps Super Haste's −99 % and the caster's
/// speed off the fixed cooldowns (potions are static on this dist).
///
/// CT_0's `CreatureStat.getReuseTime` drops the speed term (a Classic-era
/// rule); this follows the official server instead.
pub(crate) fn reuse_time_for(world: &World, caster_oid: i32, skill: &Skill) -> i32 {
    if skill.static_reuse || skill.is_static() {
        return skill.reuse_delay;
    }
    let rate = skill_rate(world, caster_oid, skill.magic_type, RateKind::Reuse);
    (skill.reuse_delay as f64 * rate * reuse_speed_factor(world, caster_oid, skill)) as i32
}

/// `333 / speed`: magic skills use casting speed, everything else (physical
/// skills, dances and songs, which are `is_magic=0` in the official data) uses
/// attack speed. Both use 333 as the reference, unlike the cast time's 300 for
/// physical skills.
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

/// `getMpConsumeTypeValue` / `getReuseTypeValue`: the bearer's factor for the
/// bucket this skill belongs to, defaulting to 1.
fn skill_rate(world: &World, caster_oid: i32, magic_type: i32, kind: RateKind) -> f64 {
    world
        .objects
        .get_component::<crate::model::components::stats::SkillRateStats>(&caster_oid)
        .map(|rs| {
            let (buffs, passives) = match kind {
                RateKind::MpConsume => (&rs.mp_consume, &rs.passive_mp_consume),
                RateKind::Reuse => (&rs.reuse, &rs.passive_reuse),
            };
            // Passive and buff contributions compound, as Java's stacked
            // effects on the same stat do.
            buffs.get(&magic_type).copied().unwrap_or(1.0)
                * passives.get(&magic_type).copied().unwrap_or(1.0)
        })
        .unwrap_or(1.0)
}

/// The level a live buff was cast at, so its effect list can be looked back up
/// on expiry (a resistance's value is per level).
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
