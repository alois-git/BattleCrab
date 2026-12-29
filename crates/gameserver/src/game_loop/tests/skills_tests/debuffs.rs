//! Debuffs: the land rate, resistances and traits,
//! and the damage block.

use super::*;

/// Decrease Speed (1160) slows the monster from 120 to 96. The first roll is for a magic
/// critical and the second for the debuff.
#[test]
fn single_target_debuff_lands_and_reports_chance() {
    use model::components::stats::Speeds;

    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = spawn_debuff_target(&mut world, &mut a_rx);

    let skill = world
        .data
        .skill_data
        .get(1160, 1)
        .expect("Decrease Speed")
        .clone();
    assert!(skill.is_bad() && skill.affect_scope == AffectScope::Single);
    world.force_rolls([0, 0]); // magic-crit roll, then land roll (0 < 95 → lands)
    effects::apply_skill_effects(&mut world, 3001, npc_oid, &skill);

    // Debuff applied to the mob: run speed recomputed to base 120 × 0.80 = 96.
    let speed = world
        .objects
        .get_component::<Speeds>(&npc_oid)
        .unwrap()
        .run_spd;
    assert!(
        (speed - 96.0).abs() < 1e-6,
        "run speed debuffed to 96, got {speed}"
    );

    // The caster gets a message only when the debuff fails.
    let msgs = drain(&mut a_rx);
    assert!(
        !msgs
            .iter()
            .any(|p| sysmsg_id(p) == Some(server_packets::sm_ids::S1_HAS_RESISTED_YOUR_S2)),
        "a landed debuff sends no resist message",
    );
}

/// The same cast that fails its landing roll leaves the mob unslowed and sends
/// the caster the "<target> has resisted <skill>" line. The land roll is
/// forced to 95, which is not below the 95 cap, so it resists.
#[test]
fn single_target_debuff_resisted_leaves_target_and_reports() {
    use model::components::stats::Speeds;

    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = spawn_debuff_target(&mut world, &mut a_rx);

    let skill = world
        .data
        .skill_data
        .get(1160, 1)
        .expect("Decrease Speed")
        .clone();
    world.force_rolls([0, 95]); // magic-crit roll, then land roll (95 >= 95 → resisted)
    effects::apply_skill_effects(&mut world, 3001, npc_oid, &skill);

    // No debuff: run speed stays at the mob's base 120.
    let speed = world
        .objects
        .get_component::<Speeds>(&npc_oid)
        .unwrap()
        .run_spd;
    assert!(
        (speed - 120.0).abs() < 1e-6,
        "run speed unchanged on resist, got {speed}"
    );

    let msgs = drain(&mut a_rx);
    assert!(
        msgs.iter()
            .any(|p| sysmsg_id(p) == Some(server_packets::sm_ids::S1_HAS_RESISTED_YOUR_S2)),
        "caster received the debuff-resisted message",
    );
}

/// A target that is immune to stuns (`SHOCK`) has a chance of 0, below the usual minimum.
#[test]
fn a_shock_debuff_is_scaled_by_the_targets_shock_defence() {
    use crate::game_loop::skills::effects::merge_defence_traits;
    use model::skill::traits::TraitType;

    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = spawn_debuff_target(&mut world, &mut a_rx);

    let mut skill = world
        .data
        .skill_data
        .get(1160, 1)
        .expect("Decrease Speed")
        .clone();
    skill.trait_type = TraitType::Shock;

    // With a roll of 0, the debuff always succeeds against a target that is not immune.
    let resisted = |msgs: &[Vec<u8>]| {
        msgs.iter()
            .any(|p| sysmsg_id(p) == Some(server_packets::sm_ids::S1_HAS_RESISTED_YOUR_S2))
    };
    world.force_rolls([0, 0]); // magic-crit roll, then the land roll
    effects::apply_skill_effects(&mut world, 3001, npc_oid, &skill);
    let msgs = drain(&mut a_rx);
    assert!(
        !resisted(&msgs),
        "unprotected, the stun lands under the 95 cap"
    );

    // Invulnerable to SHOCK: the rate drops to 0, so the same roll resists
    // (`finalRate <= Rnd.get(100)`).
    merge_defence_traits(&mut world, npc_oid, &[(TraitType::Shock, 1.0)]);
    world.force_rolls([0, 0]);
    effects::apply_skill_effects(&mut world, 3001, npc_oid, &skill);
    let msgs = drain(&mut a_rx);
    assert!(
        resisted(&msgs),
        "SHOCK invulnerability refuses the debuff outright",
    );
}

