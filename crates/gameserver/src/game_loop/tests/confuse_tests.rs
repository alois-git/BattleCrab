//! `Confuse` turns a monster on someone nearby. `RandomizeHate` turns it on someone else it
//! already hates.

use super::*;

use crate::model::formulas;
use crate::model::npc::AggroList;
use crate::model::skill::effects::SkillEffect;

const CASTER: i32 = 7001;
const CID: u32 = 1;
const MOB_ID: i32 = 47000;
const VICTIM_OID: i32 = NPC_OID;
const BYSTANDER_OID: i32 = NPC_OID + 1;

fn mob_template(id: i32) -> crate::data::npc_data::NpcTemplate {
    let mut t = crate::data::npc_data::default_template(id);
    t.type_name = "Monster".into();
    t.name = format!("Mob {id}");
    t.level = 5;
    t.base_hp_max = 500.0;
    t.collision_radius = 10.0;
    t
}

fn confuse_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = combat_test_world();
    world.data.npc_data.insert_for_test(mob_template(MOB_ID));
    (world, db, l)
}

fn set_hate(world: &mut World, npc: i32, target: i32, hate: f64) {
    world
        .objects
        .get_component_mut::<AggroList>(&npc)
        .unwrap()
        .0
        .entry(target)
        .or_default()
        .hate = hate;
}

/// Casts a skill with one effect. The magic level is part of its chance.
fn cast(
    world: &mut World,
    skill_id: i32,
    effects: Vec<SkillEffect>,
    magic_level: i32,
    target: i32,
) {
    use crate::model::skill::Skill;
    use crate::model::skill::target::TargetType;
    let skill = Skill {
        id: skill_id,
        name: format!("C{skill_id}"),
        target_type: TargetType::Enemy,
        magic_type: 1,
        magic_level,
        is_debuff: true,
        effects,
        ..Default::default()
    };
    world.data.skill_data.insert_for_test(skill.clone());
    effects::apply_skill_effects(world, CASTER, target, &skill);
}

// ---------------------------------------------------------------------------
// The chance gate
// ---------------------------------------------------------------------------

/// `magicLevel + chance - targetLevel + 30 - INT`, compared unclamped against a d100 —
/// so a high-level target can push the threshold to zero or below and the
/// effect simply never lands.
#[test]
fn calc_probability_is_magic_level_plus_chance_minus_target_level() {
    // The formula adds 30 and subtracts the target's INT, so an INT of 30 cancels out. 40 +
    // 80 - 20 = 100, so every roll succeeds.
    assert!(formulas::magic::calc_probability(
        40, 80, 20, 30, 1.0, 1.0, 99
    ));
    // 40 + 80 - 120 = 0 → nothing lands, not even roll 0.
    assert!(!formulas::magic::calc_probability(
        40, 80, 120, 30, 1.0, 1.0, 0
    ));
    // Boundary: threshold 50, roll 49 lands and 50 does not (strict `<`).
    assert!(formulas::magic::calc_probability(
        30, 40, 20, 30, 1.0, 1.0, 49
    ));
    assert!(!formulas::magic::calc_probability(
        30, 40, 20, 30, 1.0, 1.0, 50
    ));
}

#[test]
fn calc_probability_scales_by_the_attribute_and_trait_bonuses() {
    // Threshold 50. A 1.25 attribute bonus lifts it to 62.5, so roll 62 lands…
    assert!(formulas::magic::calc_probability(
        30, 40, 20, 30, 1.25, 1.0, 62
    ));
    assert!(!formulas::magic::calc_probability(
        30, 40, 20, 30, 1.25, 1.0, 63
    ));
    // …and a 0.5 trait resistance halves it to 25.
    assert!(formulas::magic::calc_probability(
        30, 40, 20, 30, 1.0, 0.5, 24
    ));
    assert!(!formulas::magic::calc_probability(
        30, 40, 20, 30, 1.0, 0.5, 25
    ));
    // They compose, and an invulnerable trait (0) means nothing ever lands.
    assert!(!formulas::magic::calc_probability(
        30, 40, 20, 30, 1.25, 0.0, 0
    ));
}

