//! The PvP bonus and PvE penalty stat pairs, and where each is read.

use super::*;

/// CT_0 has no `calculatePvpPveBonus`: each damage formula reads the
/// attacker's PvP damage stat and scales the target's defence by its PvP
/// defence stat, and only when both sides are playable.
#[test]
fn pvp_stats_apply_only_between_playables() {
    use crate::game_loop::combat::{pvp_def, pvp_dmg};
    use crate::model::stats::Stat;

    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let victim = CASTER + 1;
    let _v = ingame_player(&mut world, CID + 1, victim, 40, 0, 0);
    add_test_npc(&mut world, NPC_OID, 90001, "Monster", 40, 100, 0, 0);

    assert_eq!(
        pvp_dmg(&world, CASTER, victim, Stat::PvpPhysicalAttackDamage),
        1.0
    );
    stack_mul_modifier(&mut world, CASTER, Stat::PvpPhysicalAttackDamage, 1.5);
    stack_mul_modifier(&mut world, victim, Stat::PvpPhysicalAttackDefence, 1.5);
    assert_eq!(
        pvp_dmg(&world, CASTER, victim, Stat::PvpPhysicalAttackDamage),
        1.5
    );
    assert_eq!(
        pvp_def(&world, CASTER, victim, Stat::PvpPhysicalAttackDefence),
        1.5
    );
    assert_eq!(
        pvp_dmg(&world, CASTER, NPC_OID, Stat::PvpPhysicalAttackDamage),
        1.0,
        "an NPC target is not PvP"
    );
}

/// End-to-end: the bonus has to *reach* the damage. A helper that computes the
/// right number and is never multiplied in is the exact failure mode this epic
/// keeps finding — the three formula comments claiming "pvp-pve mods 1.0" were
/// each a call site that had to be edited, not just a stat to register.
#[test]
fn the_pvp_bonus_actually_reaches_a_nukes_damage() {
    use crate::model::stats::Stat;

    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    world.cfg.character.magic_failures = false;
    let victim = CASTER + 1;
    let _v = ingame_player(&mut world, CID + 1, victim, 40, 0, 0);
    let mut nuke = cc_skill(9412, SkillEffect::MagicalAttack { power: 100.0 }, "NONE");
    nuke.magic_type = 1;
    world.data.skill_data.insert_for_test(nuke);

    let cast_once = |world: &mut World| -> f64 {
        if let Some(v) = world.objects.get_component_mut::<Vitals>(&victim) {
            v.max_hp = 1_000_000;
            v.cur_hp = 1_000_000.0;
            v.dead = false;
        }
        world.clear_forced_rolls();
        world.force_rolls([50; 12]);
        land(world, 9412, victim);
        1_000_000.0 - hp_of(world, victim)
    };

    let plain = cast_once(&mut world);
    assert!(plain > 0.0, "the nuke lands for something: {plain}");

    // The *victim* takes a magical-skill PvP defence buff.
    stack_mul_modifier(&mut world, victim, Stat::PvpMagicalSkillDefence, 1.5);
    let defended = cast_once(&mut world);

    assert!(
        defended < plain,
        "a +50 % PvP magical-skill defence must reduce the nuke: {plain} -> {defended}"
    );
    // CT_0: `mDef *= PVP_MAGICAL_SKILL_DEFENCE`, so the damage is / 1.5.
    assert!(
        (defended / plain - 1.0 / 1.5).abs() < 0.02,
        "and by exactly the m. def. factor: {plain} -> {defended}"
    );
}