/// Detect Beast Weakness (80) shows an icon and ends after its time.
#[test]
fn attack_trait_lands_as_an_icon_only_buff() {
    let (mut world, ..) = test_world();
    world.data = dist::game_data_owned();

    let mut rx = ingame_player_access(&mut world, 1, 5701, 0);
    drain(&mut rx);
    world
        .objects
        .get_component_mut::<SkillBook>(&5701)
        .unwrap()
        .0
        .insert(80, 1);
    world
        .objects
        .get_component_mut::<Vitals>(&5701)
        .unwrap()
        .cur_mp = 200.0;

    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(80, false));
    advance_world(&mut world, 30); // hitTime 1500 ms
    assert_eq!(
        pbuffs(&world, 5701),
        1,
        "Detect Beast Weakness lands as one buff"
    );

    world.tick += 6000; // abnormalTime 600 s
    apply_due_tasks(&mut world);
    assert_eq!(pbuffs(&world, 5701), 0, "expires after abnormalTime");
}

/// Celestial Shield (1418) blocks all damage except damage over time.
#[test]
fn damage_block_refuses_incoming_hp_damage_except_a_dot() {
    let (mut world, ..) = test_world();
    world.data = dist::game_data_owned();

    // The cast time depends on the casting speed. A fighter would need minutes for this
    // skill.
    let mut chr = dummy_char(5801, "Shielded");
    chr.class_id = 10;
    chr.base_class_id = 10;
    chr.skills = vec![(1418, 1, 0)];
    let bundle = Player::from_char(&world.data, &chr);
    let mut rx = ingame_bundle(&mut world, 1, vec![], bundle);
    world
        .objects
        .get_component_mut::<Vitals>(&5801)
        .unwrap()
        .cur_mp = 200.0;
    drain(&mut rx);

    handle_action(&mut world, 1, &action_body(5801, 0)); // self-target
    drain(&mut rx);
    handle_request_magic_skill_use(&mut world, 1, &magic_skill_use_body(1418, false));
    advance_world(&mut world, 60); // hitTime 4000 ms

    assert_eq!(
        pbuffs(&world, 5801),
        1,
        "Celestial Shield lands as one buff"
    );
    assert_eq!(
        world.objects.get_component::<Buffs>(&5801).unwrap().0[0].effect_flags
            & (model::skill::effect_flag::HP_BLOCK | model::skill::effect_flag::MP_BLOCK),
        model::skill::effect_flag::HP_BLOCK | model::skill::effect_flag::MP_BLOCK,
        "both HP_BLOCK and MP_BLOCK set"
    );

    // Zero CP so a landed hit reduces HP directly, not absorbed by CP first
    // (the synthetic attacker oid below reads as "playable", which triggers
    // that absorb branch in `player_receive_damage`).
    world
        .objects
        .get_component_mut::<PlayerVitals>(&5801)
        .unwrap()
        .cur_cp = 0.0;
    let hp_before = pvit(&world, 5801).cur_hp;
    // A huge non-DoT hit: refused outright.
    combat::apply_physical_damage(&mut world, 90001, 5801, 999_999.0, false, false);
    assert_eq!(
        pvit(&world, 5801).cur_hp,
        hp_before,
        "HP_BLOCK refuses a normal hit"
    );
    // Damage over time still counts.
    combat::apply_physical_damage(&mut world, 90001, 5801, 5.0, true, false);
    assert_eq!(
        pvit(&world, 5801).cur_hp,
        hp_before - 5.0,
        "a DoT tick still lands through HP_BLOCK"
    );
}

#[test]
fn a_trait_resistance_lowers_the_lethal_chance() {
    use model::skill::effects::SkillEffect;
    use model::skill::traits::TraitType;

    let lethal = |resist: bool| {
        let (mut world, _db_rx, _link_rx) = combat_test_world();
        let mut a_rx = ingame_caster(&mut world, 1, 3001, 0, 0);
        let npc_oid = spawn_debuff_target(&mut world, &mut a_rx);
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

        let mut skill = world.data.skill_data.get(1160, 1).expect("fixture").clone();
        skill.id = 9900;
        skill.magic_type = 0;
        skill.activate_rate = -1;
        skill.magic_level = 80; // well above the mob, so the level gate passes
        skill.trait_type = TraitType::Shock;
        skill.effects = vec![SkillEffect::Lethal {
            full_lethal: 100.0,
            half_lethal: 0.0,
        }];
        if resist {
            effects::merge_defence_traits(&mut world, npc_oid, &[(TraitType::Shock, 0.5)]);
        }
        // magic-crit throwaway, then the full-lethal roll (`Rnd.get(1000000)
        // / 10000.0`): 60 % is under the unresisted 100 but over the halved 50.
        world.force_rolls([0, 600_000]);
        effects::apply_skill_effects(&mut world, 3001, npc_oid, &skill);
        world
            .objects
            .get_component::<Vitals>(&npc_oid)
            .unwrap()
            .cur_hp
    };

    assert_eq!(lethal(false), 1.0, "unresisted, the lethal lands");
    assert!(
        lethal(true) > 1.0,
        "a 50% SHOCK resistance halves the kill chance and the same roll misses"
    );
}
