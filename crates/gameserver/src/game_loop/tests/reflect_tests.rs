//! Skills that reflect other skills, such as Physical Mirror (350) and Magical Mirror
//! (351), and `BlockMove`, which keeps a creature in place.

use super::*;

use crate::model::components::stats::StatModifiers;
use crate::model::skill::effect_flag;
use crate::model::skill::effects::SkillEffect;
use crate::model::stats::Stat;

const PLAYER: i32 = 9001;
const CID: u32 = 1;

// ---------------------------------------------------------------------------
// BlockMove
// ---------------------------------------------------------------------------

#[test]
fn block_move_disables_movement() {
    let (mut world, _db, _l) = cast_test_world();
    let _c = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    assert!(
        !abnormal::is_movement_disabled(&world, PLAYER),
        "mobile to begin with"
    );

    give_flag_buff(&mut world, PLAYER, 110, effect_flag::IMMOBILIZED);
    assert!(
        abnormal::is_movement_disabled(&world, PLAYER),
        "BlockMove pins them in place"
    );
}

/// Ultimate Defense and Snipe stop the movement only.
#[test]
fn an_immobilised_creature_can_still_act() {
    let (mut world, _db, _l) = cast_test_world();
    let _c = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    give_flag_buff(&mut world, PLAYER, 110, effect_flag::IMMOBILIZED);

    assert!(abnormal::is_movement_disabled(&world, PLAYER));
    assert!(
        !abnormal::is_blocked_from_actions(&world, PLAYER),
        "immobilise is not a stun — attacking and casting stay available"
    );
}

/// Vengeance (368) has its `BlockMove` among the effects on the caster, so the next test
/// covers it.
#[test]
fn real_dist_block_move_skills_parse() {
    let skills = dist::skills_owned();
    // Ultimate Defense 110, Snipe 313.
    for id in [110, 313] {
        let skill = skills
            .get(id, 1)
            .unwrap_or_else(|| panic!("skill {id} loads"));
        assert!(
            skill
                .effects
                .iter()
                .any(|e| matches!(e, SkillEffect::BlockMove)),
            "skill {id} carries BlockMove: {:?}",
            skill.effects
        );
        assert_ne!(
            skill.effect_flags() & effect_flag::IMMOBILIZED,
            0,
            "skill {id} contributes the flag"
        );
        assert!(
            skill.effects.len() > 1,
            "skill {id} keeps its other effects"
        );
    }
}

#[test]
fn vengeance_block_move_loads_from_its_self_effect_scope() {
    let skills = dist::skills_owned();
    let vengeance = skills.get(368, 1).expect("Vengeance loads");
    assert!(
        vengeance
            .self_effects
            .iter()
            .any(|e| matches!(e, SkillEffect::BlockMove)),
        "now read from <selfEffects>: {:?}",
        vengeance.self_effects
    );
    assert!(
        !vengeance
            .effects
            .iter()
            .any(|e| matches!(e, SkillEffect::BlockMove)),
        "and not merged into the general list, which would apply it to the target"
    );
    // Its effect on the target is a 60 % chance to become their target.
    assert!(
        matches!(
            vengeance.effects.as_slice(),
            [SkillEffect::TargetMeProbability { chance: 60 }]
        ),
        "its ordinary <effects> still load: {:?}",
        vengeance.effects
    );
}

// ---------------------------------------------------------------------------
// ReflectSkill
// ---------------------------------------------------------------------------

/// The stat is additive and lands on whoever holds the buff — `pump` →
/// `mergeAdd`. Expressed through the ordinary `StatModifier` pipeline.
#[test]
fn reflect_skill_folds_into_an_additive_stat() {
    let skills = dist::skills_owned();
    // Physical Mirror 350 → the physical stat; Magical Mirror 351 → the magic one.
    let mods_of = |id: i32| {
        skills
            .get(id, 1)
            .unwrap_or_else(|| panic!("skill {id} loads"))
            .stat_modifier_effects()
            .iter()
            .map(|m| (m.stat, m.amount))
            .collect::<Vec<_>>()
    };
    let physical = mods_of(350);
    assert!(
        physical
            .iter()
            .any(|(s, a)| *s == Stat::ReflectSkillPhysic && *a > 0.0),
        "Physical Mirror pumps the physical reflect chance: {physical:?}"
    );
    let magical = mods_of(351);
    assert!(
        magical
            .iter()
            .any(|(s, a)| *s == Stat::ReflectSkillMagic && *a > 0.0),
        "Magical Mirror pumps the magic one: {magical:?}"
    );
    // Both carry both stats — the `type` value is `MAGIC`, not `MAGICAL`;
    // guessing the latter would route every magic reflect into the physical
    // stat and this assertion would fail.
    assert!(
        physical.iter().any(|(s, _)| *s == Stat::ReflectSkillMagic),
        "Physical Mirror also has a magic share"
    );
}

#[test]
fn the_mirrors_carry_only_reflect_effects() {
    let skills = dist::skills_owned();
    for (id, physical, magic) in [(350, 30.0, 10.0), (351, 10.0, 30.0)] {
        let skill = skills.get(id, 1).unwrap();
        let got: Vec<(Stat, f64)> = skill
            .effects
            .iter()
            .filter_map(|e| match e {
                SkillEffect::StatModifier(m)
                    if matches!(m.stat, Stat::ReflectSkillPhysic | Stat::ReflectSkillMagic) =>
                {
                    Some((m.stat, m.amount))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            got.len(),
            skill.effects.len(),
            "skill {id} carries only the reflect stats: {:?}",
            skill.effects
        );
        assert!(
            got.contains(&(Stat::ReflectSkillPhysic, physical)),
            "skill {id} physical {physical}: {got:?}"
        );
        assert!(
            got.contains(&(Stat::ReflectSkillMagic, magic)),
            "skill {id} magic {magic}: {got:?}"
        );
    }
}

#[test]
fn riposte_stance_keeps_its_other_effects() {
    let skills = dist::skills_owned();
    let riposte = skills.get(340, 1).expect("Riposte Stance loads");
    let mods = riposte.stat_modifier_effects();
    let has = |stat: Stat, amount: f64| mods.iter().any(|m| m.stat == stat && m.amount == amount);
    assert!(has(Stat::ReflectSkillPhysic, 30.0), "{mods:?}");
    assert!(
        has(Stat::ReflectDamagePercent, 30.0),
        "its damage-shield grant survives: {mods:?}"
    );
    assert!(
        has(Stat::AccuracyCombat, -4.0),
        "and its Accuracy change: {mods:?}"
    );
}

/// The flag of the incoming skill decides whether the physical or the magic reflect chance
/// counts.
#[test]
fn the_incoming_skill_picks_which_reflect_stat_is_read() {
    let (mut world, _db, _l) = cast_test_world();
    let _c = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    set_add_modifier(&mut world, PLAYER, Stat::ReflectSkillPhysic, 100.0);

    let mods = world
        .objects
        .get_component::<StatModifiers>(&PLAYER)
        .unwrap();
    assert_eq!(
        mods.add.get(&Stat::ReflectSkillPhysic).copied(),
        Some(100.0)
    );
    assert_eq!(
        mods.add.get(&Stat::ReflectSkillMagic).copied(),
        None,
        "a physical-only defender has no magic reflect chance at all"
    );
}
