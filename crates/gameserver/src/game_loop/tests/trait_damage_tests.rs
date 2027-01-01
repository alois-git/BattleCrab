//! How traits change damage: weapon types against the matching defence, and weaknesses
//! against the matching attack.

use super::*;
use crate::game_loop;

use crate::game_loop::skills::effects::{
    calc_attack_trait_bonus, calc_general_trait_bonus, calc_weapon_trait_bonus,
    merge_attack_traits, merge_defence_traits, remove_attack_traits,
};
use crate::model::skill::effects::SkillEffect;
use crate::model::skill::traits::{TraitType, WeaknessTrait, WeaponTrait};

const ATTACKER: i32 = 5001;
const TARGET: i32 = 5002;

fn two_players() -> World {
    let (mut world, _db, _l) = combat_test_world();
    let _a = ingame_caster(&mut world, 1, ATTACKER, 0, 0);
    let _b = ingame_caster(&mut world, 2, TARGET, 0, 0);
    world
}

// ---------------------------------------------------------------------------
// The attacker-side accumulator
// ---------------------------------------------------------------------------

/// The attack traits start at 1.0, so Detect Beast Weakness (80) with 30 % gives 1.30. The
/// defence traits start at 0.
#[test]
fn attack_traits_merge_onto_an_identity_of_one() {
    let mut world = two_players();
    let beast = TraitType::Weakness(WeaknessTrait::Beast);

    // The value is 1.0, but the attacker does not count as having the trait. Some formulas
    // ask only that.
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER, TARGET, beast, true),
        1.0
    );

    merge_attack_traits(&mut world, ATTACKER, &[(beast, 0.30)]);
    let traits = world
        .objects
        .get_component::<model::components::stats::AttackTraits>(&ATTACKER)
        .expect("the accumulator exists");
    assert!((traits.values[&beast] - 1.30).abs() < 1e-9, "1.0 + 30/100");

    // 30 % and 20 % give 44 %; removing one leaves the other.
    merge_attack_traits(&mut world, ATTACKER, &[(beast, 0.20)]);
    assert!(
        (world
            .objects
            .get_component::<model::components::stats::AttackTraits>(&ATTACKER)
            .unwrap()
            .values[&beast]
            - 1.44)
            .abs()
            < 1e-9
    );
    remove_attack_traits(&mut world, ATTACKER, &[(beast, 0.20)]);
    remove_attack_traits(&mut world, ATTACKER, &[(beast, 0.30)]);
    assert!(
        !world
            .objects
            .get_component::<model::components::stats::AttackTraits>(&ATTACKER)
            .unwrap()
            .values
            .contains_key(&beast),
        "back at 1.0 → the entry goes, so `hasAttackTrait` is false again"
    );
}

#[test]
fn the_detect_weakness_skills_parse_their_traits() {
    let sd = dist::skills();
    let beast = sd.get(80, 1).expect("Detect Beast Weakness");
    assert!(
        beast.effects.iter().any(|e| matches!(
            e,
            SkillEffect::AttackTrait { traits }
                if traits.contains(&(TraitType::Weakness(WeaknessTrait::Beast), 0.30))
        )),
        "{:?}",
        beast.effects
    );
    // Eye of Slayer carries four at once.
    let slayer = sd.get(360, 1).expect("Eye of Slayer");
    let count = attack_traits(slayer).expect("an AttackTrait effect").len();
    assert_eq!(count, 4, "BEAST/GIANT/CONSTRUCT/DRAGON");
}

// ---------------------------------------------------------------------------
// calcWeaponTraitBonus
// ---------------------------------------------------------------------------

