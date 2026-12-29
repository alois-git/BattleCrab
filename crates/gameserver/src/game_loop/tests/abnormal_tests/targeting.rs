//! Effects that move or refuse a target: target cancel and the resistances
//! that lower it, target me, locked targets, untargetable, the undead aura.

use super::*;

/// `TargetCancel` drops the victim's target and aborts what they were doing.
#[test]
fn target_cancel_clears_the_target_and_aborts() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let mut vout = ingame_caster(&mut world, VICTIM_CID, VICTIM, 50, 0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 60, 0, 0);

    // The victim is targeting the mob and casting.
    world
        .objects
        .get_component_mut::<TargetRef>(&VICTIM)
        .unwrap()
        .0 = Some(NPC_OID);
    use_magic(&mut world, VICTIM_CID, VICTIM, 91, false, false);
    assert!(world.objects.has_component::<Casting>(&VICTIM));
    drain(&mut vout);

    // The first forced roll is an unused magic critical roll. The second one is the chance
    // roll, which could fail even for a skill with a chance of 100.
    world.force_rolls([0, 0]);
    land(&mut world, TCANCEL_ID, VICTIM);
    assert_eq!(
        world.objects.get_component::<TargetRef>(&VICTIM).unwrap().0,
        None,
        "the target is dropped"
    );
    assert!(
        !world.objects.has_component::<Casting>(&VICTIM),
        "and the cast is aborted"
    );
}

/// A 0% `TargetCancel` does nothing — proof the chance roll is consulted.
#[test]
fn zero_chance_target_cancel_does_nothing() {
    let (mut world, _db, _l) = cc2_world();
    world.data.skill_data.insert_for_test(cc_skill(
        9315,
        SkillEffect::TargetCancel { chance: 0 },
        "NONE",
    ));
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 50, 0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 60, 0, 0);

    world
        .objects
        .get_component_mut::<TargetRef>(&VICTIM)
        .unwrap()
        .0 = Some(NPC_OID);
    // The chance is `magicLevel + chance - level + 30 - INT`, which leaves a few percent
    // even here. The highest roll makes it fail.
    world.force_rolls(std::iter::repeat_n(99, 8));
    land(&mut world, 9315, VICTIM);
    assert_eq!(
        world.objects.get_component::<TargetRef>(&VICTIM).unwrap().0,
        Some(NPC_OID),
        "a 0% target-cancel leaves the target alone"
    );
}

// ---------------------------------------------------------------------------
// Abnormal visual effects
// ---------------------------------------------------------------------------

/// Invincibility refuses `TargetCancel` before the chance is rolled.
#[test]
fn an_invincible_target_ignores_target_cancel() {
    for abnormal in [
        "ABNORMAL_INVINCIBILITY",
        "INVINCIBILITY_SPECIAL",
        "INVINCIBILITY",
    ] {
        let (mut world, _db, _l) = cc2_world();
        let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
        let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 50, 0);
        add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 60, 0, 0);
        world
            .objects
            .get_component_mut::<TargetRef>(&VICTIM)
            .unwrap()
            .0 = Some(NPC_OID);

        // A buff whose only relevant property is its abnormal type.
        world
            .data
            .skill_data
            .insert_for_test(cc_skill(9320, SkillEffect::Lucky, abnormal));
        land(&mut world, 9320, VICTIM);

        land(&mut world, TCANCEL_ID, VICTIM);
        assert_eq!(
            world.objects.get_component::<TargetRef>(&VICTIM).unwrap().0,
            Some(NPC_OID),
            "{abnormal} vetoes the cancel"
        );
    }
}

