//! The anti-strider debuff, shared by the lair bosses.

use crate::game_loop::npc;
use crate::game_loop::npc::cast::stop_and_cast;
use crate::scripts::{dr_chaos, orfen, queen_ant};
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

/// Every C4 raid boss slows the strider riders that hit it. Core and the raid
/// minions do not. Antharas, Baium, Valakas and Zaken do it in their own scripts.
pub(crate) fn slow_strider_rider(world: &mut World, boss_oid: i32, attacker_oid: i32) {
    let Some(template) = npc::npc_template(world, boss_oid) else {
        return;
    };
    let slows_striders = template.type_name == "RaidBoss"
        || matches!(
            template.id,
            queen_ant::QUEEN_ANT | orfen::ORFEN | dr_chaos::CHAOS_GOLEM
        );
    if slows_striders && strider_needs_debuff(world, attacker_oid) {
        stop_and_cast(world, boss_oid, attacker_oid, ANTI_STRIDER, 1);
    }
}