/// The weapon type is a trait too. The damage is multiplied by `1 − defence`.
#[test]
fn a_weapon_defence_trait_softens_that_weapons_hits() {
    let mut world = two_players();
    world.data.item_data = dist::items_owned();
    // Bare-handed: no weapon trait at all, so nothing defends it.
    assert_eq!(calc_weapon_trait_bonus(&world, ATTACKER, TARGET), 1.0);

    // Deflect Arrow 4 is BOW 40 %.
    merge_defence_traits(
        &mut world,
        TARGET,
        &[(TraitType::Weapon(WeaponTrait::Bow), 0.40)],
    );
    // …but only against a bow.
    assert_eq!(
        calc_weapon_trait_bonus(&world, ATTACKER, TARGET),
        1.0,
        "an unarmed swing is not an arrow"
    );
    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&ATTACKER).unwrap();
        let oid = inv.add_item(&data.item_data, 0x5300_0001, 13, 1); // Short Bow
        inv.equip_item(&data.item_data, oid);
    }
    assert!(
        (calc_weapon_trait_bonus(&world, ATTACKER, TARGET) - 0.60).abs() < 1e-9,
        "1 - 0.40"
    );
}

/// Provoke (286) gives −10 % defence against poles, so they do more damage. Several
/// resistances never reach full immunity.
#[test]
fn a_negative_weapon_trait_is_a_vulnerability_and_resistances_never_make_immune() {
    let mut world = two_players();
    world.data.item_data = dist::items_owned();
    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&ATTACKER).unwrap();
        let oid = inv.add_item(&data.item_data, 0x5300_0002, 13, 1);
        inv.equip_item(&data.item_data, oid);
    }
    let bow = TraitType::Weapon(WeaponTrait::Bow);

    merge_defence_traits(&mut world, TARGET, &[(bow, -0.10)]);
    assert!(
        (calc_weapon_trait_bonus(&world, ATTACKER, TARGET) - 1.10).abs() < 1e-9,
        "a negative trait multiplies damage up"
    );

    // This needs two values below 1.0, because a single value of 1.0 or more means full
    // immunity.
    merge_defence_traits(&mut world, TARGET, &[(bow, 0.9)]);
    merge_defence_traits(&mut world, TARGET, &[(bow, 0.9)]);
    assert!(
        (calc_weapon_trait_bonus(&world, ATTACKER, TARGET) - 0.011).abs() < 1e-9,
        "1.1 * 0.1 * 0.1 = 0.011, got {}",
        calc_weapon_trait_bonus(&world, ATTACKER, TARGET)
    );
}

// ---------------------------------------------------------------------------
// Weakness traits / calcAttackTraitBonus
// ---------------------------------------------------------------------------

/// The attacker needs the `AttackTrait` and the target the `DefenceTrait`. One alone does
/// nothing.
#[test]
fn a_weakness_needs_both_the_attack_and_the_defence_trait() {
    let beast = TraitType::Weakness(WeaknessTrait::Beast);

    // Attacker side only.
    let mut world = two_players();
    merge_attack_traits(&mut world, ATTACKER, &[(beast, 0.30)]);
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER, TARGET, beast, true),
        1.0
    );

    // Target side only.
    let mut world = two_players();
    merge_defence_traits(&mut world, TARGET, &[(beast, -0.15)]);
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER, TARGET, beast, true),
        1.0
    );

    // Both: `max(attackTrait - defenceTrait, 0.05)` = 1.30 - (-0.15) = 1.45.
    merge_attack_traits(&mut world, ATTACKER, &[(beast, 0.30)]);
    assert!(
        (calc_general_trait_bonus(&world, ATTACKER, TARGET, beast, true) - 1.45).abs() < 1e-9,
        "the race skill's -15 vulnerability plus the Hunter's +30"
    );
}

/// Resistances such as Stun Resistance change only the chance of a debuff, not the damage.
#[test]
fn ignore_resistance_short_circuits_the_resistable_group() {
    let mut world = two_players();
    merge_defence_traits(&mut world, TARGET, &[(TraitType::Shock, 0.30)]);

    assert!(
        (calc_general_trait_bonus(&world, ATTACKER, TARGET, TraitType::Shock, false) - 0.70).abs()
            < 1e-9,
        "the landing roll still sees the resistance"
    );
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER, TARGET, TraitType::Shock, true),
        1.0,
        "the damage formulas do not"
    );
    // Invulnerability is still checked ahead of the group switch, either way.
    merge_defence_traits(&mut world, TARGET, &[(TraitType::Hold, 1.0)]);
    assert_eq!(
        calc_general_trait_bonus(&world, ATTACKER, TARGET, TraitType::Hold, true),
        0.0
    );
}

