//! The PvP damage bonus.

use super::*;

/// The PvP damage bonus counts only when both sides are players or their summons.
#[test]
fn pvp_stats_apply_only_between_playables() {
    use crate::game_loop::combat::pvp_dmg;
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
    assert_eq!(
        pvp_dmg(&world, CASTER, victim, Stat::PvpPhysicalAttackDamage),
        1.5
    );
    assert_eq!(
        pvp_dmg(&world, CASTER, NPC_OID, Stat::PvpPhysicalAttackDamage),
        1.0,
        "an NPC target is not PvP"
    );
}