/// The gate is real end to end: an out-of-reach target is never confused.
#[test]
fn a_far_higher_level_target_is_never_confused() {
    let (mut world, _db, _l) = confuse_world();
    let mut victim = mob_template(MOB_ID);
    victim.level = 80;
    world.data.npc_data.insert_for_test(victim);
    let _c = ingame_caster(&mut world, CID, CASTER, 0, 0);
    add_test_npc(&mut world, VICTIM_OID, MOB_ID, "Monster", 80, 100, 0, 0);
    add_test_npc(&mut world, BYSTANDER_OID, MOB_ID, "Monster", 5, 150, 0, 0);
    // Magic level 1 + chance 1 + 30 - level 80 is below zero.
    cast(
        &mut world,
        9800,
        vec![SkillEffect::Confuse { chance: 1 }],
        1,
        VICTIM_OID,
    );
    assert_eq!(
        hate_on(&world, VICTIM_OID, BYSTANDER_OID),
        0.0,
        "the gate refused it"
    );
}

// ---------------------------------------------------------------------------
// Confuse
// ---------------------------------------------------------------------------

/// The candidates are sorted by object id, and players come before NPCs. An index roll of 1
/// therefore picks the bystander.
#[test]
fn a_confused_mob_turns_on_a_bystander() {
    let (mut world, _db, _l) = confuse_world();
    let _c = ingame_caster(&mut world, CID, CASTER, 0, 0);
    add_test_npc(&mut world, VICTIM_OID, MOB_ID, "Monster", 5, 100, 0, 0);
    add_test_npc(&mut world, BYSTANDER_OID, MOB_ID, "Monster", 5, 150, 0, 0);
    // The victim is currently fixated on the caster.
    set_hate(&mut world, VICTIM_OID, CASTER, 500.0);

    // Three rolls are used in this order: the magic critical roll of the cast, the chance
    // of the effect, and the index of the candidate.
    world.force_rolls([0, 0, 1]);
    cast(
        &mut world,
        9801,
        vec![SkillEffect::Confuse { chance: 100 }],
        80,
        VICTIM_OID,
    );

    let on_bystander = hate_on(&world, VICTIM_OID, BYSTANDER_OID);
    let on_caster = hate_on(&world, VICTIM_OID, CASTER);
    assert!(
        on_bystander > on_caster,
        "the bystander is now the most hated ({on_bystander} vs {on_caster})"
    );
    assert_eq!(
        world
            .objects
            .get_component::<NpcAi>(&VICTIM_OID)
            .unwrap()
            .intention,
        NpcIntention::Attack,
        "and the mob is woken into an attack"
    );
}

/// Only somebody within 500 units is chosen (C4), and a failure is told.
#[test]
fn a_confusion_reaches_five_hundred_units_and_reports_a_failure() {
    let (mut world, _db, _l) = confuse_world();
    let mut rx = ingame_caster(&mut world, CID, CASTER, 0, 0);
    add_test_npc(&mut world, VICTIM_OID, MOB_ID, "Monster", 5, 700, 0, 0);
    add_test_npc(&mut world, BYSTANDER_OID, MOB_ID, "Monster", 5, 1250, 0, 0);
    let confuse = |world: &mut World, skill_id: i32, chance: i32| {
        let effects = vec![SkillEffect::Confuse { chance }];
        cast(world, skill_id, effects, 80, VICTIM_OID);
    };

    world.force_rolls([0; 8]);
    confuse(&mut world, 9803, 100);
    assert_eq!(hate_on(&world, VICTIM_OID, CASTER), 0.0, "700 units away");
    assert_eq!(
        hate_on(&world, VICTIM_OID, BYSTANDER_OID),
        0.0,
        "550 units away"
    );

    let failure = server_packets::sm_ids::YOUR_CONFUSION_SPELL_FAILED;
    let packet = server_packets::system_message_with(failure, &[]);
    assert!(!drain(&mut rx).contains(&packet));
    world.clear_forced_rolls();
    world.force_rolls([99; 8]);
    confuse(&mut world, 9804, 1);
    assert!(drain(&mut rx).contains(&packet));
}

/// `Confuse` adds a new target and keeps the old hate, while `RandomizeHate` swaps it.
#[test]
fn confuse_adds_a_target_without_erasing_the_old_hate() {
    let (mut world, _db, _l) = confuse_world();
    let _c = ingame_caster(&mut world, CID, CASTER, 0, 0);
    add_test_npc(&mut world, VICTIM_OID, MOB_ID, "Monster", 5, 100, 0, 0);
    add_test_npc(&mut world, BYSTANDER_OID, MOB_ID, "Monster", 5, 150, 0, 0);
    set_hate(&mut world, VICTIM_OID, CASTER, 500.0);

    cast(
        &mut world,
        9802,
        vec![SkillEffect::Confuse { chance: 100 }],
        80,
        VICTIM_OID,
    );

    // The roll may pick either creature, but the caster's hate never falls.
    assert!(
        hate_on(&world, VICTIM_OID, CASTER) >= 500.0,
        "Confuse never erases existing hate, got {}",
        hate_on(&world, VICTIM_OID, CASTER)
    );
    assert!(
        world
            .objects
            .get_component::<AggroList>(&VICTIM_OID)
            .unwrap()
            .0
            .contains_key(&CASTER),
        "and the caster stays on the aggro list"
    );
}