/// The weapon bonus times every weakness, but at least 0.05.
#[test]
fn the_auto_attack_trait_bonus_multiplies_weapon_and_weakness() {
    let mut world = two_players();
    world.data.item_data = dist::items_owned();
    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&ATTACKER).unwrap();
        let oid = inv.add_item(&data.item_data, 0x5300_0003, 13, 1);
        inv.equip_item(&data.item_data, oid);
    }
    let bow = TraitType::Weapon(WeaponTrait::Bow);
    let beast = TraitType::Weakness(WeaknessTrait::Beast);

    assert_eq!(calc_attack_trait_bonus(&world, ATTACKER, TARGET), 1.0);

    merge_defence_traits(&mut world, TARGET, &[(bow, 0.40), (beast, -0.15)]);
    merge_attack_traits(&mut world, ATTACKER, &[(beast, 0.30)]);
    // 0.60 (Deflect Arrow) x 1.45 (the beast weakness) = 0.87.
    assert!(
        (calc_attack_trait_bonus(&world, ATTACKER, TARGET) - 0.87).abs() < 1e-9,
        "got {}",
        calc_attack_trait_bonus(&world, ATTACKER, TARGET)
    );
}

// ---------------------------------------------------------------------------
// End to end
// ---------------------------------------------------------------------------

#[test]
fn an_auto_attack_is_softened_by_the_targets_weapon_defence() {
    let mut world = two_players();
    world.data.item_data = dist::items_owned();
    let npc_oid = 0x4000_0333;
    let (npc, extra) = model::npc::Npc::for_test(npc_oid, 40001, 40, 0, 0, 1_000_000, 30);
    world
        .npc_regions
        .entry(extra.1.0)
        .or_default()
        .push(npc_oid);
    world.objects.spawn(npc_oid, (npc, extra));
    let cs = game_loop::npc::npc_combat_stats(
        world.data.npc_data.get(40001).unwrap(),
        &world.data.stat_bonus,
    );
    world.objects.add_components(&npc_oid, cs);

    let bonus_before = calc_attack_trait_bonus(&world, ATTACKER, npc_oid);
    merge_defence_traits(
        &mut world,
        npc_oid,
        &[(TraitType::Weapon(WeaponTrait::Bow), 0.40)],
    );
    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&ATTACKER).unwrap();
        let oid = inv.add_item(&data.item_data, 0x5300_0004, 13, 1);
        inv.equip_item(&data.item_data, oid);
    }
    let bonus_after = calc_attack_trait_bonus(&world, ATTACKER, npc_oid);

    assert_eq!(bonus_before, 1.0);
    assert!(
        (bonus_after - 0.60).abs() < 1e-9,
        "the mob now takes 60 % from a bow: {bonus_after}"
    );
}

/// A race skill (4416) makes its bearer weak to attacks against its own race and no other.
/// Undead (level 1) have no weakness. The Weak Point skills (4057 to 4061) have −15.
#[test]
fn the_race_skills_carry_the_weakness_defence_traits() {
    let sd = dist::skills();
    for (level, weakness) in [
        (2, WeaknessTrait::Construct),
        (3, WeaknessTrait::Beast),
        (4, WeaknessTrait::Animal),
        (5, WeaknessTrait::Plant),
        (10, WeaknessTrait::Dragon),
        (11, WeaknessTrait::Giant),
        (12, WeaknessTrait::Bug),
    ] {
        let race = sd.get(4416, level).expect("a race skill");
        let traits = defence_traits(race).expect("a DefenceTrait effect");
        let carried: Vec<_> = traits.iter().filter(|(_, v)| *v != 0.0).collect();
        assert_eq!(carried.len(), 1, "level {level}: {traits:?}");
        assert_eq!(carried[0].0, TraitType::Weakness(weakness));
        assert!((carried[0].1 + 0.15).abs() < 1e-6);
    }
    let undead = sd.get(4416, 1).expect("Undead");
    assert!(
        defence_traits(undead).is_none_or(|traits| traits.is_empty()),
        "{:?}",
        defence_traits(undead)
    );

    let beast_weak_point = sd.get(4060, 1).expect("Beast Weak Point 4060");
    let traits = defence_traits(beast_weak_point).expect("a DefenceTrait effect");
    assert!(
        traits
            .iter()
            .any(|(t, v)| matches!(t, TraitType::Weakness(_)) && (*v + 0.15).abs() < 1e-6),
        "a negative weakness = a vulnerability: {traits:?}"
    );
}

