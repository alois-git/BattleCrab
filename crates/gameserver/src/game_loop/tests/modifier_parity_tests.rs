//! Compares the trait bonuses in the damage and land rate formulas with a second, simple
//! version of the same formulas.
//!
//! Each side has a table of traits. A trait that is missing counts as 1.0 for the attacker
//! and as 0.0 for the defender. Some rules only ask whether the trait is in the table, so
//! "missing" is not the same as the default value.

use super::*;

use crate::game_loop::skills::effects as port;
use crate::model::components::stats::{AttackTraits, DefenceTraits, Vitals};
use crate::model::skill::traits::{TraitType, WeaknessTrait};
use crate::model::stats::Stat;

/// The simple version, which takes the table values as plain numbers.
mod java {
    use crate::model::skill::traits::TraitType;

    /// The bonus of a skill's own trait: `attack − defence`, between 0.05 and 2.0.
    ///
    /// It is 0 if the target is immune to the trait. A weakness trait (group 2) counts only
    /// if both sides have it, and a resistance trait (group 3) only if resistances are not
    /// ignored. `None` means that the trait is not in the table.
    pub fn general_trait_bonus(
        trait_type: TraitType,
        attack: Option<f64>,
        defence: Option<f64>,
        invulnerable: bool,
        ignore_resistance: bool,
    ) -> f64 {
        if trait_type == TraitType::None {
            return 1.0;
        }
        if invulnerable {
            return 0.0;
        }
        match trait_type.group() {
            2 => {
                if attack.is_none() || defence.is_none() {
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
        (attack.unwrap_or(1.0) - defence.unwrap_or(0.0)).clamp(0.05, 2.0)
    }

    /// The bonus against a weapon type. A missing entry gives 1.0.
    pub fn weapon_trait_bonus(defence: Option<f64>) -> f64 {
        1.0 - defence.unwrap_or(0.0)
    }

    /// The bonus of a normal attack: the weapon bonus times the bonus of every weakness
    /// trait, between 0.05 and 2.0.
    pub fn attack_trait_bonus(
        weapon_defence: Option<f64>,
        invulnerable: &dyn Fn(TraitType) -> bool,
        attack: &dyn Fn(TraitType) -> Option<f64>,
        defence: &dyn Fn(TraitType) -> Option<f64>,
    ) -> f64 {
        let weapon = weapon_trait_bonus(weapon_defence);
        if weapon == 0.0 {
            return 0.0;
        }
        let mut weakness = 1.0;
        for trait_type in TraitType::ALL_WEAKNESS {
            weakness *= general_trait_bonus(
                trait_type,
                attack(trait_type),
                defence(trait_type),
                invulnerable(trait_type),
                true,
            );
            if weakness == 0.0 {
                return 0.0;
            }
        }
        (weapon * weakness).clamp(0.05, 2.0)
    }
}

/// One resistance trait (group 3), one weakness (group 2), one weapon trait and none.
fn traits_under_test() -> [TraitType; 4] {
    [
        TraitType::Shock,
        TraitType::Weakness(WeaknessTrait::Dragon),
        TraitType::Weapon(crate::model::skill::traits::WeaponTrait::Bow),
        TraitType::None,
    ]
}

/// `None` means that the trait is not in the table. That is not the same as the default
/// value.
const ATTACK_VALUES: &[Option<f64>] = &[None, Some(1.0), Some(1.15), Some(1.71), Some(0.8)];
const DEFENCE_VALUES: &[Option<f64>] = &[None, Some(0.0), Some(0.3), Some(1.0), Some(-0.15)];

fn world_with_two_actors() -> (World, i32, i32) {
    let (mut world, _db_tx, _db_rx, _link_rx) = test_world();
    let attacker = 3001;
    let target = 3002;
    for (oid, name) in [(attacker, "Attacker"), (target, "Target")] {
        let chr = dummy_char(oid, name);
        Player::from_char(&world.data, &chr).spawn_into(&mut world);
    }
    (world, attacker, target)
}

/// Replaces both tables. `None` leaves the trait out, and `invulnerable` names a trait to
/// which the target is immune. An empty table removes the component, as for most targets in
/// the game.
fn set_tables(
    world: &mut World,
    attacker: i32,
    target: i32,
    attack: &[(TraitType, Option<f64>)],
    resist: &[(TraitType, Option<f64>)],
    invulnerable: Option<TraitType>,
) {
    world.objects.remove_component::<AttackTraits>(&attacker);
    world.objects.remove_component::<DefenceTraits>(&target);
    let mut at = AttackTraits::default();
    at.values
        .extend(attack.iter().filter_map(|&(t, v)| Some((t, v?))));
    if !at.values.is_empty() {
        world.objects.add_components(&attacker, at);
    }
    let mut dt = DefenceTraits::default();
    dt.resist
        .extend(resist.iter().filter_map(|&(t, v)| Some((t, v?))));
    dt.invulnerable.extend(invulnerable);
    if !dt.resist.is_empty() || !dt.invulnerable.is_empty() {
        world.objects.add_components(&target, dt);
    }
}

/// The attacker's bonus must also count when the target has no defence traits, as is the
/// case for most targets.
#[test]
fn general_trait_bonus_matches_java_across_the_grid() {
    let (mut world, attacker, target) = world_with_two_actors();
    let mut cases = 0usize;
    for trait_type in traits_under_test() {
        for &attack in ATTACK_VALUES {
            for &defence in DEFENCE_VALUES {
                for invulnerable in [false, true] {
                    for ignore_resistance in [false, true] {
                        set_tables(
                            &mut world,
                            attacker,
                            target,
                            &[(trait_type, attack)],
                            &[(trait_type, defence)],
                            invulnerable.then_some(trait_type),
                        );
                        let ours = port::calc_general_trait_bonus(
                            &world,
                            attacker,
                            target,
                            trait_type,
                            ignore_resistance,
                        );
                        let theirs = java::general_trait_bonus(
                            trait_type,
                            attack,
                            defence,
                            invulnerable,
                            ignore_resistance,
                        );
                        assert!(
                            (ours - theirs).abs() < 1e-9,
                            "general trait bonus diverged — {trait_type:?}, attack {attack:?}, \
                             defence {defence:?}, invulnerable {invulnerable}, ignore \
                             {ignore_resistance}: {ours} vs {theirs}"
                        );
                        cases += 1;
                    }
                }
            }
        }
    }
    assert!(cases > 300, "the grid collapsed to {cases} cases");
}

/// The case the sweep was opened for, spelled out: a stun-resistance augment
/// (`AttackTrait SHOCK 1.71` → a table value of 1.0171) casting a SHOCK skill
/// at a target with no defence traits at all.
#[test]
fn an_attack_trait_still_counts_against_an_untraited_target() {
    let (mut world, attacker, target) = world_with_two_actors();
    let mut at = AttackTraits::default();
    at.values.insert(TraitType::Shock, 1.0171);
    world.objects.add_components(&attacker, at);
    assert!(
        world
            .objects
            .get_component::<DefenceTraits>(&target)
            .is_none()
    );

    let bonus = port::calc_general_trait_bonus(&world, attacker, target, TraitType::Shock, false);
    assert!(
        (bonus - 1.0171).abs() < 1e-9,
        "Java reads max(attackTrait − 0, 0.05) here, not 1.0 ({bonus})"
    );
    // …and the damage formulas, which pass `ignoreResistance = true`, still
    // short-circuit group 3 to 1.0 — a stun resistance does not soften damage.
    assert_eq!(
        port::calc_general_trait_bonus(&world, attacker, target, TraitType::Shock, true),
        1.0
    );
}

#[test]
fn weapon_and_attack_trait_bonuses_match_java_across_the_grid() {
    let (mut world, attacker, target) = world_with_two_actors();
    let dragon = TraitType::Weakness(WeaknessTrait::Dragon);
    let mut cases = 0usize;
    for &defence in DEFENCE_VALUES {
        for &weakness_attack in ATTACK_VALUES {
            for &weakness_defence in DEFENCE_VALUES {
                for invulnerable in [false, true] {
                    // The attacker has no weapon, so the weapon trait is `TraitType::None`.
                    set_tables(
                        &mut world,
                        attacker,
                        target,
                        &[(dragon, weakness_attack)],
                        &[(TraitType::None, defence), (dragon, weakness_defence)],
                        invulnerable.then_some(dragon),
                    );

                    let ours = port::calc_weapon_trait_bonus(&world, attacker, target);
                    let theirs = java::weapon_trait_bonus(defence);
                    assert!(
                        (ours - theirs).abs() < 1e-9,
                        "weapon trait bonus diverged — defence {defence:?}: {ours} vs {theirs}"
                    );

                    let ours = port::calc_attack_trait_bonus(&world, attacker, target);
                    let theirs = java::attack_trait_bonus(
                        defence,
                        &|t| invulnerable && t == dragon,
                        &|t| if t == dragon { weakness_attack } else { None },
                        &|t| {
                            if t == dragon { weakness_defence } else { None }
                        },
                    );
                    assert!(
                        (ours - theirs).abs() < 1e-9,
                        "attack trait bonus diverged — weapon defence {defence:?}, weakness \
                         {weakness_attack:?}/{weakness_defence:?}, invulnerable \
                         {invulnerable}: {ours} vs {theirs}"
                    );
                    cases += 2;
                }
            }
        }
    }
    assert!(cases > 100, "the grid collapsed to {cases} cases");
}

/// The one who takes the counterattack counts as the attacker in the trait bonuses. A
/// resistance of the one who strikes back therefore halves the counter damage.
#[test]
fn the_counter_attack_reads_the_defenders_table_java_side_up() {
    /// Power Strike — `castRange` 40, `magicType` 0, no `<trait>`.
    const MELEE_SKILL: i32 = 3;
    let (mut world, _db_tx, _db_rx, _link_rx) = test_world();
    world.data.skill_data = dist::skills_owned();

    let (attacker, counterer) = (3001, 3002);
    for (oid, name) in [(attacker, "Attacker"), (counterer, "Counterer")] {
        let chr = dummy_char(oid, name);
        Player::from_char(&world.data, &chr).spawn_into(&mut world);
    }
    for oid in [attacker, counterer] {
        let cs = world
            .objects
            .get_component_mut::<CombatStats>(&oid)
            .expect("combat stats");
        cs.p_atk = 100.0;
        cs.p_def = 100.0;
    }
    // `dummy_char` spawns with an empty HP bar, and a dead actor takes no
    // counter — give the one about to be countered something to lose.
    {
        let v = world
            .objects
            .get_component_mut::<Vitals>(&attacker)
            .expect("vitals");
        v.max_hp = 10_000;
        v.cur_hp = 10_000.0;
        v.dead = false;
    }
    // `CounterPhysicalSkill` grants a *chance*; 100 makes every roll counter.
    set_add_modifier(
        &mut world,
        counterer,
        Stat::VengeanceSkillPhysicalDamage,
        100.0,
    );

    let counter_damage = |world: &mut World, resist_on: Option<i32>| -> f64 {
        for oid in [attacker, counterer] {
            world.objects.remove_component::<DefenceTraits>(&oid);
        }
        if let Some(oid) = resist_on {
            let mut dt = DefenceTraits::default();
            // Bare-handed, so the weapon trait looked up is `TraitType::None`.
            dt.resist.insert(TraitType::None, 0.5);
            world.objects.add_components(&oid, dt);
        }
        // CP soaks damage before HP, so the fixture measures a bare HP drop.
        world
            .objects
            .get_component_mut::<crate::model::components::stats::PlayerVitals>(&attacker)
            .expect("cp")
            .cur_cp = 0.0;
        let before = world
            .objects
            .get_component::<Vitals>(&attacker)
            .expect("vitals")
            .cur_hp;
        world.force_roll(0); // the counter chance roll
        crate::game_loop::skills::effects::damage::calc_counter_attack(
            world,
            attacker,
            counterer,
            MELEE_SKILL,
            false,
        );
        let after = world
            .objects
            .get_component::<Vitals>(&attacker)
            .expect("vitals")
            .cur_hp;
        // Refill so each run measures its own hit.
        let max_hp = world
            .objects
            .get_component::<Vitals>(&attacker)
            .expect("vitals")
            .max_hp as f64;
        world
            .objects
            .get_component_mut::<Vitals>(&attacker)
            .expect("vitals")
            .cur_hp = max_hp;
        before - after
    };

    let plain = counter_damage(&mut world, None);
    assert!(plain > 0.0, "the counter lands at all ({plain})");
    let resisted_on_counterer = counter_damage(&mut world, Some(counterer));
    let resisted_on_attacker = counter_damage(&mut world, Some(attacker));

    assert!(
        (resisted_on_counterer - plain * 0.5).abs() < 1e-6,
        "Java reads the table of the actor it calls `target` — the counter-attacker \
         ({resisted_on_counterer} vs {plain})"
    );
    assert!(
        (resisted_on_attacker - plain).abs() < 1e-6,
        "and not the one taking the damage ({resisted_on_attacker} vs {plain})"
    );
}
