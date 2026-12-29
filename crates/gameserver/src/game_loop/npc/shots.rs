//! The soulshots and spiritshots of ordinary monsters.
//!
//! A monster whose `SoulShot` parameter is not 0 has that many soulshots for its
//! life. Every hit it takes may load one, with a chance of `SoulShotRate`
//! percent, and its next blow that lands does double damage. Spiritshots work
//! the same way for its spells (aCis `WarriorBase.onAttacked` and
//! `Npc.rechargeShots`).

use crate::game_loop::abnormal::is_blocked_from_actions;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::npc_template;
use crate::game_loop::skills::shots::is_shot_charged;
use crate::game_loop::space::position::maybe_position;
use crate::model::ShotType;
use crate::model::components::combat::{ChargedShots, ShotsUsedInLife};
use crate::network::server_packets;
use crate::world::World;

const SOULSHOT_ANIMATION_SKILL: i32 = 2154;
const SPIRITSHOT_ANIMATION_SKILL: i32 = 2061;

/// A monster that took a hit may load its shots, unless it cannot act.
pub(crate) fn load_shots_after_a_hit(world: &mut World, npc_oid: i32) {
    if is_blocked_from_actions(world, npc_oid) {
        return;
    }
    for shot in [ShotType::Soulshots, ShotType::Spiritshots] {
        load_shot_by_chance(world, npc_oid, shot);
    }
}

fn load_shot_by_chance(world: &mut World, npc_oid: i32, shot: ShotType) {
    let is_soulshot = shot == ShotType::Soulshots;
    let (count_param, rate_param, animation_skill) = if is_soulshot {
        ("SoulShot", "SoulShotRate", SOULSHOT_ANIMATION_SKILL)
    } else {
        ("SpiritShot", "SpiritShotRate", SPIRITSHOT_ANIMATION_SKILL)
    };
    let Some((shots_for_life, load_percent)) = npc_template(world, npc_oid).map(|template| {
        (
            template.ai_param_i32(count_param, 0),
            template.ai_param_i32(rate_param, 0),
        )
    }) else {
        return;
    };
    if shots_for_life <= 0 || load_percent <= 0 || world.roll(100) >= load_percent {
        return;
    }
    let mut used = world
        .objects
        .get_component::<ShotsUsedInLife>(&npc_oid)
        .copied()
        .unwrap_or_default();
    let used_count = if is_soulshot {
        &mut used.soulshots
    } else {
        &mut used.spiritshots
    };
    if *used_count >= shots_for_life || is_shot_charged(world, npc_oid, shot) {
        return;
    }
    *used_count += 1;
    world.objects.add_components(&npc_oid, used);

    let mut charged = world
        .objects
        .get_component::<ChargedShots>(&npc_oid)
        .copied()
        .unwrap_or_default();
    if is_soulshot {
        charged.soulshot = true;
    } else {
        charged.spiritshot = true;
    }
    world.objects.add_components(&npc_oid, charged);

    if let Some(pos) = maybe_position(world, npc_oid) {
        let monster = (npc_oid, pos.x, pos.y, pos.z);
        let packet =
            server_packets::magic_skill_use_raw(monster, monster, animation_skill, 1, 0);
        broadcast::broadcast_from(world, npc_oid, &packet);
    }
}