/// The chance to cancel a target falls with the target's level.
#[test]
fn target_cancel_slides_off_a_much_higher_level_target() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 50, 0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 60, 0, 0);
    world
        .objects
        .get_component_mut::<TargetRef>(&VICTIM)
        .unwrap()
        .0 = Some(NPC_OID);
    // `cc_skill` carries `magic_level: 0` and the fixture chance is 100, so the
    // threshold is `0 + 100 - level`: put the victim past it.
    world
        .objects
        .get_component_mut::<Player>(&VICTIM)
        .unwrap()
        .level = 100;

    // The chance is `magicLevel + chance - level + 30 - INT`, which leaves a few percent
    // even here. The highest roll makes it fail.
    world.force_rolls(std::iter::repeat_n(99, 8));
    land(&mut world, TCANCEL_ID, VICTIM);
    assert_eq!(
        world.objects.get_component::<TargetRef>(&VICTIM).unwrap().0,
        Some(NPC_OID),
        "a level-100 target keeps its mark against a magic-level-0 skill"
    );
}

#[test]
fn a_trait_resistance_lowers_the_target_cancel_chance() {
    use crate::model::skill::traits::TraitType;

    let cancel = |resist: bool| {
        let (mut world, _db, _l) = cc2_world();
        let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
        let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 50, 0);
        add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 60, 0, 0);
        world
            .objects
            .get_component_mut::<TargetRef>(&VICTIM)
            .unwrap()
            .0 = Some(NPC_OID);
        // Give the cancel a trait the victim can resist.
        let mut skill = world.data.skill_data.get(TCANCEL_ID, 1).unwrap().clone();
        skill.trait_type = TraitType::Shock;
        world.data.skill_data.insert_for_test(skill.clone());
        if resist {
            effects::merge_defence_traits(&mut world, VICTIM, &[(TraitType::Shock, 0.5)]);
        }
        // Threshold is `0 + 100 - level` (~99 here); halve it and a 60 roll
        // stops landing.
        world.force_rolls([0, 60]);
        effects::apply_skill_effects(&mut world, CASTER, VICTIM, &skill);
        world.objects.get_component::<TargetRef>(&VICTIM).unwrap().0
    };

    assert_eq!(cancel(false), None, "unresisted, the cancel lands");
    assert_eq!(
        cancel(true),
        Some(NPC_OID),
        "a 50% SHOCK resistance halves the threshold and the same roll misses"
    );
}

#[test]
fn an_element_resistance_lowers_the_target_cancel_chance() {
    use crate::model::stats::{Element, Stat};

    let cancel = |resist: bool| {
        let (mut world, _db, _l) = cc2_world();
        let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
        let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 50, 0);
        add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 60, 0, 0);
        world
            .objects
            .get_component_mut::<TargetRef>(&VICTIM)
            .unwrap()
            .0 = Some(NPC_OID);
        let mut skill = world.data.skill_data.get(TCANCEL_ID, 1).unwrap().clone();
        skill.attribute_type = Some(Element::Fire);
        skill.attribute_value = 20;
        world.data.skill_data.insert_for_test(skill.clone());
        if resist {
            let mods = world
                .objects
                .get_component_mut::<model::components::stats::StatModifiers>(&VICTIM)
                .unwrap();
            *mods.add.entry(Stat::FireRes).or_insert(0.0) += 300.0;
        }
        // The resistance lowers the threshold from about 99 to about 74, so a roll of 80
        // fails only for the resisting target.
        world.force_rolls([0, 80]);
        effects::apply_skill_effects(&mut world, CASTER, VICTIM, &skill);
        world.objects.get_component::<TargetRef>(&VICTIM).unwrap().0
    };

    assert_eq!(cancel(false), None, "unresisted, the cancel lands");
    assert_eq!(
        cancel(true),
        Some(NPC_OID),
        "the fire resistance scaled the threshold under the same roll"
    );
}