/// The same with a real attack. A sword needs no ammunition, and without a weapon there
/// would be no trait.
#[test]
fn a_real_auto_attack_is_softened_by_the_weapon_trait() {
    use crate::game_loop;
    use crate::model::components::stats::Vitals;

    let swing = |trait_pct: Option<f64>| {
        let (mut world, _db, _l) = combat_test_world();
        let mut a_rx = ingame_caster(&mut world, 1, ATTACKER, 0, 0);
        world.data.item_data = dist::items_owned();
        let npc_oid = 0x4000_0444;
        let (npc, extra) = model::npc::Npc::for_test(npc_oid, 40001, 40, 0, 0, 1_000_000, 30);
        world
            .npc_regions
            .entry(extra.1.0)
            .or_default()
            .push(npc_oid);
        world.objects.spawn(npc_oid, (npc, extra));
        let cs = game_loop::npc::npc_combat_stats(
            world.data.npc_data.get(40001).unwrap(),
            &world.data.stat_bonus,
        );
        world.objects.add_components(&npc_oid, cs);
        drain(&mut a_rx);
        {
            let World { objects, data, .. } = &mut world;
            let inv = objects.get_component_mut::<Inventory>(&ATTACKER).unwrap();
            let oid = inv.add_item(&data.item_data, 0x5300_0005, 1, 1); // Short Sword
            inv.equip_item(&data.item_data, oid);
        }
        if let Some(pct) = trait_pct {
            merge_defence_traits(
                &mut world,
                npc_oid,
                &[(TraitType::Weapon(WeaponTrait::Sword), pct)],
            );
        }
        let max = world
            .objects
            .get_component::<Vitals>(&npc_oid)
            .unwrap()
            .max_hp as f64;
        world
            .objects
            .get_component_mut::<Vitals>(&npc_oid)
            .unwrap()
            .cur_hp = max;
        // No random spread and fixed rolls, so that only the trait makes a difference. The
        // rolls: miss, block, perfect block, critical.
        world
            .objects
            .get_component_mut::<CombatStats>(&ATTACKER)
            .unwrap()
            .random_dmg = 0;
        world.force_rolls([0, 99, 99, 99]);
        combat::do_auto_attack(&mut world, ATTACKER, npc_oid);
        advance_ticks(&mut world, 40);
        max - world
            .objects
            .get_component::<Vitals>(&npc_oid)
            .unwrap()
            .cur_hp
    };

    let plain = swing(None);
    let deflected = swing(Some(0.40));
    assert!(plain > 0.0, "the swing landed: {plain}");
    assert!(
        deflected < plain,
        "the sword resistance softened it: {deflected} vs {plain}"
    );
}

