//! Skill mastery: the cooldown it collapses, the duration it doubles, and
//! the continuous chance it rolls.

use super::*;

/// G34 S4 sub-slice 6 — `SkillMastery` (330 STR / 331 INT) + `SkillMasteryRate`
/// (Focus Skill Mastery 334): a chance for a skill to be ready again at once,
/// announced with "A skill is ready to be used again".
///
/// The stat stores the **`BaseStat` ordinal**, not a magnitude, and Java's enum
/// order (`STR, INT, DEX, …`) differs from this port's (`Str, Dex, Con, Int, …`)
/// — copying Java's number across would make Skill Mastery 331 read DEX instead
/// of INT. Asserted by driving both stats.
#[test]
fn skill_mastery_collapses_the_cooldown_and_reads_the_right_base_stat() {
    use crate::model::components::stats::{BaseStats, StatModifiers};
    use crate::model::stats::{BaseStat, Stat};
    let (mut world, _db, _l) = cc2_world();
    // The **real** `statBonus` table: `GameData::for_test`'s stub returns 1.0
    // for every stat, which makes "which BaseStat was selected" unobservable —
    // exactly the property under test. One dist load, reused for all four
    // measurements below.
    world.data.stat_bonus = crate::data::StatBonus::load_from(crate::data::DIST_GAME);
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);

    // A lopsided stat spread, so "which BaseStat" is observable: huge INT,
    // minimal DEX.
    if let Some(b) = world.objects.get_component_mut::<BaseStats>(&CASTER) {
        b.int_ = 99;
        b.dex = 1;
    }

    // Derive the discriminating roll from the real bonus table rather than
    // guessing a threshold: pick one strictly between the two chances, so the
    // assertion can only pass if the *stat selection* is right.
    const RATE: f64 = 10.0;
    let int_chance = world.data.stat_bonus.bonus(BaseStat::Int, 99) * RATE;
    let dex_chance = world.data.stat_bonus.bonus(BaseStat::Dex, 1) * RATE;
    assert!(
        int_chance > dex_chance + 2.0,
        "the fixture has to separate the two stats: INT {int_chance}, DEX {dex_chance}"
    );
    // The roll is in hundredths of a percent; force the middle of the two.
    let roll = ((int_chance + dex_chance) / 2.0 * 100.0) as i32;

    let mastery_fires = |world: &mut World, stat: BaseStat| {
        let mut mods = world
            .objects
            .get_component::<StatModifiers>(&CASTER)
            .cloned()
            .unwrap_or_default();
        mods.add.insert(Stat::SkillMastery, stat as i32 as f64);
        mods.mul.insert(Stat::SkillMasteryRate, RATE);
        world.objects.add_components(&CASTER, mods);
        world.clear_forced_rolls();
        world.force_roll(roll);
        effects::calc_skill_mastery(world, CASTER, &physical_skill())
    };

    assert!(
        mastery_fires(&mut world, BaseStat::Int),
        "INT 99 clears a roll of {roll}"
    );
    assert!(
        !mastery_fires(&mut world, BaseStat::Dex),
        "DEX 1 does not — so the ordinal really selects the stat"
    );

    // With no `SKILL_MASTERY` at all there is no proc, whatever the rate.
    let mut mods = world
        .objects
        .get_component::<StatModifiers>(&CASTER)
        .cloned()
        .unwrap();
    mods.add.remove(&Stat::SkillMastery);
    world.objects.add_components(&CASTER, mods);
    world.clear_forced_rolls();
    world.force_roll(0);
    assert!(
        !effects::calc_skill_mastery(&mut world, CASTER, &physical_skill()),
        "Java's `getAdd(SKILL_MASTERY, -1) == -1` bail"
    );
}