/// With nobody else around there is nothing to turn on, and the effect is a
/// no-op rather than a panic or a self-target.
#[test]
fn confuse_with_no_bystanders_does_nothing() {
    let (mut world, _db, _l) = confuse_world();
    let _c = ingame_caster(&mut world, CID, CASTER, 0, 0);
    add_test_npc(&mut world, VICTIM_OID, MOB_ID, "Monster", 5, 100, 0, 0);
    set_hate(&mut world, VICTIM_OID, CASTER, 500.0);

    cast(
        &mut world,
        9803,
        vec![SkillEffect::Confuse { chance: 100 }],
        80,
        VICTIM_OID,
    );

    // The only visible creature is the caster, so that is who it picks — and
    // the hate simply becomes dominant, which it already was.
    assert!(
        hate_on(&world, VICTIM_OID, CASTER) >= 500.0,
        "no crash, no self-target"
    );
    assert_eq!(
        hate_on(&world, VICTIM_OID, VICTIM_OID),
        0.0,
        "the victim never targets itself"
    );
}

// ---------------------------------------------------------------------------
// RandomizeHate
// ---------------------------------------------------------------------------

const FRIEND: i32 = 7002;

fn cast_randomize_hate(world: &mut World, chance: i32) {
    cast(
        world,
        9810,
        vec![SkillEffect::RandomizeHate { chance }],
        80,
        VICTIM_OID,
    );
}

#[test]
fn randomize_hate_swaps_the_hate_of_the_caster_and_another_attacker() {
    let (mut world, _db, _l) = confuse_world();
    let _c = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _f = ingame_caster(&mut world, 2, FRIEND, 200, 0);
    add_test_npc(&mut world, VICTIM_OID, MOB_ID, "Monster", 5, 100, 0, 0);
    set_hate(&mut world, VICTIM_OID, CASTER, 500.0);
    set_hate(&mut world, VICTIM_OID, FRIEND, 20.0);

    cast_randomize_hate(&mut world, 100);

    assert_eq!(hate_on(&world, VICTIM_OID, CASTER), 20.0);
    assert_eq!(hate_on(&world, VICTIM_OID, FRIEND), 500.0);
}

#[test]
fn randomize_hate_never_picks_somebody_the_monster_does_not_hate() {
    let (mut world, _db, _l) = confuse_world();
    let _c = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _stranger = ingame_caster(&mut world, 2, FRIEND, 200, 0);
    add_test_npc(&mut world, VICTIM_OID, MOB_ID, "Monster", 5, 100, 0, 0);
    add_test_npc(&mut world, BYSTANDER_OID, MOB_ID, "Monster", 5, 150, 0, 0);
    set_hate(&mut world, VICTIM_OID, CASTER, 500.0);

    cast_randomize_hate(&mut world, 100);

    assert_eq!(hate_on(&world, VICTIM_OID, CASTER), 500.0);
    assert_eq!(hate_on(&world, VICTIM_OID, FRIEND), 0.0);
    assert_eq!(hate_on(&world, VICTIM_OID, BYSTANDER_OID), 0.0);
}

#[test]
fn randomize_hate_skips_an_attacker_more_than_1500_away() {
    let (mut world, _db, _l) = confuse_world();
    let _c = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _f = ingame_caster(&mut world, 2, FRIEND, 1700, 0);
    add_test_npc(&mut world, VICTIM_OID, MOB_ID, "Monster", 5, 100, 0, 0);
    set_hate(&mut world, VICTIM_OID, CASTER, 500.0);
    set_hate(&mut world, VICTIM_OID, FRIEND, 20.0);

    cast_randomize_hate(&mut world, 100);

    assert_eq!(hate_on(&world, VICTIM_OID, CASTER), 500.0);
}

#[test]
fn a_failed_randomize_hate_tells_the_caster() {
    let (mut world, _db, _l) = confuse_world();
    let mut rx = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _f = ingame_caster(&mut world, 2, FRIEND, 200, 0);
    add_test_npc(&mut world, VICTIM_OID, MOB_ID, "Monster", 5, 100, 0, 0);
    set_hate(&mut world, VICTIM_OID, CASTER, 500.0);
    set_hate(&mut world, VICTIM_OID, FRIEND, 20.0);
    drain(&mut rx);

    cast_randomize_hate(&mut world, -1000);

    assert_eq!(hate_on(&world, VICTIM_OID, CASTER), 500.0);
    let message = server_packets::system_message_with(
        server_packets::sm_ids::FAILED_TO_CHANGE_ATTACK_TARGET,
        &[],
    );
    assert!(drain(&mut rx).contains(&message));
}

