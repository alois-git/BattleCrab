//! The anti-strider debuff, shared by the lair bosses.

use crate::world::World;

/// `ANTI_STRIDER` (4258, "Hinder Strider") — every lair boss debuffs a
/// strider-mounted attacker, once.
pub(crate) const ANTI_STRIDER: i32 = 4258;
/// Java `MountType.STRIDER`.
const MOUNT_STRIDER: u8 = 1;

/// Is the attacker a strider rider not yet hindered? (Java checks
/// `!isAffectedBySkill(4258)` so the debuff isn't recast every swing.)
pub(crate) fn strider_needs_debuff(world: &World, attacker_oid: i32) -> bool {
    let on_strider = world
        .objects
        .get_component::<crate::model::Player>(&attacker_oid)
        .is_some_and(|p| p.mount_type == MOUNT_STRIDER);
    on_strider && !crate::game_loop::abnormal::has_buff(world, attacker_oid, ANTI_STRIDER)
}