/// `calcEffectSuccess` is gated on **`activateRate != -1` alone**, not on
/// `isBad()`:
///
/// ```java
/// // Skill.applyEffects
/// addContinuousEffects = !passive && (isToggle() || (isContinuous() && Formulas.calcEffectSuccess(effector, effected, this)));
/// // Formulas.calcEffectSuccess
/// if (activateRate == -1) return true;
/// ```
///
/// Three learnable skills on this dist sit in the gap an `isBad()` gate opens,
/// and the first assertion pins them **off the real dist** so the fixture below
/// can't drift away from what it is modelling.
#[test]
fn a_continuous_skill_rolls_to_land_even_when_its_effect_point_is_not_negative() {
    // Veil is a mesmerize (`isDebuff`, trait DERANGEMENT) that declares no
    // `<effectPoint>` at all; the two heals declare a positive one. All three
    // carry an `activateRate`, so all three roll in Java.
    let skills = dist::skills();
    for (id, rate) in [(106, 70), (1217, 0), (1219, 0)] {
        let skill = skills
            .get(id, 1)
            .unwrap_or_else(|| panic!("skill {id} on the dist"));
        assert_eq!(
            skill.activate_rate, rate,
            "skill {id} carries an activateRate"
        );
        assert!(
            !skill.is_bad(),
            "skill {id}'s effectPoint is not negative — an `isBad()` gate would skip its roll"
        );
    }

    const TARGET: i32 = 4713;
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _t = ingame_caster(&mut world, 2, TARGET, 0, 0);

    // Veil's shape: activateRate 70, no lvlBonusRate, effectPoint absent (0).
    let mut veil = cc_skill(106, SkillEffect::Passive, "TURN_PASSIVE");
    veil.effect_point = 0;
    veil.is_debuff = true;
    veil.activate_rate = 70;
    veil.lvl_bonus_rate = 0;
    veil.magic_level = 40;
    veil.abnormal_time = 120;
    veil.basic_property = model::skill::BasicProperty::Men;
    world.data.skill_data.insert_for_test(veil.clone());

    // `baseMod = (magicLevel - targetLevel + 3) * 0 + 70 + 30 - MEN`, times the
    // mAtk mod, clamped to the config ceiling of 95. It is resisted when
    // `finalRate <= Rnd.get(100)`.
    world.clear_forced_rolls();
    world.force_roll(94);
    assert!(
        effects::apply_continuous_effects(&mut world, CASTER, TARGET, &veil, None),
        "94 < 95 — it lands"
    );
    world.clear_forced_rolls();
    world.force_roll(95);
    assert!(
        !effects::apply_continuous_effects(&mut world, CASTER, TARGET, &veil, None),
        "95 is not below 95 — resisted, which an `isBad()` gate would never allow"
    );

    // The `-1` sentinel still short-circuits, and consumes no roll.
    let mut always = veil.clone();
    always.activate_rate = -1;
    world.clear_forced_rolls();
    world.force_roll(0);
    assert!(
        effects::apply_continuous_effects(&mut world, CASTER, TARGET, &always, None),
        "`activateRate == -1` returns true before any roll"
    );
}

/// As on official C4 the chance is not rounded to a whole percent, and a spell
/// has half the chance of a physical skill.
#[test]
fn skill_mastery_is_half_as_likely_for_a_spell() {
    use crate::model::components::stats::StatModifiers;
    use crate::model::stats::{BaseStat, Stat};

    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);

    // `cc2_world`'s stat-bonus table answers 1.0 for everything, so the rate
    // *is* the chance — 30.5 %.
    let mut mods = world
        .objects
        .get_component::<StatModifiers>(&CASTER)
        .cloned()
        .unwrap_or_default();
    mods.add
        .insert(Stat::SkillMastery, BaseStat::Int as i32 as f64);
    mods.mul.insert(Stat::SkillMasteryRate, 30.5);
    world.objects.add_components(&CASTER, mods);

    let spell = Skill {
        magic_type: 1,
        ..Default::default()
    };
    for (skill, forced, expected) in [
        (physical_skill(), 3_049, true),
        (physical_skill(), 3_050, false),
        (spell.clone(), 1_524, true),
        (spell, 1_525, false),
    ] {
        world.clear_forced_rolls();
        world.force_roll(forced);
        assert_eq!(
            effects::calc_skill_mastery(&mut world, CASTER, &skill),
            expected,
            "roll {forced}, magic type {}",
            skill.magic_type
        );
    }
}

fn physical_skill() -> Skill {
    Skill::default()
}

/// Skill Mastery through the real data: 330 works off STR, 331 off INT, and a
/// lucky attack skill has no reuse at all.
#[test]
fn a_mastered_attack_skill_is_ready_again_at_once() {
    use crate::model::components::stats::StatModifiers;
    use crate::model::stats::{BaseStat, Stat};
    for (passive, stat) in [(330, BaseStat::Str), (331, BaseStat::Int)] {
        let (mut world, _db, _l) = combat_test_world();
        let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
        let mastery = dist::skills().get(passive, 1).unwrap().clone();
        learn_skill(&mut world, CASTER, &mastery);
        crate::game_loop::stats::passive_skills::recompute_conditioned_passives(&mut world, CASTER);
        let granted = world
            .objects
            .get_component::<StatModifiers>(&CASTER)
            .and_then(|m| m.add.get(&Stat::SkillMastery).copied());
        assert_eq!(granted, Some(stat as i32 as f64), "skill {passive}");

        let nuke = dist::skills().get(1177, 1).unwrap().clone();
        for (roll, is_ready) in [(0, true), (9_999, false)] {
            world.objects.remove_component::<Reuses>(&CASTER);
            world.clear_forced_rolls();
            world.force_roll(roll);
            crate::game_loop::skills::cast::set_skill_reuse(&mut world, CASTER, &nuke);
            let has_reuse = world
                .objects
                .get_component::<Reuses>(&CASTER)
                .is_some_and(|reuse| !reuse.0.is_empty());
            assert_eq!(!has_reuse, is_ready, "roll {roll}");
        }
    }
}