#[test]
fn randomize_hate_ignores_a_player_target() {
    let (mut world, _db, _l) = confuse_world();
    let _c = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _v = ingame_caster(&mut world, 2, 7002, 100, 0);
    add_test_npc(&mut world, BYSTANDER_OID, MOB_ID, "Monster", 5, 150, 0, 0);

    // Must not panic, and must not invent an aggro list for the player.
    cast(
        &mut world,
        9812,
        vec![SkillEffect::RandomizeHate { chance: 100 }],
        80,
        7002,
    );
    assert!(
        world.objects.get_component::<AggroList>(&7002).is_none(),
        "players have no aggro list to shuffle"
    );
}

/// The three skills that carry *only* one of these effects — the ones that were
/// dropped whole. Confusion 2's chance is the real 80, and the Confuse skills
/// default to 100 (they declare no `<chance>` at all).
#[test]
fn real_dist_skills_parse_with_their_chances() {
    let skills = dist::skills();

    // Curse Discord (1163) is not in the list because it has the effect `Distrust`.
    for (id, chance) in [(1105, 20), (1213, 20)] {
        let skill = skills
            .get(id, 1)
            .unwrap_or_else(|| panic!("skill {id} loads"));
        let got = skill.effects.iter().find_map(|e| match e {
            SkillEffect::Confuse { chance } => Some(*chance),
            _ => None,
        });
        assert_eq!(got, Some(chance), "skill {id} carries Confuse at {chance}%");
    }
    for id in [1105, 1213] {
        assert_eq!(
            skills.get(id, 1).unwrap().effects.len(),
            1,
            "skill {id} has exactly one effect"
        );
    }

    let confusion = skills.get(2, 1).expect("Confusion loads");
    assert_eq!(
        confusion.effects.len(),
        1,
        "Confusion carries only RandomizeHate"
    );
    assert!(
        matches!(
            confusion.effects[0],
            SkillEffect::RandomizeHate { chance: 80 }
        ),
        "with its real 80% chance"
    );

    // Switch (12) also cancels the target.
    let switch = skills.get(12, 1).expect("Switch loads");
    assert!(
        switch
            .effects
            .iter()
            .any(|e| matches!(e, SkillEffect::RandomizeHate { chance: 80 }))
    );
    assert!(
        switch
            .effects
            .iter()
            .any(|e| matches!(e, SkillEffect::TargetCancel { chance: 80 })),
        "TargetCancel survives"
    );
}

/// These skills have an `abnormalTime` on the effect, where it has no meaning, and none on
/// the skill. They therefore have no duration, and the flag `CONFUSED` is never set.
#[test]
fn confuse_skills_have_no_real_abnormal_time() {
    let skills = dist::skills();
    for id in [1105, 1163, 1213] {
        assert_eq!(
            skills.get(id, 1).unwrap().abnormal_time,
            0,
            "skill {id} has no duration"
        );
    }
}

#[test]
fn target_int_lowers_the_confuse_chance() {
    use crate::model::formulas;

    // magicLevel 30 + chance 40 − targetLevel 20 = 50, so a roll of 49 lands
    // and 50 does not.
    assert!(formulas::magic::calc_probability(
        30, 40, 20, 30, 1.0, 1.0, 49
    ));
    assert!(!formulas::magic::calc_probability(
        30, 40, 20, 30, 1.0, 1.0, 50
    ));

    // 20 more INT (50 against the `+ 30`) takes the threshold to 30.
    assert!(formulas::magic::calc_probability(
        30, 40, 20, 50, 1.0, 1.0, 29
    ));
    assert!(
        !formulas::magic::calc_probability(30, 40, 20, 50, 1.0, 1.0, 30),
        "INT is subtracted before the multipliers, not after"
    );

    // …and it is inside the parenthesis: with an attribute bonus of 2 the
    // resisted threshold is (50 − 20)·2 = 60, not 50·2 − 20 = 80.
    assert!(formulas::magic::calc_probability(
        30, 40, 20, 50, 2.0, 1.0, 59
    ));
    assert!(!formulas::magic::calc_probability(
        30, 40, 20, 50, 2.0, 1.0, 60
    ));
}