/// Skills have their own damage formula, so they need their own test.
#[test]
fn a_physical_skill_is_softened_by_the_weapon_trait_too() {
    use crate::game_loop;
    use crate::model::components::stats::Vitals;

    let hit = |with_trait: bool| {
        let (mut world, _db, _l) = combat_test_world();
        let mut a_rx = ingame_caster(&mut world, 1, ATTACKER, 0, 0);
        world.data.item_data = dist::items_owned();
        let npc_oid = 0x4000_0555;
        let (npc, extra) = model::npc::Npc::for_test(npc_oid, 40001, 40, 0, 0, 1_000_000, 30);
        world
            .npc_regions
            .entry(extra.1.0)
            .or_default()
            .push(npc_oid);
        world.objects.spawn(npc_oid, (npc, extra));
        let cs = game_loop::npc::npc_combat_stats(
            world.data.npc_data.get(40001).unwrap(),
            &world.data.stat_bonus,
        );
        world.objects.add_components(&npc_oid, cs);
        drain(&mut a_rx);
        world
            .objects
            .get_component_mut::<CombatStats>(&ATTACKER)
            .unwrap()
            .random_dmg = 0;
        {
            let World { objects, data, .. } = &mut world;
            let inv = objects.get_component_mut::<Inventory>(&ATTACKER).unwrap();
            let oid = inv.add_item(&data.item_data, 0x5300_0006, 13, 1);
            inv.equip_item(&data.item_data, oid);
        }
        if with_trait {
            merge_defence_traits(
                &mut world,
                npc_oid,
                &[(TraitType::Weapon(WeaponTrait::Bow), 0.40)],
            );
        }

        let mut skill = world.data.skill_data.get(1160, 1).expect("fixture").clone();
        skill.id = 9800;
        skill.magic_type = 0;
        skill.activate_rate = -1;
        skill.effects = vec![SkillEffect::PhysicalAttack {
            power: 50.0,
            p_atk_mod: 1.0,
            p_def_mod: 40.0,
            critical_chance: 0.0,
            ignore_shield_defence: true,
        }];

        let max = world
            .objects
            .get_component::<Vitals>(&npc_oid)
            .unwrap()
            .max_hp as f64;
        world
            .objects
            .get_component_mut::<Vitals>(&npc_oid)
            .unwrap()
            .cur_hp = max;
        world.force_rolls([0, 50]);
        effects::apply_skill_effects(&mut world, ATTACKER, npc_oid, &skill);
        max - world
            .objects
            .get_component::<Vitals>(&npc_oid)
            .unwrap()
            .cur_hp
    };

    let plain = hit(false);
    let deflected = hit(true);
    assert!(plain > 0.0, "the skill landed: {plain}");
    // Both hits are `(int) calcPhysDam(…)`, so compare within the truncation.
    assert!(
        (deflected - plain * 0.60).abs() < 1.0,
        "the weapon trait multiplied it by 0.60: {deflected} vs {plain}"
    );
}

/// A monster has the resistances and weaknesses of its passive skills from the moment it
/// appears.
#[test]
fn a_new_monster_has_the_traits_of_its_passive_skills() {
    const SERPENT_SLAVE: i32 = 20167; // a beast
    const LETO_LIZARDMAN_LEADER: i32 = 27123; // a humanoid
    const QUEEN_ANT: i32 = 29001; // a raid boss with Resist Full Magic Attack
    let mut world = two_players();
    world.data.npc_data = dist::npcs_owned();
    world.data.skill_data = dist::skills_owned();
    let beast = TraitType::Weakness(WeaknessTrait::Beast);
    merge_attack_traits(&mut world, ATTACKER, &[(beast, 0.30)]);

    let mut spawn = |npc_id| game_loop::npc::spawn_npc_at(&mut world, npc_id, 0, 0, 0, 0).unwrap();
    let (serpent, lizardman, boss) = (
        spawn(SERPENT_SLAVE),
        spawn(LETO_LIZARDMAN_LEADER),
        spawn(QUEEN_ANT),
    );

    let against = |target| calc_attack_trait_bonus(&world, ATTACKER, target);
    assert!(
        (against(serpent) - 1.45).abs() < 1e-9,
        "{}",
        against(serpent)
    );
    assert_eq!(against(lizardman), 1.0);
    let stun = calc_general_trait_bonus(&world, ATTACKER, boss, TraitType::Shock, false);
    assert!((stun - 0.10).abs() < 1e-9, "{stun}");
}