/// `Formulas.calcEffectAbnormalTime` — a **Skill Mastery proc doubles a buff's
/// duration**, and does so on a roll entirely separate from the one that
/// collapses the cooldown.
///
/// ```java
/// // BuffInfo(…) constructor
/// _abnormalTime = Formulas.calcEffectAbnormalTime(effector, effected, skill);
/// // Formulas
/// int time = … skill.getAbnormalTime();
/// if (!skill.isStatic() && calcSkillMastery(caster, skill)) time *= 2;
/// ```
///
/// The cooldown proc (`apply_reuse`) is gated to `operateType A1`, which
/// excludes every buff; this one is gated only on `isStatic()`. That difference
/// is the mechanic: an Eva's Saint who learns Skill Mastery 331 at 77 rolls it
/// on each buff they land and sometimes gets twice the duration.
#[test]
fn skill_mastery_doubles_a_buffs_duration() {
    use crate::model::components::stats::StatModifiers;
    use crate::model::skill::effects::StatModifierEffect;
    use crate::model::stats::{BaseStat, Stat, StatModifierType};

    const TARGET: i32 = 4711;
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _t = ingame_caster(&mut world, 2, TARGET, 0, 0);

    let skill = Skill {
        id: 1085,
        level: 1,
        abnormal_type: "MAGIC_ATTACK_UP".into(),
        abnormal_time: 1200,
        // Not `isStatic()` — `magicType == 2` is what would exempt it.
        magic_type: 1,
        effects: vec![SkillEffect::StatModifier(StatModifierEffect {
            stat: Stat::MagicalAttack,
            mode: StatModifierType::Diff,
            amount: 25.0,
            ..Default::default()
        })],
        ..Default::default()
    };

    world.data.skill_data.insert_for_test(skill.clone());

    let duration = |world: &mut World| {
        // Re-applying the same abnormal type replaces the live buff in place,
        // so the freshest entry is always the one just landed.
        assert!(
            effects::apply_continuous_effects(world, CASTER, TARGET, &skill, None),
            "the buff has to land for the duration to mean anything"
        );
        let start = world.tick;
        world
            .objects
            .get_component::<Buffs>(&TARGET)
            .and_then(|b| b.0.last().map(|x| x.expires_at_tick - start))
            .expect("the buff landed")
    };

    // No Skill Mastery stat at all → `getAdd(SKILL_MASTERY, -1) == -1` bails
    // before any roll, so this is the plain 1200 s.
    assert_eq!(duration(&mut world), 12_000, "1200 s at 10 ticks/s");

    // Give the caster mastery off INT, with a rate that makes the proc certain
    // for a roll of 0 and impossible for a roll of 99.
    let mut mods = world
        .objects
        .get_component::<StatModifiers>(&CASTER)
        .cloned()
        .unwrap_or_default();
    mods.add
        .insert(Stat::SkillMastery, BaseStat::Int as i32 as f64);
    mods.mul.insert(Stat::SkillMasteryRate, 50.0);
    world.objects.add_components(&CASTER, mods);

    // The buff is magic: half of 50 %. A roll of 90 % loses, 0 % wins.
    world.clear_forced_rolls();
    world.force_roll(9_000);
    assert_eq!(
        duration(&mut world),
        12_000,
        "a losing mastery roll leaves the duration alone"
    );

    world.clear_forced_rolls();
    world.force_roll(0);
    assert_eq!(
        duration(&mut world),
        24_000,
        "the proc doubles it — 1200 s becomes 2400 s"
    );

    // A **static** skill is exempt in Java even on a proc.
    let static_skill = Skill {
        magic_type: 2,
        ..skill.clone()
    };
    world.data.skill_data.insert_for_test(static_skill.clone());
    world.clear_forced_rolls();
    world.force_roll(0);
    effects::apply_continuous_effects(&mut world, CASTER, TARGET, &static_skill, None);
    let start = world.tick;
    assert_eq!(
        world
            .objects
            .get_component::<Buffs>(&TARGET)
            .and_then(|b| b.0.last().map(|x| x.expires_at_tick - start))
            .expect("the buff landed"),
        12_000,
        "`isStatic()` skips the doubling"
    );
}
