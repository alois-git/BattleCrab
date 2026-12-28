//! When an effect fires and stops: next-action chaining, a caster shrugging
//! one off, second-stage and end-effect firing, and the castable operate
//! types.

use super::*;

/// **The `operateType` fail-closed bug.** `use_magic_on` returns outright for
/// anything that is neither `Active` nor `Channeling`, and the parser dropped
/// every unmapped `operateType` to `Other` — so **A3** (Blinding Blow 321,
/// Vengeance 368, Evade Shot 369, Critical Blow 409, Aura Flare 1231) and
/// **CA5** (Battle Stance 426, Spell Stance 427) were seven learnable skills
/// that could not be cast at all.
///
/// Unlike the rest of this epic's gaps, this one fails *closed*: the skill did
/// nothing because the cast never started, not because an effect was missing.
#[test]
fn a3_and_ca5_skills_parse_as_castable_operate_types() {
    use crate::model::skill::target::OperateType;

    let skills = dist::skills();
    for (id, name, expected) in [
        (321, "Blinding Blow", OperateType::Active),
        (409, "Critical Blow", OperateType::Active),
        (1231, "Aura Flare", OperateType::Active),
        (426, "Battle Stance", OperateType::Channeling),
        (427, "Spell Stance", OperateType::Channeling),
    ] {
        let s = skills.get(id, 1).unwrap_or_else(|| panic!("{name} ({id})"));
        assert_eq!(
            s.operate_type, expected,
            "{name} ({id}) must be castable — `Other` makes `use_magic_on` bail"
        );
    }
    // A3 is continuous, which is read off the string and not this enum.
    assert!(
        skills.get(321, 1).unwrap().is_continuous,
        "A3 is one of Java's continuous types"
    );
}

/// `<nextActionAttack>`: the character attacks the target after the cast.
/// As on official C4 a forced cast (Ctrl) leaves them standing.
#[test]
fn only_a_next_action_attack_skill_leaves_the_caster_swinging() {
    use crate::model::skill::NextAction;
    let power_strike = dist::skills().get(3, 1).expect("Power Strike").clone();
    assert_eq!(power_strike.next_action, NextAction::Attack);
    let wind_strike = dist::skills().get(1177, 1).expect("Wind Strike").clone();
    assert_eq!(wind_strike.next_action, NextAction::None);

    assert!(attacks_after_casting(&power_strike, false));
    assert!(!attacks_after_casting(&power_strike, true));
    assert!(!attacks_after_casting(&wind_strike, false));
}

/// Casts `skill` at a monster the caster is already attacking, and tells
/// whether the caster attacks it once the cast is over.
fn attacks_after_casting(skill: &Skill, ctrl: bool) -> bool {
    let (mut world, _db, _l) = combat_test_world();
    let mut out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let mob = NPC_OID;
    add_test_npc(&mut world, mob, 20001, "Monster", 20, 30, 0, 0);
    let mut skill = skill.clone();
    skill.conditions.clear();
    learn_skill(&mut world, CASTER, &skill);
    let vitals = world.objects.get_component_mut::<Vitals>(&mob).unwrap();
    vitals.max_hp = 1_000_000;
    vitals.cur_hp = 1_000_000.0;
    let vitals = world.objects.get_component_mut::<Vitals>(&CASTER).unwrap();
    vitals.max_mp = 1_000;
    vitals.cur_mp = 1_000.0;
    handle_action(&mut world, CID, &action_body(mob, 0));
    handle_action(&mut world, CID, &action_body(mob, 0));
    advance_world(&mut world, 30);
    drain(&mut out);

    handle_request_magic_skill_use(&mut world, CID, &magic_skill_use_body(skill.id, ctrl));
    advance_world(&mut world, 5);
    let is_casting = |world: &World| world.objects.has_component::<Casting>(&CASTER);
    for _ in 0..30 {
        if is_casting(&world) {
            break;
        }
        advance_world(&mut world, 1);
    }
    assert!(is_casting(&world), "the cast started");
    while is_casting(&world) {
        advance_world(&mut world, 1);
    }
    advance_world(&mut world, 1);
    world
        .objects
        .get_component::<Intent>(&CASTER)
        .is_some_and(|i| matches!(i.0, model::PlayerIntent::Attack { .. }))
}

/// **Anchor (1170) was doing half its job.** Its own description promises the
/// body goes "completely rigid for 5 seconds **and** causes paralysis for 5
/// seconds" — and that second half is an `<endEffects>` block firing
/// `CallSkill(6091)` when the first stage comes off. Neither the `END` effect
/// scope nor `CallSkill` existed, so the second stage never happened.
///
/// This is the last learnable gap G34's census had left, and it only surfaced
/// because the S8 gate forced every residual entry to be *examined* rather
/// than counted.
///
/// On CT_0 Anchor (1170) is a plain `Paralyze` with no `<endEffects>`; the
/// datapack's only `<endEffects>` carrier is Item Skill: Paralyze (3088),
/// whose end stage calls Paralyze 5171 (`stats/skills/03000-03099.xml`), so
/// the parse is pinned on that one.
#[test]
fn anchors_second_stage_fires_when_the_first_expires() {
    let skills = dist::skills();
    let item_paralyze = skills.get(3088, 1).expect("Item Skill: Paralyze");
    assert_eq!(
        item_paralyze.end_effects.len(),
        1,
        "the <endEffects> block is parsed, not dropped"
    );
    assert!(
        matches!(
            item_paralyze.end_effects[0],
            SkillEffect::CallSkill { skill_id: 5171, .. }
        ),
        "and it calls the Paralyze 5171 stage, got {:?}",
        item_paralyze.end_effects[0]
    );
}

/// The behavioural half: the called skill has to actually land when the first
/// stage expires.
#[test]
fn an_end_effect_call_skill_lands_on_expiry() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let victim = CASTER + 1;
    let _v = ingame_player(&mut world, CID + 1, victim, 40, 0, 0);

    // The second stage, and a first stage whose *end* calls it.
    world
        .data
        .skill_data
        .insert_for_test(cc_skill(9461, SkillEffect::Root, "PARALYZE"));
    let mut first = cc_skill(9460, SkillEffect::Root, "RIGID");
    first.end_effects = vec![SkillEffect::CallSkill {
        skill_id: 9461,
        skill_level: 1,
        chance: 100,
    }];
    world.data.skill_data.insert_for_test(first.clone());

    let has = |world: &World, id: i32| has_buff(world, victim, id);

    effects::apply_skill_effects(&mut world, CASTER, victim, &first);
    assert!(has(&world, 9460), "the first stage is up");
    assert!(!has(&world, 9461), "the second has not fired yet");

    effects::handle_buff_expire(&mut world, victim, 9460);

    assert!(!has(&world, 9460), "the first stage is gone");
    assert!(
        has(&world, 9461),
        "and its expiry fired the second — the half Anchor was missing"
    );
}