/// `TargetMe` only works on players and summons. Monsters are taunted by the `AddHate` and
/// `GetAgro` effects of the same skills.
#[test]
fn target_me_locks_a_playable_and_ignores_a_monster() {
    let (mut world, _db, _l) = cc2_world();
    world
        .data
        .skill_data
        .insert_for_test(cc_skill(9331, SkillEffect::TargetMe, "TARGET_ME"));
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 100, 0, 0);
    let victim = 5951;
    let _v = ingame_player_access(&mut world, 2, victim, 0);

    // A monster: nothing happens, no lock.
    land(&mut world, 9331, NPC_OID);
    assert!(
        !world
            .objects
            .has_component::<model::components::combat::LockedTarget>(&NPC_OID),
        "Java's isPlayable() guard means a mob is never locked by TargetMe"
    );

    // A player: target forced to the caster and locked there.
    land(&mut world, 9331, victim);
    assert_eq!(
        world
            .objects
            .get_component::<TargetRef>(&victim)
            .and_then(|t| t.0),
        Some(CASTER),
        "the victim's selection is dragged onto the taunter"
    );
    assert_eq!(
        world
            .objects
            .get_component::<model::components::combat::LockedTarget>(&victim)
            .map(|l| l.0),
        Some(CASTER),
        "…and locked"
    );

    // `TargetMe.onExit` — the lock goes with the buff.
    effects::handle_buff_expire(&mut world, victim, 9331);
    assert!(
        !world
            .objects
            .has_component::<model::components::combat::LockedTarget>(&victim),
        "the lock must not outlive the taunt"
    );
}

/// While the lock holds, the victim cannot select another NPC. Players and items can still
/// be selected.
#[test]
fn a_locked_target_cannot_click_a_different_npc() {
    let (mut world, _db, _l) = cc2_world();
    world
        .data
        .skill_data
        .insert_for_test(cc_skill(9332, SkillEffect::TargetMe, "TARGET_ME"));
    let mut out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 100, 0, 0);
    let other_npc = NPC_OID + 1;
    add_test_npc(&mut world, other_npc, 20001, "Monster", 5, 120, 0, 0);

    // Lock the caster onto the first mob, then try to click the second.
    world
        .objects
        .add_components(&CASTER, model::components::combat::LockedTarget(NPC_OID));
    drain(&mut out);
    handle_action(&mut world, CID, &action_body(other_npc, 0));
    let pkts = drain(&mut out);
    assert!(
        has_system_message(
            &pkts,
            server_packets::sm_ids::FAILED_TO_CHANGE_ATTACK_TARGET
        ),
        "the refusal is explained, not silent"
    );
    assert_ne!(
        world
            .objects
            .get_component::<TargetRef>(&CASTER)
            .and_then(|t| t.0),
        Some(other_npc),
        "and the selection did not move"
    );

    // The locked NPC itself is still clickable.
    handle_action(&mut world, CID, &action_body(NPC_OID, 0));
    assert_eq!(
        world
            .objects
            .get_component::<TargetRef>(&CASTER)
            .and_then(|t| t.0),
        Some(NPC_OID),
        "the taunter is exactly who you are allowed to click"
    );
}

/// The priest auras against the undead (such as Holy Aura 107) sweep the area around the
/// caster but only affect undead monsters.
#[test]
fn an_undead_aura_spares_the_living_and_the_caster() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let ally = CASTER + 1;
    let _a = ingame_player(&mut world, CID + 1, ally, 40, 0, 0);

    let undead = NPC_OID;
    let living = NPC_OID + 1;
    add_test_npc(&mut world, undead, 90201, "Monster", 20, 60, 0, 0);
    add_test_npc(&mut world, living, 90202, "Monster", 20, 80, 0, 0);
    {
        let mut t = world.data.npc_data.get(90201).cloned().unwrap();
        t.race = Some(crate::enums::Race::Undead.ordinal());
        world.data.npc_data.insert_for_test(t);
    }

    let passes = |world: &World, oid: i32| {
        affect::passes_affect_object(world, CASTER, oid, AffectObject::UndeadRealEnemy)
    };

    assert!(
        passes(&world, undead),
        "an undead mob is the intended target"
    );
    assert!(!passes(&world, living), "a living mob is not");
    assert!(!passes(&world, ally), "and neither is a friendly player");
    assert!(
        !passes(&world, CASTER),
        "\"you are not an enemy of yourself\""
    );
}
